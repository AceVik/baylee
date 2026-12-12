//! `cargo tools h2b-launch <plan|kit|create|watch|status|delete>`: the terra12b fit on a GCP G4 VM.
//!
//! - `kit`: the trainer (git archive of `tools/trainer` at HEAD), the stream manifest's sha256 and terra12's md5s go into
//!   `h2b.kit.json`, uploaded to `colab:<root>/kit` with `rclone copy`.
//! - `create`: one G4 VM (spot or on-demand, a parameter), the package-install startup script, then over `gcloud compute ssh`: the VM
//!   generates an ephemeral age identity in /dev/shm and prints its recipient, this tool seals the `colab` remote to it in memory
//!   (`colab_seal`, never `gdrive`) and pipes the ciphertext to the kernel's stdin. Nothing is written to a file or printed.
//! - `watch`: on acenb; a VM that disappears (spot preemption) or stops before the fit is done is recreated and resumes from the newest
//!   checkpoint on Drive; a VM whose kernel reported `done` (export verified on Drive), `error` or a stop point is deleted. A hard
//!   deadline deletes it in any case; `--max-run-duration` with DELETE on the VM is the backstop if this watcher dies.
//! - `status`, `delete`, `plan` (prints the gcloud arguments).
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail, ensure};
use clap::{Parser, Subcommand};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

/// Package installs only (as `gcp/vm-setup-gpu.sh`): rclone, uv, the kernel's own python for pyrage.
const STARTUP: &str = "#!/bin/bash
set -euo pipefail
[ -f /var/lib/baylee-setup.done ] && exit 0
export DEBIAN_FRONTEND=noninteractive
apt-get -qq update && apt-get -qq install -y unzip zstd curl ca-certificates python3-venv
cd /tmp
curl -fsSLO https://downloads.rclone.org/v1.76.0/rclone-v1.76.0-linux-amd64.zip
unzip -qo rclone-v1.76.0-linux-amd64.zip && install -m 755 rclone-v1.76.0-linux-amd64/rclone /usr/local/bin/rclone
curl -fsSL https://github.com/astral-sh/uv/releases/latest/download/uv-x86_64-unknown-linux-gnu.tar.gz | tar -xz --strip-components=1 -C /usr/local/bin
python3 -m venv /opt/k
mkdir -p /mnt/work
nvidia-smi --query-gpu=name,driver_version --format=csv,noheader > /var/lib/baylee-gpu.txt
touch /var/lib/baylee-setup.done
";

#[derive(Parser)]
#[command(name = "h2b-launch", about = "terra12b fit on a GCP G4 VM")]
struct Cli {
    #[command(flatten)]
    vm: VmOptions,
    #[command(subcommand)]
    command: Sub,
}

#[derive(clap::Args, Clone)]
struct VmOptions {
    #[arg(long, default_value = "baylee-acevik")]
    project: String,
    /// Zones tried in order (capacity); G4 exists in europe-west4-a/b/c.
    #[arg(long, default_value = "europe-west4-a,europe-west4-b,europe-west4-c", value_delimiter = ',')]
    zones: Vec<String>,
    #[arg(long, default_value = "baylee-h2b-fit")]
    name: String,
    #[arg(long, default_value = "g4-standard-48")]
    machine: String,
    /// `spot` (the quota that exists) or `on-demand` (G4 quota is 0 on this project).
    #[arg(long, default_value = "spot", value_parser = ["spot", "on-demand"])]
    provisioning: String,
    /// The VM is deleted by Google after this many hours, whatever happens (hard cap).
    #[arg(long, default_value_t = 12)]
    max_run_hours: u64,
    #[arg(long, default_value_t = 250)]
    disk_gb: u32,
    /// Folder under the `colab:` remote (data/stream, kit, fit, export, status.json).
    #[arg(long, default_value = "h2b")]
    remote_root: String,
}

#[derive(Subcommand)]
enum Sub {
    /// Print the `gcloud compute instances create` arguments for the first zone.
    Plan,
    /// Build and upload the kit (trainer archive of HEAD, manifest hashes).
    Kit {
        #[arg(long, default_value = "/home/ace/baylee-training/h2b/kit")]
        dir: PathBuf,
        #[arg(long)]
        allow_dirty: bool,
    },
    /// Create the VM, seal the Drive access to it and start the kernel.
    Create,
    /// Watch the VM: recreate after a preemption, delete after done/error, hard deadline.
    Watch {
        #[arg(long, default_value_t = 60)]
        poll_secs: u64,
        #[arg(long, default_value_t = 8)]
        max_recreate: u32,
        /// Total wall time of the whole job; the VM is deleted at the latest then.
        #[arg(long, default_value_t = 12.0)]
        max_hours: f64,
    },
    /// Block (one check per `--poll-secs`, no busy loop) until DATA-REPORT.md and the stream manifest are on Drive and the trainer
    /// branch has `--stream-manifest`; exits 0 when all are there.
    Wait {
        #[arg(long, default_value_t = 300)]
        poll_secs: u64,
    },
    /// VM state, GPU use, status.json and the kernel log tail.
    Status,
    /// Delete the VM.
    Delete,
}

pub(super) fn run(root: &Path, args: &[String]) -> Result<()> {
    let cli = Cli::try_parse_from(std::iter::once("h2b-launch".to_owned()).chain(args.iter().cloned()))?;
    let vm = cli.vm;
    match cli.command {
        Sub::Plan => {
            println!("gcloud {}", create_args(&vm, &vm.zones[0], vm.max_run_hours * 3600).join(" "));
            Ok(())
        }
        Sub::Kit { dir, allow_dirty } => kit(root, &vm, &dir, allow_dirty),
        Sub::Create => {
            reset_remote_state(&vm);
            let zone = launch(root, &vm, vm.max_run_hours * 3600)?;
            println!("{} created in {zone} ({}) and started", vm.name, vm.provisioning);
            Ok(())
        }
        Sub::Watch { poll_secs, max_recreate, max_hours } => watch(root, &vm, poll_secs, max_recreate, max_hours),
        Sub::Wait { poll_secs } => wait(root, &vm, poll_secs),
        Sub::Status => status(&vm),
        Sub::Delete => delete(&vm),
    }
}

// ---- gcloud -----------------------------------------------------------------------------------------------------------------------------

fn output(program: &str, args: &[String], stdin: Option<&[u8]>) -> Result<String> {
    let mut child = Command::new(program)
        .args(args)
        .stdin(if stdin.is_some() { Stdio::piped() } else { Stdio::null() })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| format!("start {program}"))?;
    if let (Some(bytes), Some(mut pipe)) = (stdin, child.stdin.take()) {
        pipe.write_all(bytes).context("write stdin")?;
    }
    let out = child.wait_with_output()?;
    ensure!(
        out.status.success(),
        "{program} {} failed: {}",
        args.first().map_or("", String::as_str),
        String::from_utf8_lossy(&out.stderr).trim().chars().rev().take(500).collect::<Vec<_>>().into_iter().rev().collect::<String>()
    );
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn gcloud(args: &[String]) -> Result<String> {
    output("gcloud", args, None)
}

fn strings(parts: &[&str]) -> Vec<String> {
    parts.iter().map(|part| (*part).to_owned()).collect()
}

/// `gcloud compute instances create ...`; spot adds the provisioning model, both get the hard cap and DELETE.
fn create_args(vm: &VmOptions, zone: &str, run_secs: u64) -> Vec<String> {
    let mut args = strings(&["compute", "instances", "create", &vm.name]);
    args.extend(strings(&[
        "--project", &vm.project, "--zone", zone, "--machine-type", &vm.machine,
        "--image-family=ubuntu-accelerator-2404-amd64-with-nvidia-595", "--image-project=ubuntu-os-accelerator-images",
        &format!("--boot-disk-size={}GB", vm.disk_gb), "--boot-disk-type=hyperdisk-balanced",
        "--no-service-account", "--no-scopes", "--maintenance-policy=TERMINATE",
        &format!("--max-run-duration={run_secs}s"), "--instance-termination-action=DELETE",
        "--labels=job=h2b-fit",
    ]));
    if vm.provisioning == "spot" {
        args.push("--provisioning-model=SPOT".to_owned());
    }
    // the script has commas: gcloud's alternate delimiter syntax (^~^) keeps it one value
    args.push(format!("--metadata=^~^startup-script={STARTUP}"));
    args
}

fn ssh_args(vm: &VmOptions, zone: &str, command: &str) -> Vec<String> {
    strings(&[
        "compute", "ssh", &vm.name, "--project", &vm.project, "--zone", zone, "--quiet",
        "--strict-host-key-checking=no", "--command", command,
    ])
}

fn ssh(vm: &VmOptions, zone: &str, command: &str, stdin: Option<&[u8]>) -> Result<String> {
    output("gcloud", &ssh_args(vm, zone, command), stdin)
}

/// `(status, zone)` of the VM if it exists.
fn vm_state(vm: &VmOptions) -> Result<Option<(String, String)>> {
    let listed = gcloud(&strings(&[
        "compute", "instances", "list", "--project", &vm.project,
        &format!("--filter=name={}", vm.name), "--format=value(status,zone.basename())",
    ]))?;
    Ok(listed.split_whitespace().collect::<Vec<_>>().chunks(2).next().and_then(|pair| match pair {
        [status, zone] => Some(((*status).to_owned(), (*zone).to_owned())),
        _ => None,
    }))
}

fn delete(vm: &VmOptions) -> Result<()> {
    if let Some((_, zone)) = vm_state(vm)? {
        gcloud(&strings(&["compute", "instances", "delete", &vm.name, "--project", &vm.project, "--zone", &zone, "--quiet"]))?;
    }
    ensure!(vm_state(vm)?.is_none(), "{} still exists after the delete", vm.name);
    println!("{} is gone", vm.name);
    Ok(())
}

// ---- Drive (rclone, native config on acenb) ---------------------------------------------------------------------------------------------

fn rclone(args: &[&str]) -> Result<String> {
    output("rclone", &strings(args), None)
}

fn read_status(vm: &VmOptions) -> Option<Value> {
    let text = rclone(&["cat", &format!("colab:{}/status.json", vm.remote_root)]).ok()?;
    serde_json::from_str(&text).ok()
}

fn export_present(vm: &VmOptions) -> bool {
    rclone(&["lsf", &format!("colab:{}/export/terra12b.tar", vm.remote_root)]).is_ok_and(|listing| !listing.trim().is_empty())
}

/// A fresh job must not see the previous run's status or stop files.
fn reset_remote_state(vm: &VmOptions) {
    let root = format!("colab:{}", vm.remote_root);
    let _ = rclone(&["deletefile", &format!("{root}/status.json")]);
    if let Ok(listing) = rclone(&["lsf", &root, "--include", "STOP-*.json"]) {
        for name in listing.lines().filter(|name| !name.is_empty()) {
            let _ = rclone(&["deletefile", &format!("{root}/{name}")]);
        }
    }
}

// ---- kit --------------------------------------------------------------------------------------------------------------------------------

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

fn md5_of(vm: &VmOptions, remote_file: &str) -> Result<String> {
    let line = rclone(&["md5sum", remote_file])?;
    let _ = vm;
    line.split_whitespace().next().map(str::to_owned).with_context(|| format!("no md5 for {remote_file}"))
}

fn kit(root: &Path, vm: &VmOptions, dir: &Path, allow_dirty: bool) -> Result<()> {
    std::fs::create_dir_all(dir)?;
    let dirty = output("git", &strings(&["-C", &root.to_string_lossy(), "status", "--porcelain", "--", "tools/trainer"]), None)?;
    ensure!(allow_dirty || dirty.trim().is_empty(), "tools/trainer has uncommitted changes (commit them, or --allow-dirty):\n{dirty}");
    let head = output("git", &strings(&["-C", &root.to_string_lossy(), "rev-parse", "--short=10", "HEAD"]), None)?;
    let file = format!("trainer-{}.tar.gz", head.trim());
    output("git", &strings(&["-C", &root.to_string_lossy(), "archive", "--format=tar.gz", "-o", &dir.join(&file).to_string_lossy(), "HEAD", "tools/trainer"]), None)?;
    let trainer_sha = sha256_hex(&std::fs::read(dir.join(&file))?);
    let stream = format!("colab:{}/data/stream", vm.remote_root);
    let manifest = rclone(&["cat", &format!("{stream}/manifest.json")]).context("no stream manifest on Drive yet")?;
    let parsed: Value = serde_json::from_str(&manifest)?;
    let shard_bytes: u64 = parsed["train"].as_array().map_or(0, |shards| shards.iter().filter_map(|shard| shard["size"].as_u64()).sum());
    let kit_json = json!({
        "trainer": {"file": file, "sha256": trainer_sha},
        "stream_manifest_sha256": sha256_hex(manifest.as_bytes()),
        "terra12": {"net.pt": md5_of(vm, "colab:h2/fit/net.pt")?, "meta.json": md5_of(vm, "colab:h2/fit/meta.json")?},
    });
    std::fs::write(dir.join("h2b.kit.json"), serde_json::to_vec_pretty(&kit_json)?)?;
    rclone(&["copy", &dir.to_string_lossy(), &format!("colab:{}/kit", vm.remote_root), "--transfers", "4"])?;
    // H2: 16,052 steps on 15.1 GB of tar at 1.57 s/step; the same bytes-to-steps ratio gives a rough ETA.
    let hours = shard_bytes as f64 / 15_118_090_240.0 * 16_052.0 * 1.57 / 3600.0;
    println!(
        "kit {file} ({trainer_sha}) uploaded; stream: {} train shards, {:.1} GB; ETA ~{hours:.1} h at 1.57 s/step (rough, scaled from H2)",
        parsed["train"].as_array().map_or(0, Vec::len),
        shard_bytes as f64 / 1e9
    );
    Ok(())
}

// ---- create / bootstrap ---------------------------------------------------------------------------------------------------------------------

/// Create in the first zone that has capacity, wait for the setup, seal, start. Returns the zone.
fn launch(root: &Path, vm: &VmOptions, run_secs: u64) -> Result<String> {
    let mut last = None;
    let mut zone = None;
    for candidate in &vm.zones {
        match gcloud(&create_args(vm, candidate, run_secs)) {
            Ok(_) => {
                zone = Some(candidate.clone());
                break;
            }
            Err(error) => {
                eprintln!("create in {candidate} failed: {error}");
                last = Some(error);
            }
        }
    }
    let Some(zone) = zone else {
        bail!("no zone had capacity: {}", last.map_or_else(String::new, |error| error.to_string()));
    };
    if let Err(error) = bootstrap(root, vm, &zone) {
        let _ = delete(vm);
        return Err(error.context("bootstrap failed, VM deleted"));
    }
    Ok(zone)
}

/// The recipient line the kernel's `keygen` prints.
fn parse_recipient(output: &str) -> Option<String> {
    output
        .lines()
        .find_map(|line| line.strip_prefix("RECIPIENT "))
        .map(str::trim)
        .filter(|recipient| recipient.starts_with("age1"))
        .map(str::to_owned)
}

fn bootstrap(root: &Path, vm: &VmOptions, zone: &str) -> Result<()> {
    let begin = Instant::now();
    loop {
        if ssh(vm, zone, "test -f /var/lib/baylee-setup.done", None).is_ok() {
            break;
        }
        ensure!(begin.elapsed() < Duration::from_secs(20 * 60), "the VM setup did not finish in 20 minutes");
        std::thread::sleep(Duration::from_secs(15));
    }
    let kernel = root.join("tools/trainer/h2b_kernel.py");
    gcloud(&strings(&[
        "compute", "scp", &kernel.to_string_lossy(), &format!("{}:~/h2b_kernel.py", vm.name),
        "--project", &vm.project, "--zone", zone, "--quiet", "--strict-host-key-checking=no",
    ]))?;
    let keygen = ssh(vm, zone, "sudo mkdir -p /mnt/work && sudo /opt/k/bin/python ~/h2b_kernel.py keygen", None)?;
    let recipient = parse_recipient(&keygen).context("the VM printed no recipient")?;
    let sealed = super::colab_seal::sealed_for(&recipient)?;
    let start = format!(
        "sudo env H2B_REMOTE_ROOT={} H2B_PROVISIONING={} H2_WORK=/mnt/work /opt/k/bin/python ~/h2b_kernel.py run",
        vm.remote_root, vm.provisioning
    );
    ssh(vm, zone, &start, Some(sealed.as_bytes()))?;
    Ok(())
}

// ---- watch ------------------------------------------------------------------------------------------------------------------------------

#[derive(Debug, PartialEq, Eq)]
enum Action {
    /// Export verified: delete the VM, success.
    Finish,
    /// The kernel reported an error or a stop point: delete the VM, failure (logs and checkpoint are on Drive).
    Abort(String),
    /// The VM is gone or stopped before the job is done.
    Recreate,
    Wait,
}

fn decide(state: Option<&str>, vm: Option<&str>, export_ok: bool) -> Action {
    match state {
        Some("done") if export_ok => return Action::Finish,
        Some("error") => return Action::Abort("kernel error".to_owned()),
        Some(stop) if stop.starts_with("STOP-") => return Action::Abort(format!("kernel {stop}")),
        _ => {}
    }
    match vm {
        None | Some("TERMINATED" | "STOPPED" | "SUSPENDED" | "STOPPING") => Action::Recreate,
        _ => Action::Wait,
    }
}

/// Seconds since the epoch of a kernel timestamp `YYYY-MM-DD HH:MM:SS` (UTC).
fn utc_epoch(text: &str) -> Option<i64> {
    let (date, clock) = text.split_once(' ')?;
    let mut d = date.split('-').map(|part| part.parse::<i64>().ok());
    let (year, month, day) = (d.next()??, d.next()??, d.next()??);
    let mut c = clock.split(':').map(|part| part.parse::<i64>().ok());
    let (hour, minute, second) = (c.next()??, c.next()??, c.next()??);
    // days from civil (Howard Hinnant)
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some((era * 146_097 + doe - 719_468) * 86_400 + hour * 3600 + minute * 60 + second)
}

/// A running VM whose kernel has not reported for this long is hung or dead: it is deleted rather than paid for until the cap.
const STALE_SECS: i64 = 45 * 60;

fn stamp() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    format!("[{secs}]")
}

fn watch(root: &Path, vm: &VmOptions, poll_secs: u64, max_recreate: u32, max_hours: f64) -> Result<()> {
    let begin = Instant::now();
    let deadline = Duration::from_secs_f64(max_hours * 3600.0);
    let mut recreated = 0;
    loop {
        let state_json = read_status(vm);
        let state = state_json.as_ref().and_then(|value| value["state"].as_str()).map(str::to_owned);
        let here = vm_state(vm)?;
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
        let age = state_json.as_ref().and_then(|value| value["utc"].as_str()).and_then(utc_epoch).map(|at| now - at);
        let mut action = decide(state.as_deref(), here.as_ref().map(|(status, _)| status.as_str()), state.as_deref() == Some("done") && export_present(vm));
        if action == Action::Wait && here.as_ref().is_some_and(|(status, _)| status == "RUNNING") && age.is_some_and(|age| age > STALE_SECS) {
            action = Action::Abort(format!("status.json is {} min old", age.unwrap_or(0) / 60));
        }
        println!("{} vm={:?} state={:?} age={age:?} action={action:?}", stamp(), here, state);
        match action {
            Action::Finish => {
                delete(vm)?;
                return Ok(());
            }
            Action::Abort(why) => {
                delete(vm)?;
                bail!("{why}; VM deleted, see colab:{}/status.json", vm.remote_root);
            }
            Action::Recreate => {
                if here.is_some() {
                    delete(vm)?;
                }
                ensure!(recreated < max_recreate, "VM lost {recreated} times, giving up");
                let remaining = deadline.saturating_sub(begin.elapsed()).as_secs();
                ensure!(remaining > 1800, "less than 30 minutes of the deadline left, not recreating");
                recreated += 1;
                match launch(root, vm, remaining.min(vm.max_run_hours * 3600)) {
                    Ok(zone) => println!("{} recreated in {zone} (#{recreated})", stamp()),
                    Err(error) => eprintln!("{} recreate failed: {error}", stamp()),
                }
            }
            Action::Wait => {}
        }
        if begin.elapsed() > deadline {
            let _ = delete(vm);
            bail!("deadline of {max_hours} h reached, VM deleted");
        }
        std::thread::sleep(Duration::from_secs(poll_secs));
    }
}

/// What is still missing before the kit can be built (empty = ready).
fn missing(root: &Path, vm: &VmOptions) -> Vec<&'static str> {
    let mut out = Vec::new();
    let has = |path: &str| rclone(&["lsf", &format!("colab:{}/{path}", vm.remote_root)]).is_ok_and(|listing| !listing.trim().is_empty());
    if !has("data/DATA-REPORT.md") {
        out.push("DATA-REPORT.md");
    }
    if !has("data/stream/manifest.json") {
        out.push("stream manifest");
    }
    let remote = output("git", &strings(&["-C", &root.to_string_lossy(), "ls-remote", "origin", "refs/heads/claude/stream-data"]), None);
    if remote.is_ok_and(|text| text.trim().is_empty()) {
        out.push("origin/claude/stream-data");
    }
    out
}

fn wait(root: &Path, vm: &VmOptions, poll_secs: u64) -> Result<()> {
    loop {
        let todo = missing(root, vm);
        println!("{} missing: {todo:?}", stamp());
        if todo.is_empty() {
            println!("READY");
            return Ok(());
        }
        std::thread::sleep(Duration::from_secs(poll_secs));
    }
}

fn status(vm: &VmOptions) -> Result<()> {
    let state = vm_state(vm)?;
    println!("vm: {state:?}");
    if let Some(value) = read_status(vm) {
        println!("status.json: {value}");
    }
    if let Some((status, zone)) = state
        && status == "RUNNING"
    {
        let command = "nvidia-smi --query-gpu=utilization.gpu,memory.used --format=csv,noheader; tail -n 4 /var/log/h2b-kernel.log | cut -c1-300; df -h /mnt/work | tail -1";
        match ssh(vm, &zone, command, None) {
            Ok(text) => println!("{text}"),
            Err(error) => println!("ssh: {error}"),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options(provisioning: &str) -> VmOptions {
        VmOptions {
            project: "p".into(),
            zones: vec!["europe-west4-a".into()],
            name: "vm".into(),
            machine: "g4-standard-48".into(),
            provisioning: provisioning.into(),
            max_run_hours: 12,
            disk_gb: 250,
            remote_root: "h2b".into(),
        }
    }

    #[test]
    fn spot_and_on_demand_differ_only_by_the_provisioning_model() {
        let spot = create_args(&options("spot"), "europe-west4-a", 43200);
        let demand = create_args(&options("on-demand"), "europe-west4-a", 43200);
        assert!(spot.contains(&"--provisioning-model=SPOT".to_owned()));
        assert!(!demand.iter().any(|arg| arg.contains("provisioning-model")));
        for args in [&spot, &demand] {
            assert!(args.contains(&"--max-run-duration=43200s".to_owned()));
            assert!(args.contains(&"--instance-termination-action=DELETE".to_owned()));
            assert!(args.contains(&"--no-service-account".to_owned()) && args.contains(&"--no-scopes".to_owned()));
        }
        assert_eq!(spot.len(), demand.len() + 1);
    }

    #[test]
    fn recipient_is_read_from_the_keygen_line() {
        assert_eq!(parse_recipient("noise\nRECIPIENT age1abc\n").as_deref(), Some("age1abc"));
        assert_eq!(parse_recipient("RECIPIENT AGE-SECRET-KEY-1"), None);
        assert_eq!(parse_recipient(""), None);
    }

    #[test]
    fn the_watcher_decides_from_state_and_vm() {
        assert_eq!(decide(Some("done"), Some("RUNNING"), true), Action::Finish);
        assert_eq!(decide(Some("done"), Some("TERMINATED"), false), Action::Recreate);   // done without a verified export: do it again
        assert_eq!(decide(Some("training"), None, false), Action::Recreate);
        assert_eq!(decide(Some("training"), Some("RUNNING"), false), Action::Wait);
        assert_eq!(decide(None, Some("PROVISIONING"), false), Action::Wait);
        assert!(matches!(decide(Some("error"), Some("RUNNING"), false), Action::Abort(_)));
        assert!(matches!(decide(Some("STOP-3"), None, false), Action::Abort(_)));
    }

    #[test]
    fn kernel_timestamps_are_read_as_utc() {
        assert_eq!(utc_epoch("1970-01-01 00:00:00"), Some(0));
        assert_eq!(utc_epoch("2026-12-12 21:11:24"), Some(1_797_109_884));
        assert_eq!(utc_epoch("not a time"), None);
    }

    #[test]
    fn the_startup_script_installs_packages_only() {
        assert!(STARTUP.contains("rclone") && !STARTUP.contains("h2b_kernel") && !STARTUP.contains("config"));
    }
}
