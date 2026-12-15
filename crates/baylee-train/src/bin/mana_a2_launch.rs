//! Launcher, watcher and VM-side driver of the Mana A2 re-census on a GCP spot CPU VM.
//!
//! On acenb: `mana_a2_launch run` creates the VM (spot, `--max-run-duration` with DELETE, no service account, no scopes), installs the
//! binaries, seals ONLY the `colab` rclone remote to an ephemeral age identity the VM generated (`baylee-tools colab-seal`, ciphertext over
//! ssh stdin), then watches: it recreates the VM when spot preemption took it (the runner resumes per job from `colab:mana/a2`), and
//! deletes it when the job is done, failed, gate-failed, stalled for 45 minutes, or over the VM-hour budget.
//!
//! On the VM (`vm-keygen`, `vm-start`, `vm-run`): unseal into environment variables of this process only, fetch the games, run stage a,
//! check the gate from the reports, run stage h3, upload every finished job (DONE last) and a heartbeat (`colab:mana/a2-status`).
//! No secret is ever printed or written to disk beyond the identity in /dev/shm (deleted right after the decrypt).
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use anyhow::{Context as _, bail, ensure};
use clap::{Parser, Subcommand};
use serde_json::{Value, json};

const NAME: &str = "baylee-mana-a2";
const PROJECT: &str = "baylee-acevik";
const ZONES: [&str; 3] = ["europe-west4-a", "europe-west4-b", "europe-west4-c"];
const MACHINE: &str = "n2-highcpu-64";
const VCPUS: f64 = 64.0;
/// Upper estimate of spot USD per vCPU-hour incl. RAM and disk (not read from GCP).
const USD_PER_VCPU_H: f64 = 0.022;
const REMOTE: &str = "colab:mana/a2";
const STATUS: &str = "colab:mana/a2-status/status.json";
const STALE_SECS: u64 = 45 * 60;
const STALL_WORK: f64 = 300.0;
const SEAL_TOOL: &str = "/home/ace/baylee-training/target-seal/tools/baylee-tools";

const STARTUP: &str = "#!/bin/bash
set -euo pipefail
[ -f /var/lib/baylee-setup.done ] && exit 0
export DEBIAN_FRONTEND=noninteractive
apt-get -qq update && apt-get -qq install -y unzip curl ca-certificates age
cd /tmp
curl -fsSLO https://downloads.rclone.org/v1.76.0/rclone-v1.76.0-linux-amd64.zip
unzip -qo rclone-v1.76.0-linux-amd64.zip && install -m 755 rclone-v1.76.0-linux-amd64/rclone /usr/local/bin/rclone
mkdir -p /opt/a2/bin /data
touch /var/lib/baylee-setup.done
";

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// acenb: print the create arguments.
    Plan,
    /// acenb: create, bootstrap and watch until done; deletes the VM in every case.
    Run {
        /// Directory with mana_census4, mana_a2_run, mana_a2_launch, mana-v2.bmn, A2-JOBS.json.
        #[arg(long)]
        kit: PathBuf,
        #[arg(long, default_value_t = 14.0)]
        max_vm_hours: f64,
        /// Hard cost stop in USD (VM-hours x 64 vCPU x the assumed price).
        #[arg(long, default_value_t = 35.0)]
        max_usd: f64,
        /// VM-hours already spent by an earlier watcher run (counted in budget and cost).
        #[arg(long, default_value_t = 0.0)]
        prior_vm_hours: f64,
        /// Attach to the VM that already runs (created at this epoch second) instead of creating one.
        #[arg(long)]
        adopt_since: Option<u64>,
        #[arg(long, default_value_t = 6)]
        max_recreate: u32,
        #[arg(long, default_value_t = 120)]
        poll_secs: u64,
        /// Where the cost lines go.
        #[arg(long)]
        log_dir: PathBuf,
    },
    /// acenb: delete the VM.
    Delete,
    /// VM: copy the kit into /opt/a2 and print the age recipient of a fresh identity.
    VmKeygen,
    /// VM: read the sealed remote from stdin, start `vm-run` as a systemd unit.
    VmStart,
    /// VM: the job.
    VmRun,
}

fn main() -> anyhow::Result<()> {
    match Cli::parse().cmd {
        Cmd::Plan => {
            println!("gcloud {}", create_args(ZONES[0], 14 * 3600).join(" "));
            Ok(())
        }
        Cmd::Run { kit, max_vm_hours, max_usd, prior_vm_hours, adopt_since, max_recreate, poll_secs, log_dir } => {
            watch(&kit, max_vm_hours, max_usd, prior_vm_hours, adopt_since, max_recreate, poll_secs, &log_dir)
        }
        Cmd::Delete => delete(),
        Cmd::VmKeygen => vm_keygen(),
        Cmd::VmStart => vm_start(),
        Cmd::VmRun => vm_run(),
    }
}

// ---------------------------------------------------------------------------------------------------------------------- shared helpers

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn run(program: &str, args: &[String], stdin: Option<&[u8]>, envs: &BTreeMap<String, String>) -> anyhow::Result<String> {
    let mut child = Command::new(program)
        .args(args)
        .envs(envs)
        .stdin(if stdin.is_some() { Stdio::piped() } else { Stdio::null() })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| format!("start {program}"))?;
    if let (Some(bytes), Some(mut pipe)) = (stdin, child.stdin.take()) {
        pipe.write_all(bytes).context("write stdin")?;
    }
    let out = child.wait_with_output()?;
    // stderr of rclone/age never carries the secrets; still only its tail is kept
    ensure!(out.status.success(), "{program} {} failed: {}", args.first().map_or("", String::as_str), tail(&out.stderr));
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn tail(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    let text = text.trim();
    text.chars().rev().take(400).collect::<Vec<_>>().into_iter().rev().collect()
}

fn s(parts: &[&str]) -> Vec<String> {
    parts.iter().map(|part| (*part).to_owned()).collect()
}

// ---------------------------------------------------------------------------------------------------------------------- acenb side

fn create_args(zone: &str, run_secs: u64) -> Vec<String> {
    let mut args = s(&[
        "compute", "instances", "create", NAME, "--project", PROJECT, "--zone", zone, "--machine-type", MACHINE,
        "--image-family=ubuntu-2404-lts-amd64", "--image-project=ubuntu-os-cloud", "--boot-disk-size=100GB",
        "--boot-disk-type=pd-balanced", "--no-service-account", "--no-scopes", "--maintenance-policy=TERMINATE",
        "--provisioning-model=SPOT", "--instance-termination-action=DELETE", "--labels=job=mana-a2",
    ]);
    args.push(format!("--max-run-duration={run_secs}s"));
    args.push(format!("--metadata=^~^startup-script={STARTUP}"));
    args
}

fn gcloud(args: &[String]) -> anyhow::Result<String> {
    run("gcloud", args, None, &BTreeMap::new())
}

fn ssh(zone: &str, command: &str, stdin: Option<&[u8]>) -> anyhow::Result<String> {
    let mut args = s(&["compute", "ssh", NAME, "--project", PROJECT, "--zone", zone, "--quiet", "--strict-host-key-checking=no"]);
    args.push("--command".to_owned());
    args.push(command.to_owned());
    run("gcloud", &args, stdin, &BTreeMap::new())
}

/// (status, zone) of the VM if it exists.
fn vm_state() -> anyhow::Result<Option<(String, String)>> {
    let mut last = None;
    for _ in 0..4 {
        match vm_state_once() {
            Ok(state) => return Ok(state),
            Err(error) => last = Some(error),
        }
        std::thread::sleep(Duration::from_secs(20));
    }
    Err(last.unwrap_or_else(|| anyhow::anyhow!("vm_state")))
}

fn vm_state_once() -> anyhow::Result<Option<(String, String)>> {
    let listed = gcloud(&[
        "compute".into(), "instances".into(), "list".into(), "--project".into(), PROJECT.into(),
        format!("--filter=name={NAME}"), "--format=value(status,zone.basename())".into(),
    ])?;
    Ok(listed.split_whitespace().collect::<Vec<_>>().as_slice().split_first().and_then(|(status, rest)| {
        rest.first().map(|zone| ((*status).to_owned(), (*zone).to_owned()))
    }))
}

fn delete() -> anyhow::Result<()> {
    if let Some((_, zone)) = vm_state()? {
        gcloud(&s(&["compute", "instances", "delete", NAME, "--project", PROJECT, "--zone", &zone, "--quiet"]))?;
    }
    Ok(())
}

fn rclone(args: &[&str]) -> anyhow::Result<String> {
    run("rclone", &s(args), None, &BTreeMap::new())
}

fn read_status() -> Option<Value> {
    serde_json::from_str(&rclone(&["cat", STATUS]).ok()?).ok()
}

/// Create in the first zone with capacity, then install, seal, start. Returns the zone.
fn launch(kit: &Path, run_secs: u64) -> anyhow::Result<String> {
    let mut last = String::new();
    let mut zone = None;
    for candidate in ZONES {
        match gcloud(&create_args(candidate, run_secs)) {
            Ok(_) => {
                zone = Some(candidate);
                break;
            }
            Err(error) => {
                eprintln!("create in {candidate} failed: {error}");
                last = error.to_string();
            }
        }
    }
    let Some(zone) = zone else { bail!("no zone had capacity: {last}") };
    let _ = rclone(&["deletefile", STATUS]);
    if let Err(error) = bootstrap(kit, zone) {
        let _ = delete();
        return Err(error.context("bootstrap failed, VM deleted"));
    }
    Ok(zone.to_owned())
}

fn bootstrap(kit: &Path, zone: &str) -> anyhow::Result<()> {
    let begin = Instant::now();
    while ssh(zone, "test -f /var/lib/baylee-setup.done", None).is_err() {
        ensure!(begin.elapsed() < Duration::from_secs(20 * 60), "the VM setup did not finish in 20 minutes");
        std::thread::sleep(Duration::from_secs(15));
    }
    let mut scp = s(&["compute", "scp", "--project", PROJECT, "--zone", zone, "--quiet", "--strict-host-key-checking=no"]);
    for file in ["mana_census4", "mana_a2_run", "mana_a2_launch", "mana-v2.bmn", "A2-JOBS.json"] {
        scp.push(kit.join(file).to_string_lossy().into_owned());
    }
    scp.push(format!("{NAME}:~/"));
    gcloud(&scp)?;
    let keygen = ssh(zone, "chmod +x ~/mana_a2_launch && sudo ~/mana_a2_launch vm-keygen", None)?;
    let recipient = keygen
        .lines()
        .find_map(|line| line.strip_prefix("RECIPIENT "))
        .map(str::trim)
        .filter(|r| r.starts_with("age1"))
        .context("the VM printed no recipient")?
        .to_owned();
    let sealed = run(SEAL_TOOL, &s(&["colab-seal", "--recipient", &recipient]), None, &BTreeMap::new()).map_err(|_| anyhow::anyhow!("colab-seal failed"))?;
    ssh(zone, "sudo /opt/a2/bin/mana_a2_launch vm-start", Some(sealed.as_bytes()))?;
    // fail fast when the unseal or the first rclone call died before any heartbeat
    let begin = Instant::now();
    while read_status().is_none() {
        ensure!(begin.elapsed() < Duration::from_secs(8 * 60), "no heartbeat from the VM 8 minutes after the start");
        std::thread::sleep(Duration::from_secs(20));
    }
    Ok(())
}

#[derive(Debug, PartialEq, Eq)]
enum Action {
    Finish,
    Abort(String),
    Recreate,
    Wait,
}

fn decide(state: Option<&str>, vm: Option<&str>, artifacts: bool) -> Action {
    match state {
        Some("done") if artifacts => return Action::Finish,
        Some("error") => return Action::Abort("vm-run reported an error".to_owned()),
        Some("gate-failed") => return Action::Abort("gate after stage a failed".to_owned()),
        _ => {}
    }
    match vm {
        None | Some("TERMINATED" | "STOPPED" | "SUSPENDED" | "STOPPING") => Action::Recreate,
        _ => Action::Wait,
    }
}

#[allow(clippy::too_many_arguments)]
fn watch(kit: &Path, max_vm_hours: f64, max_usd: f64, prior_vm_hours: f64, adopt_since: Option<u64>, max_recreate: u32, poll_secs: u64, log_dir: &Path) -> anyhow::Result<()> {
    std::fs::create_dir_all(log_dir)?;
    let mut intervals: Vec<(u64, u64)> = Vec::new(); // (created, deleted) epoch seconds
    if prior_vm_hours > 0.0 {
        intervals.push((0, (prior_vm_hours * 3600.0) as u64));
    }
    let mut started: Option<u64> = None;
    match adopt_since {
        Some(since) if vm_state()?.is_some() => started = Some(since),
        _ => {
            let _ = rclone(&["deletefile", STATUS]); // never read the status of an earlier run
        }
    }
    let mut recreated = 0_u32;
    let mut progress = (0.0_f64, 0_u64, 0_u64); // (work, done_jobs, since)
    let result = (|| -> anyhow::Result<()> {
        loop {
            let here = vm_state()?;
            let status = read_status();
            let state = status.as_ref().and_then(|v| v["state"].as_str()).map(str::to_owned);
            let finished_ok = state.as_deref() == Some("done")
                && rclone(&["lsf", &format!("{REMOTE}/h3/MANIFEST.sha256")]).is_ok_and(|out| out.contains("MANIFEST"));
            let mut action = if started.is_none() && here.is_none() {
                Action::Recreate
            } else {
                decide(state.as_deref(), here.as_ref().map(|(st, _)| st.as_str()), finished_ok)
            };
            if let Some(v) = &status {
                let work = v["work"].as_f64().unwrap_or(0.0);
                let done = v["done_jobs"].as_u64().unwrap_or(0);
                if work - progress.0 >= STALL_WORK || done != progress.1 || work < progress.0 {
                    progress = (work, done, now());
                }
            }
            if action == Action::Wait && here.as_ref().is_some_and(|(st, _)| st == "RUNNING") && now().saturating_sub(progress.2) > STALE_SECS {
                action = Action::Abort(format!("no progress for {} min", now().saturating_sub(progress.2) / 60));
            }
            let up_h: f64 = intervals.iter().map(|(a, b)| (b - a) as f64 / 3600.0).sum::<f64>()
                + started.map_or(0.0, |a| now().saturating_sub(a) as f64 / 3600.0);
            println!("[{}] vm={here:?} state={state:?} work={:.0} done_jobs={} vm_h={up_h:.2} cost~{:.2} USD action={action:?}", now(), progress.0, progress.1, up_h * VCPUS * USD_PER_VCPU_H);
            if up_h > max_vm_hours && action != Action::Finish {
                action = Action::Abort(format!("VM-hour budget of {max_vm_hours} h reached"));
            }
            if up_h * VCPUS * USD_PER_VCPU_H > max_usd && action != Action::Finish {
                action = Action::Abort(format!("cost stop of {max_usd} USD reached"));
            }
            match action {
                Action::Finish => return Ok(()),
                Action::Abort(why) => bail!("{why}"),
                Action::Recreate => {
                    if let Some(at) = started.take() {
                        intervals.push((at, now()));
                    }
                    if here.is_some() {
                        delete()?;
                    }
                    ensure!(recreated <= max_recreate, "VM created {recreated} times, giving up");
                    let remaining = ((max_vm_hours - up_h) * 3600.0) as u64;
                    ensure!(remaining > 1800, "less than 30 minutes of VM budget left");
                    recreated += 1;
                    match launch(kit, remaining.min(14 * 3600)) {
                        Ok(zone) => {
                            println!("[{}] VM #{recreated} created and started in {zone}", now());
                            started = Some(now());
                            progress = (0.0, 0, now());
                        }
                        Err(error) => eprintln!("[{}] create failed: {error}", now()),
                    }
                }
                Action::Wait => {}
            }
            std::thread::sleep(Duration::from_secs(poll_secs));
        }
    })();
    // the VM is deleted in every case
    for attempt in 0..5 {
        match delete() {
            Ok(()) => break,
            Err(error) => {
                eprintln!("delete attempt {attempt}: {error}");
                std::thread::sleep(Duration::from_secs(20));
            }
        }
    }
    if let Some(at) = started.take() {
        intervals.push((at, now()));
    }
    let hours: f64 = intervals.iter().map(|(a, b)| (b - a) as f64 / 3600.0).sum();
    let cost = json!({"vm_hours": hours, "vcpu_hours": hours * VCPUS, "usd_per_vcpu_h_assumed": USD_PER_VCPU_H,
        "usd_estimate": hours * VCPUS * USD_PER_VCPU_H, "machine": MACHINE, "creations": recreated, "intervals": intervals});
    std::fs::write(log_dir.join("cost.json"), serde_json::to_string_pretty(&cost)?)?;
    println!("[{}] end: {cost}", now());
    result
}

// ---------------------------------------------------------------------------------------------------------------------- VM side

const IDENTITY: &str = "/dev/shm/a2.key";
const SEALED: &str = "/dev/shm/a2.sealed";
const OUT: &str = "/data/a2-out";
const SPEC: &str = "/opt/a2/A2-JOBS.json";

fn vm_keygen() -> anyhow::Result<()> {
    std::fs::create_dir_all("/opt/a2/bin")?;
    for file in ["mana_census4", "mana_a2_run", "mana_a2_launch"] {
        let to = Path::new("/opt/a2/bin").join(file);
        find_in_homes(file, &to)?;
        run("chmod", &s(&["755", &to.to_string_lossy()]), None, &BTreeMap::new())?;
    }
    for file in ["mana-v2.bmn", "A2-JOBS.json"] {
        find_in_homes(file, &Path::new("/opt/a2").join(file))?;
    }
    let _ = std::fs::remove_file(IDENTITY);
    run("age-keygen", &s(&["-o", IDENTITY]), None, &BTreeMap::new())?;
    let recipient = run("age-keygen", &s(&["-y", IDENTITY]), None, &BTreeMap::new())?;
    println!("RECIPIENT {}", recipient.trim());
    Ok(())
}

/// The kit was copied into the ssh user's home: find `file` in /home/*.
fn find_in_homes(file: &str, to: &Path) -> anyhow::Result<u64> {
    for entry in std::fs::read_dir("/home")?.flatten() {
        let from = entry.path().join(file);
        if from.is_file() {
            return Ok(std::fs::copy(from, to)?);
        }
    }
    bail!("{file} not found in /home/*")
}

fn vm_start() -> anyhow::Result<()> {
    let mut sealed = Vec::new();
    std::io::stdin().read_to_end(&mut sealed)?;
    ensure!(sealed.starts_with(b"-----BEGIN AGE ENCRYPTED FILE-----"), "no sealed remote on stdin");
    std::fs::write(SEALED, &sealed)?;
    run("chmod", &s(&["600", SEALED, IDENTITY]), None, &BTreeMap::new())?;
    run("systemd-run", &s(&["--unit=baylee-a2", "--collect", "--setenv=HOME=/root", "--working-directory=/data", "/opt/a2/bin/mana_a2_launch", "vm-run"]), None, &BTreeMap::new())?;
    Ok(())
}

/// The sealed remote as RCLONE_CONFIG_COLAB_* variables (kept in memory); identity and ciphertext are deleted at once.
fn unseal() -> anyhow::Result<BTreeMap<String, String>> {
    let plain = run("age", &s(&["-d", "-i", IDENTITY, SEALED]), None, &BTreeMap::new());
    let _ = std::fs::remove_file(IDENTITY);
    let _ = std::fs::remove_file(SEALED);
    let remote: Value = serde_json::from_str(&plain.map_err(|_| anyhow::anyhow!("unseal failed"))?).map_err(|_| anyhow::anyhow!("unseal failed"))?;
    let mut env = BTreeMap::new();
    for (key, value) in remote.as_object().context("remote is no object")? {
        let text = value.as_str().map_or_else(|| value.to_string(), str::to_owned);
        env.insert(format!("RCLONE_CONFIG_COLAB_{}", key.to_uppercase()), text);
    }
    ensure!(env.get("RCLONE_CONFIG_COLAB_TYPE").is_some_and(|t| t == "drive"), "unsealed remote is not a drive remote");
    env.insert("RCLONE_CONFIG".into(), "/dev/null".into());
    Ok(env)
}

struct Vm {
    times: BTreeMap<String, Value>,
    env: BTreeMap<String, String>,
    stage: String,
    detail: String,
}

impl Vm {
    fn rclone(&self, args: &[&str]) -> anyhow::Result<String> {
        let mut all = s(args);
        all.extend(s(&["--retries", "5", "--low-level-retries", "20"]));
        run("rclone", &all, None, &self.env)
    }

    fn cpu_seconds() -> f64 {
        let stat = std::fs::read_to_string("/proc/stat").unwrap_or_default();
        stat.lines()
            .next()
            .map(|line| line.split_whitespace().skip(1).take(3).filter_map(|v| v.parse::<f64>().ok()).sum::<f64>() / 100.0)
            .unwrap_or(0.0)
    }

    fn heartbeat(&self, state: &str, extra: Value) {
        let (done, total) = job_counts(&self.stage);
        let body = json!({"state": state, "stage": self.stage, "detail": self.detail, "utc": now(), "work": Self::cpu_seconds(),
            "done_jobs": done, "total_jobs": total, "extra": extra});
        let _ = run("rclone", &s(&["rcat", STATUS]), Some(body.to_string().as_bytes()), &self.env);
    }
}

fn dones(stage: &str) -> Vec<PathBuf> {
    fn walk(at: &Path, depth: usize, into: &mut Vec<PathBuf>) {
        if at.join("DONE").is_file() {
            into.push(at.to_owned());
            return;
        }
        if depth == 0 {
            return;
        }
        for entry in std::fs::read_dir(at).into_iter().flatten().flatten() {
            if entry.path().is_dir() {
                walk(&entry.path(), depth - 1, into);
            }
        }
    }
    let mut found = Vec::new();
    walk(&Path::new(OUT).join(stage), 2, &mut found);
    found.sort();
    found
}

fn job_counts(stage: &str) -> (usize, usize) {
    let total = Command::new("/opt/a2/bin/mana_a2_run")
        .args(["--spec", SPEC, "--stage", stage, "--dry-run"])
        .output()
        .ok()
        .and_then(|out| String::from_utf8_lossy(&out.stdout).lines().last().and_then(|l| l.split_whitespace().next().and_then(|n| n.parse::<usize>().ok())))
        .unwrap_or(0);
    (dones(stage).len(), total)
}

/// Uploads every finished job not yet uploaded: files first, `DONE` last.
fn sync_jobs(vm: &Vm, uploaded: &mut BTreeSet<PathBuf>, stage: &str) -> anyhow::Result<()> {
    for dir in dones(stage) {
        if uploaded.contains(&dir) {
            continue;
        }
        let rel = dir.strip_prefix(OUT)?.to_string_lossy().into_owned();
        let to = format!("{REMOTE}/{rel}");
        vm.rclone(&["copy", &dir.to_string_lossy(), &to, "--exclude", "DONE", "--transfers", "8"])?;
        vm.rclone(&["copyto", &dir.join("DONE").to_string_lossy(), &format!("{to}/DONE")])?;
        uploaded.insert(dir);
    }
    Ok(())
}

fn sum_counts(stage: &str) -> anyhow::Result<(BTreeMap<String, f64>, usize, f64)> {
    let mut sums: BTreeMap<String, f64> = BTreeMap::new();
    let (mut reports, mut wall) = (0, 0.0);
    for dir in dones(stage) {
        let report: Value = serde_json::from_slice(&std::fs::read(dir.join("report.json"))?)?;
        reports += 1;
        wall += report["wall_seconds"].as_f64().unwrap_or(0.0);
        *sums.entry("games".into()).or_default() += report["total"]["games"].as_f64().unwrap_or(0.0);
        for (key, value) in report["total"]["counts"].as_object().into_iter().flatten() {
            *sums.entry(key.clone()).or_default() += value.as_f64().unwrap_or(0.0);
        }
    }
    Ok((sums, reports, wall))
}

fn gate(stage: &str) -> anyhow::Result<Value> {
    let (c, reports, wall) = sum_counts(stage)?;
    let get = |key: &str| c.get(key).copied().unwrap_or(0.0);
    let fallback_share = get("v3_rows_fallback") / (get("v3_rows_fallback") + get("v3_rows_resolved")).max(1.0);
    let judge_error = get("judge_v3_errors") / get("judge_v3_open").max(1.0);
    let bug_keys: BTreeMap<&String, f64> = c
        .iter()
        .filter(|(k, v)| **v > 0.0 && ["bug", "readback", "read_back", "mismatch"].iter().any(|w| k.contains(w)))
        .map(|(k, v)| (k, *v))
        .collect();
    let not_castable = get("planner_plan_not_castable") / get("casts").max(1.0);
    let checks = json!({
        "fallback_share_le_10pct": fallback_share <= 0.10,
        "judge_v3_error_le_4pct": judge_error <= 0.04,
        "rows_from_command_present": get("rows_from_command") > 0.0,
        "no_bug_counters": bug_keys.is_empty(),
        "not_castable_le_0_5pct_of_casts": not_castable <= 0.005,
    });
    let ok = checks.as_object().is_some_and(|m| m.values().all(|v| v.as_bool() == Some(true)));
    Ok(json!({"ok": ok, "checks": checks, "stage": stage, "reports": reports, "sum_wall_seconds": wall, "games": get("games"), "games_expected": 66000,
        "v3_rows_fallback": get("v3_rows_fallback"), "v3_rows_resolved": get("v3_rows_resolved"), "fallback_share": fallback_share,
        "judge_v3_errors": get("judge_v3_errors"), "judge_v3_open": get("judge_v3_open"), "judge_error_rate": judge_error,
        "rows_from_command": get("rows_from_command"), "rows_from_exile": get("rows_from_exile"), "rows_from_graveyard": get("rows_from_graveyard"),
        "planner_plan_not_castable": get("planner_plan_not_castable"), "casts": get("casts"), "bug_counters": bug_keys, "all_counts": c}))
}

/// The runner as a child (resumable: one retry), heartbeat and uploads while it runs.
fn run_stage(vm: &mut Vm, stage: &str, uploaded: &mut BTreeSet<PathBuf>) -> anyhow::Result<()> {
    let t0 = now();
    vm.stage = stage.to_owned();
    for attempt in 0..2 {
        vm.detail = format!("stage {stage} running (attempt {attempt})");
        let log = std::fs::File::create(format!("/data/run-{stage}.{attempt}.log"))?;
        let mut child = Command::new("/opt/a2/bin/mana_a2_run")
            .args(["--spec", SPEC, "--stage", stage])
            .stdout(log.try_clone()?)
            .stderr(log)
            .spawn()
            .context("start mana_a2_run")?;
        let mut last_sync = Instant::now();
        let status = loop {
            if let Some(status) = child.try_wait()? {
                break status;
            }
            vm.heartbeat("running", Value::Null);
            if last_sync.elapsed() > Duration::from_secs(600) {
                if let Err(error) = sync_jobs(vm, uploaded, stage) {
                    eprintln!("sync: {error}");
                }
                last_sync = Instant::now();
            }
            std::thread::sleep(Duration::from_secs(60));
        };
        if status.success() {
            vm.times.insert(stage.to_owned(), json!({"start_utc": t0, "end_utc": now(), "note": "this VM only; a resumed stage restarts the clock"}));
            sync_jobs(vm, uploaded, stage)?;
            // the manifest and whatever else the stage wrote
            vm.rclone(&["copy", &format!("{OUT}/{stage}"), &format!("{REMOTE}/{stage}"), "--transfers", "8", "--ignore-existing"])?;
            return Ok(());
        }
        eprintln!("runner exited with {status}");
    }
    bail!("mana_a2_run failed twice on stage {stage}")
}

fn vm_run() -> anyhow::Result<()> {
    let env = unseal()?;
    let mut vm = Vm { times: BTreeMap::new(), env, stage: "a".into(), detail: "fetching".into() };
    let result = vm_job(&mut vm);
    if let Err(error) = &result {
        vm.detail = format!("{error:#}").chars().take(300).collect();
        vm.heartbeat("error", Value::Null);
    }
    result
}

fn vm_job(vm: &mut Vm) -> anyhow::Result<()> {
    let begin = Instant::now();
    vm.heartbeat("fetch", Value::Null);
    // jobs finished before a preemption come back first; the runner skips them
    if vm.rclone(&["lsf", REMOTE]).is_ok() {
        vm.rclone(&["copy", REMOTE, OUT, "--transfers", "8", "--exclude", "DONE", "--exclude", "GATE-*.json", "--exclude", "SUMMARY-*.json"])?;
        vm.rclone(&["copy", REMOTE, OUT, "--transfers", "8", "--include", "DONE"])?;
    }
    let mut uploaded: BTreeSet<PathBuf> = ["a", "h3"].iter().flat_map(|stage| dones(stage)).collect();
    vm.rclone(&["copy", "colab:mana/a-games", "/data/games/a", "--transfers", "12", "--checkers", "12"])?;
    let a_sets = std::fs::read_dir("/data/games/a")?.count();
    ensure!(a_sets == 5, "expected 5 a-* sets, found {a_sets}");
    // harvest-3 downloads while stage a runs
    let h3_env = vm.env.clone();
    let h3 = std::thread::spawn(move || {
        run("rclone", &s(&["copy", "colab:mana/h3/games", "/data/games/h3", "--transfers", "12", "--checkers", "12", "--retries", "5", "--low-level-retries", "20"]), None, &h3_env)
    });
    run_stage(vm, "a", &mut uploaded)?;
    let mut gate_a = gate("a")?;
    gate_a["times"] = json!(vm.times);
    let summary = serde_json::to_string_pretty(&gate_a)?;
    run("rclone", &s(&["rcat", &format!("{REMOTE}/GATE-a.json")]), Some(summary.as_bytes()), &vm.env)?;
    if gate_a["ok"] != true {
        vm.detail = "gate failed".into();
        vm.heartbeat("gate-failed", gate_a);
        return Ok(());
    }
    vm.heartbeat("gate-ok", gate_a);
    h3.join().map_err(|_| anyhow::anyhow!("h3 fetch thread panicked"))??;
    let h3_sets = std::fs::read_dir("/data/games/h3")?.count();
    ensure!(h3_sets == 141, "expected 141 h3 sets, found {h3_sets}");
    run_stage(vm, "h3", &mut uploaded)?;
    for stage in ["a", "h3"] {
        let (sums, reports, wall) = sum_counts(stage)?;
        let body = json!({"stage": stage, "times": vm.times.get(stage), "reports": reports, "sum_wall_seconds": wall, "counts": sums});
        run("rclone", &s(&["rcat", &format!("{REMOTE}/SUMMARY-{stage}.json")]), Some(serde_json::to_string_pretty(&body)?.as_bytes()), &vm.env)?;
    }
    vm.stage = "h3".into();
    vm.detail = format!("all stages uploaded after {} s on this VM", begin.elapsed().as_secs());
    vm.heartbeat("done", Value::Null);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_vm_is_spot_deleted_and_has_no_identity() {
        let args = create_args("europe-west4-a", 3600);
        for want in ["--provisioning-model=SPOT", "--instance-termination-action=DELETE", "--no-service-account", "--no-scopes", "--max-run-duration=3600s"] {
            assert!(args.iter().any(|a| a == want), "{want}");
        }
        assert!(!STARTUP.contains("config"));
    }

    #[test]
    fn the_watcher_decides_from_state_and_vm() {
        assert_eq!(decide(Some("done"), Some("RUNNING"), true), Action::Finish);
        assert_eq!(decide(Some("done"), Some("RUNNING"), false), Action::Wait);
        assert_eq!(decide(Some("running"), None, false), Action::Recreate);
        assert!(matches!(decide(Some("gate-failed"), Some("RUNNING"), false), Action::Abort(_)));
        assert!(matches!(decide(Some("error"), Some("RUNNING"), false), Action::Abort(_)));
    }
}
