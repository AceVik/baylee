//! `cargo tools gpu-launch --job <h2b|k2-learner|rl-g1> <plan|kit|create|watch|wait|status|delete>`: a fit on a GCP G4 VM, Drive as the store.
//!
//! One launcher for the jobs that run as a single kernel file on a spot G4 (`h2b`: the terra12b fit; `rl-g1`: PPO generation 1 on the 18-layer net and its gate; `k2-learner`: the Kritiker 2 stage-1 fit
//! and its K1 reading). What differs per job is a `Spec` (names, kernel file, environment, the artifacts that prove it finished) plus its `kit`
//! and `wait` (`h2b.rs`, `k2_learner.rs`). `h2b-launch` stays as the old spelling of `gpu-launch --job h2b`.
//!
//! - `kit`: the trainer (git archive of `tools/trainer` at HEAD) and the hashes the kernel verifies, uploaded to `colab:<root>/kit`.
//! - `create`: one G4 VM (spot or on-demand), the package-install startup script, then over `gcloud compute ssh`: the VM generates an ephemeral
//!   age identity in /dev/shm and prints its recipient, this tool seals the `colab` remote to it in memory (`colab_seal`, never `gdrive`) and
//!   pipes the ciphertext to the kernel's stdin. Nothing is written to a file or printed.
//! - `watch`: on acenb; a VM that disappears (spot preemption) or stops before the job is done is recreated and resumes from the newest
//!   checkpoint on Drive; a VM whose kernel reported `done` (artifacts verified on Drive), `error` or a stop point is deleted. A hard
//!   deadline deletes it in any case; `--max-run-duration` with DELETE on the VM is the backstop if this watcher dies.
//! - `status`, `delete`, `plan` (prints the gcloud arguments), `wait` (blocks until the job's preconditions hold).
mod h2b;
mod k2_learner;
mod rl_g1;

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail, ensure};
use clap::{Parser, Subcommand, ValueEnum};
use serde_json::Value;
use sha2::{Digest, Sha256};

/// What differs between the jobs.
pub(crate) struct Spec {
    pub(crate) label: &'static str,
    pub(crate) vm_name: &'static str,
    pub(crate) remote_root: &'static str,
    pub(crate) disk_gb: u32,
    pub(crate) max_run_hours: u64,
    /// The kernel file in the checkout, and the environment prefix its settings use (`H2B_REMOTE_ROOT`, `K2_PROVISIONING`, ...).
    pub(crate) kernel: &'static str,
    pub(crate) env_prefix: &'static str,
    /// Extra fixed environment of the kernel's start line (`H2_WORK=/mnt/work`).
    pub(crate) fixed_env: &'static [(&'static str, &'static str)],
    pub(crate) log: &'static str,
    /// Paths under the remote root that exist once the job is done; `state: done` counts only with all of them.
    pub(crate) artifacts: &'static [&'static str],
}

#[derive(Clone, Copy, ValueEnum, PartialEq, Eq, Debug)]
pub(crate) enum Job {
    H2b,
    K2Learner,
    RlG1,
}

impl Job {
    fn spec(self) -> &'static Spec {
        match self {
            Job::H2b => &h2b::SPEC,
            Job::K2Learner => &k2_learner::SPEC,
            Job::RlG1 => &rl_g1::SPEC,
        }
    }
}

/// Package installs only (as `gcp/vm-setup-gpu.sh`): rclone, uv, the kernel's own python for pyrage.
const STARTUP: &str = "#!/bin/bash
set -euo pipefail
[ -f /var/lib/baylee-setup.done ] && exit 0
export DEBIAN_FRONTEND=noninteractive NEEDRESTART_MODE=l NEEDRESTART_SUSPEND=1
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
#[command(name = "gpu-launch", about = "A fit on a GCP G4 VM")]
struct Cli {
    /// Which job: its kernel, kit and defaults.
    #[arg(long, value_enum)]
    job: Job,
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
    /// Default: the job's.
    #[arg(long)]
    name: Option<String>,
    #[arg(long, default_value = "g4-standard-48")]
    machine: String,
    /// `spot` (the quota that exists) or `on-demand` (G4 quota is 0 on this project).
    #[arg(long, default_value = "spot", value_parser = ["spot", "on-demand"])]
    provisioning: String,
    /// The VM is deleted by Google after this many hours, whatever happens (hard cap). Default: the job's.
    #[arg(long)]
    max_run_hours: Option<u64>,
    #[arg(long)]
    disk_gb: Option<u32>,
    /// Folder under the `colab:` remote (kit, fit, status.json, the outputs). Default: the job's.
    #[arg(long)]
    remote_root: Option<String>,
    /// Settings handed to the kernel as environment, `NAME=value` (names of the job's prefix only).
    #[arg(long = "env")]
    env: Vec<String>,
}

/// `VmOptions` with the job's defaults filled in.
#[derive(Clone)]
pub(crate) struct Vm {
    job: Job,
    project: String,
    zones: Vec<String>,
    name: String,
    machine: String,
    provisioning: String,
    max_run_hours: u64,
    disk_gb: u32,
    remote_root: String,
    env: Vec<(String, String)>,
}

impl Vm {
    fn resolve(job: Job, options: VmOptions) -> Result<Self> {
        let spec = job.spec();
        let mut env = Vec::new();
        for item in &options.env {
            let (key, value) = item.split_once('=').with_context(|| format!("--env {item}: NAME=value"))?;
            ensure!(
                key.starts_with(spec.env_prefix) && key.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'),
                "--env {key}: only {}* names are passed on",
                spec.env_prefix
            );
            ensure!(value.chars().all(|c| c.is_ascii_alphanumeric() || "._-/".contains(c)), "--env {key}: the value has characters outside [A-Za-z0-9._/-]");
            env.push((key.to_owned(), value.to_owned()));
        }
        Ok(Self {
            job,
            project: options.project,
            zones: options.zones,
            name: options.name.unwrap_or_else(|| spec.vm_name.to_owned()),
            machine: options.machine,
            provisioning: options.provisioning,
            max_run_hours: options.max_run_hours.unwrap_or(spec.max_run_hours),
            disk_gb: options.disk_gb.unwrap_or(spec.disk_gb),
            remote_root: options.remote_root.unwrap_or_else(|| spec.remote_root.to_owned()),
            env,
        })
    }

    fn spec(&self) -> &'static Spec {
        self.job.spec()
    }
}

#[derive(Subcommand)]
enum Sub {
    /// Print the `gcloud compute instances create` arguments for the first zone.
    Plan,
    /// Build and upload the kit (trainer archive of HEAD, the hashes the kernel checks).
    Kit {
        /// Where the kit is staged before the upload (default: the job's folder under /home/ace/baylee-training).
        #[arg(long)]
        dir: Option<PathBuf>,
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
    /// Block (one check per `--poll-secs`, no busy loop) until the job's preconditions hold; exits 0 when all are there.
    Wait {
        #[arg(long, default_value_t = 300)]
        poll_secs: u64,
    },
    /// VM state, GPU use, status.json and the kernel log tail.
    Status,
    /// Delete the VM.
    Delete,
}

/// `h2b-launch ...` is `gpu-launch --job h2b ...`.
pub(super) fn run_h2b(root: &Path, args: &[String]) -> Result<()> {
    let mut all = vec!["--job".to_owned(), "h2b".to_owned()];
    all.extend(args.iter().cloned());
    run(root, &all)
}

pub(super) fn run(root: &Path, args: &[String]) -> Result<()> {
    let cli = Cli::try_parse_from(std::iter::once("gpu-launch".to_owned()).chain(args.iter().cloned()))?;
    let vm = Vm::resolve(cli.job, cli.vm)?;
    match cli.command {
        Sub::Plan => {
            println!("gcloud {}", create_args(&vm, &vm.zones[0], vm.max_run_hours * 3600).join(" "));
            Ok(())
        }
        Sub::Kit { dir, allow_dirty } => match vm.job {
            Job::H2b => h2b::kit(root, &vm, dir.as_deref(), allow_dirty),
            Job::K2Learner => k2_learner::kit(root, &vm, dir.as_deref(), allow_dirty),
            Job::RlG1 => rl_g1::kit(root, &vm, dir.as_deref(), allow_dirty),
        },
        Sub::Create => {
            reset_remote_state(&vm);
            let zone = launch(root, &vm, vm.max_run_hours * 3600)?;
            println!("{} created in {zone} ({}) and started", vm.name, vm.provisioning);
            Ok(())
        }
        Sub::Watch { poll_secs, max_recreate, max_hours } => watch(root, &vm, poll_secs, max_recreate, max_hours),
        Sub::Wait { poll_secs } => match vm.job {
            Job::H2b => h2b::wait(root, &vm, poll_secs),
            Job::K2Learner => k2_learner::wait(root, &vm, poll_secs),
            Job::RlG1 => rl_g1::wait(root, &vm, poll_secs),
        },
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
fn create_args(vm: &Vm, zone: &str, run_secs: u64) -> Vec<String> {
    let mut args = strings(&["compute", "instances", "create", &vm.name]);
    args.extend(strings(&[
        "--project", &vm.project, "--zone", zone, "--machine-type", &vm.machine,
        "--image-family=ubuntu-accelerator-2404-amd64-with-nvidia-595", "--image-project=ubuntu-os-accelerator-images",
        &format!("--boot-disk-size={}GB", vm.disk_gb), "--boot-disk-type=hyperdisk-balanced",
        "--no-service-account", "--no-scopes", "--maintenance-policy=TERMINATE",
        &format!("--max-run-duration={run_secs}s"), "--instance-termination-action=DELETE",
        &format!("--labels=job={}", vm.spec().label),
    ]));
    if vm.provisioning == "spot" {
        args.push("--provisioning-model=SPOT".to_owned());
    }
    // the script has commas: gcloud's alternate delimiter syntax (^~^) keeps it one value
    args.push(format!("--metadata=^~^startup-script={STARTUP}"));
    args
}

fn ssh_args(vm: &Vm, zone: &str, command: &str) -> Vec<String> {
    strings(&[
        "compute", "ssh", &vm.name, "--project", &vm.project, "--zone", zone, "--quiet",
        "--strict-host-key-checking=no", "--command", command,
    ])
}

fn ssh(vm: &Vm, zone: &str, command: &str, stdin: Option<&[u8]>) -> Result<String> {
    output("gcloud", &ssh_args(vm, zone, command), stdin)
}

/// `(status, zone)` of the VM if it exists.
fn vm_state(vm: &Vm) -> Result<Option<(String, String)>> {
    let listed = gcloud(&strings(&[
        "compute", "instances", "list", "--project", &vm.project,
        &format!("--filter=name={}", vm.name), "--format=value(status,zone.basename())",
    ]))?;
    Ok(listed.split_whitespace().collect::<Vec<_>>().chunks(2).next().and_then(|pair| match pair {
        [status, zone] => Some(((*status).to_owned(), (*zone).to_owned())),
        _ => None,
    }))
}

fn delete(vm: &Vm) -> Result<()> {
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

/// `Ok(None)`: no status.json (yet) or an unreadable one. `Err`: Drive could not be asked (a network error is not "no status").
fn read_status(vm: &Vm) -> Result<Option<Value>> {
    match rclone(&["cat", &format!("colab:{}/status.json", vm.remote_root)]) {
        Ok(text) => Ok(serde_json::from_str(&text).ok()),
        Err(error) if is_not_found(&error.to_string()) => Ok(None),
        Err(error) => Err(error),
    }
}

/// rclone says so when the object or folder is absent (as opposed to a connection or auth error).
fn is_not_found(message: &str) -> bool {
    let lower = message.to_ascii_lowercase();
    lower.contains("not found") || lower.contains("doesn't exist") || lower.contains("does not exist")
}

/// Every artifact the job names is on Drive (the verification that `state: done` is not a promise).
fn artifacts_present(vm: &Vm) -> Result<bool> {
    for path in vm.spec().artifacts {
        match rclone(&["lsf", &format!("colab:{}/{path}", vm.remote_root)]) {
            Ok(listing) if !listing.trim().is_empty() => {}
            Ok(_) => return Ok(false),
            Err(error) if is_not_found(&error.to_string()) => return Ok(false),
            Err(error) => return Err(error),
        }
    }
    Ok(true)
}

/// A fresh job must not see the previous run's status or stop files.
fn reset_remote_state(vm: &Vm) {
    let root = format!("colab:{}", vm.remote_root);
    let _ = rclone(&["deletefile", &format!("{root}/status.json")]);
    if let Ok(listing) = rclone(&["lsf", &root, "--include", "STOP-*.json"]) {
        for name in listing.lines().filter(|name| !name.is_empty()) {
            let _ = rclone(&["deletefile", &format!("{root}/{name}")]);
        }
    }
}

// ---- helpers the jobs' kits share -------------------------------------------------------------------------------------------------------

pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

/// `git archive` of `tools/trainer` at HEAD into `dir`; returns (file name, sha256). Refuses uncommitted changes there unless allowed.
pub(crate) fn trainer_archive(root: &Path, dir: &Path, allow_dirty: bool) -> Result<(String, String)> {
    std::fs::create_dir_all(dir)?;
    let dirty = output("git", &strings(&["-C", &root.to_string_lossy(), "status", "--porcelain", "--", "tools/trainer"]), None)?;
    ensure!(allow_dirty || dirty.trim().is_empty(), "tools/trainer has uncommitted changes (commit them, or --allow-dirty):\n{dirty}");
    let head = output("git", &strings(&["-C", &root.to_string_lossy(), "rev-parse", "--short=10", "HEAD"]), None)?;
    let file = format!("trainer-{}.tar.gz", head.trim());
    output("git", &strings(&["-C", &root.to_string_lossy(), "archive", "--format=tar.gz", "-o", &dir.join(&file).to_string_lossy(), "HEAD", "tools/trainer"]), None)?;
    let sha = sha256_hex(&std::fs::read(dir.join(&file))?);
    Ok((file, sha))
}

pub(crate) fn upload_kit(dir: &Path, vm: &Vm) -> Result<()> {
    rclone(&["copy", &dir.to_string_lossy(), &format!("colab:{}/kit", vm.remote_root), "--transfers", "4"]).map(|_| ())
}

// ---- create / bootstrap ---------------------------------------------------------------------------------------------------------------------

/// Create in the first zone that has capacity, wait for the setup, seal, start. Returns the zone.
fn launch(root: &Path, vm: &Vm, run_secs: u64) -> Result<String> {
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

/// `sudo env PREFIX_REMOTE_ROOT=... PREFIX_PROVISIONING=... <fixed> <--env items> python ~/kernel.py run`; every value was checked in `Vm::resolve`.
fn start_command(vm: &Vm, file: &str) -> String {
    let spec = vm.spec();
    let mut env = vec![
        format!("{}_REMOTE_ROOT={}", spec.env_prefix, vm.remote_root),
        format!("{}_PROVISIONING={}", spec.env_prefix, vm.provisioning),
    ];
    env.extend(spec.fixed_env.iter().map(|(key, value)| format!("{key}={value}")));
    env.extend(vm.env.iter().map(|(key, value)| format!("{key}={value}")));
    format!("sudo env {} /opt/k/bin/python ~/{file} run", env.join(" "))
}

fn bootstrap(root: &Path, vm: &Vm, zone: &str) -> Result<()> {
    let begin = Instant::now();
    loop {
        if ssh(vm, zone, "test -f /var/lib/baylee-setup.done", None).is_ok() {
            break;
        }
        ensure!(!matches!(vm_state(vm), Ok(None)), "the VM is gone (spot preemption during its setup)");
        ensure!(begin.elapsed() < Duration::from_secs(20 * 60), "the VM setup did not finish in 20 minutes");
        std::thread::sleep(Duration::from_secs(15));
    }
    let spec = vm.spec();
    let kernel = root.join(spec.kernel);
    let file = kernel.file_name().and_then(|name| name.to_str()).context("kernel file name")?.to_owned();
    gcloud(&strings(&[
        "compute", "scp", &kernel.to_string_lossy(), &format!("{}:~/{file}", vm.name),
        "--project", &vm.project, "--zone", zone, "--quiet", "--strict-host-key-checking=no",
    ]))?;
    let keygen = ssh(vm, zone, &format!("sudo mkdir -p /mnt/work && sudo /opt/k/bin/python ~/{file} keygen"), None)?;
    let recipient = parse_recipient(&keygen).context("the VM printed no recipient")?;
    let sealed = crate::colab_seal::sealed_for(&recipient)?;
    let start = start_command(vm, &file);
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

/// A watcher that has not got one answer from gcloud and Drive for this long gives up (and still tries to delete the VM): #611.
const OUTAGE_LIMIT_SECS: u64 = 30 * 60;
/// The longest pause between two attempts during an outage.
const BACKOFF_CAP_SECS: u64 = 300;

#[derive(Debug, PartialEq, Eq)]
enum Retry {
    /// Ask again after this many seconds.
    After(u64),
    GiveUp,
}

/// What to do after a failed observation: `failing_secs` since the first failure of the current run of failures, `failures` of them so far.
/// The pause doubles from `poll_secs` up to five minutes; after thirty minutes of failing in a row the watch gives up.
fn retry_decision(failing_secs: u64, failures: u32, poll_secs: u64) -> Retry {
    if failing_secs >= OUTAGE_LIMIT_SECS {
        return Retry::GiveUp;
    }
    let pause = poll_secs.max(1).saturating_mul(1_u64 << failures.saturating_sub(1).min(16));
    Retry::After(pause.min(BACKOFF_CAP_SECS.max(poll_secs)))
}

/// Delete the VM; a transient failure is retried by the same rule, the final failure is returned.
fn delete_retrying(vm: &Vm, poll_secs: u64) -> Result<()> {
    let (begin, mut failures) = (Instant::now(), 0);
    loop {
        match delete(vm) {
            Ok(()) => return Ok(()),
            Err(error) => {
                failures += 1;
                match retry_decision(begin.elapsed().as_secs(), failures, poll_secs) {
                    Retry::After(pause) => {
                        eprintln!("{} delete failed ({error:#}), retry in {pause} s", stamp());
                        std::thread::sleep(Duration::from_secs(pause));
                    }
                    Retry::GiveUp => return Err(error.context(format!("{} could not be deleted for {} min", vm.name, OUTAGE_LIMIT_SECS / 60))),
                }
            }
        }
    }
}

/// One look at Drive and the VM; any network or gcloud error is an `Err` (never mistaken for "no status" or "no VM").
struct Observed {
    state_json: Option<Value>,
    here: Option<(String, String)>,
    export_ok: bool,
}

fn observe(vm: &Vm) -> Result<Observed> {
    let state_json = read_status(vm)?;
    let here = vm_state(vm)?;
    let export_ok = state_json.as_ref().and_then(|value| value["state"].as_str()) == Some("done") && artifacts_present(vm)?;
    Ok(Observed { state_json, here, export_ok })
}

fn watch(root: &Path, vm: &Vm, poll_secs: u64, max_recreate: u32, max_hours: f64) -> Result<()> {
    let begin = Instant::now();
    let deadline = Duration::from_secs_f64(max_hours * 3600.0);
    let mut recreated = 0;
    let (mut failing_since, mut failures): (Option<Instant>, u32) = (None, 0);
    loop {
        if begin.elapsed() > deadline {
            let _ = delete_retrying(vm, poll_secs);
            bail!("deadline of {max_hours} h reached, VM deleted");
        }
        let seen = match observe(vm) {
            Ok(seen) => {
                (failing_since, failures) = (None, 0);
                seen
            }
            Err(error) => {
                let since = *failing_since.get_or_insert_with(Instant::now);
                failures += 1;
                match retry_decision(since.elapsed().as_secs(), failures, poll_secs) {
                    Retry::After(pause) => {
                        eprintln!("{} observation failed ({error:#}), retry in {pause} s", stamp());
                        std::thread::sleep(Duration::from_secs(pause));
                        continue;
                    }
                    Retry::GiveUp => {
                        let deleted = delete(vm);
                        bail!("no answer from gcloud/Drive for {} min ({error:#}); delete attempt: {deleted:?}", since.elapsed().as_secs() / 60);
                    }
                }
            }
        };
        let Observed { state_json, here, export_ok } = seen;
        let state = state_json.as_ref().and_then(|value| value["state"].as_str()).map(str::to_owned);
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
        let age = state_json.as_ref().and_then(|value| value["utc"].as_str()).and_then(utc_epoch).map(|at| now - at);
        let mut action = decide(state.as_deref(), here.as_ref().map(|(status, _)| status.as_str()), export_ok);
        if action == Action::Wait && here.as_ref().is_some_and(|(status, _)| status == "RUNNING") && age.is_some_and(|age| age > STALE_SECS) {
            action = Action::Abort(format!("status.json is {} min old", age.unwrap_or(0) / 60));
        }
        println!("{} vm={:?} state={:?} age={age:?} action={action:?}", stamp(), here, state);
        match action {
            Action::Finish => {
                delete_retrying(vm, poll_secs)?;
                return Ok(());
            }
            Action::Abort(why) => {
                delete_retrying(vm, poll_secs)?;
                bail!("{why}; VM deleted, see colab:{}/status.json", vm.remote_root);
            }
            Action::Recreate => {
                if here.is_some() {
                    delete_retrying(vm, poll_secs)?;
                }
                ensure!(recreated < max_recreate, "VM lost {recreated} times, giving up");
                let remaining = deadline.saturating_sub(begin.elapsed()).as_secs();
                ensure!(remaining > 1800, "less than 30 minutes of the deadline left, not recreating");
                recreated += 1;
                match launch(root, vm, remaining.min(vm.max_run_hours * 3600)) {
                    Ok(zone) => println!("{} recreated in {zone} (#{recreated})", stamp()),
                    Err(error) => eprintln!("{} recreate failed: {error:#}", stamp()),
                }
            }
            Action::Wait => {}
        }
        std::thread::sleep(Duration::from_secs(poll_secs));
    }
}

fn status(vm: &Vm) -> Result<()> {
    let state = vm_state(vm)?;
    println!("vm: {state:?}");
    if let Ok(Some(value)) = read_status(vm) {
        println!("status.json: {value}");
    }
    if let Some((status, zone)) = state
        && status == "RUNNING"
    {
        let command = &format!("nvidia-smi --query-gpu=utilization.gpu,memory.used --format=csv,noheader; tail -n 4 {} | cut -c1-300; df -h /mnt/work | tail -1", vm.spec().log);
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

    fn vm(job: Job, provisioning: &str, env: &[&str]) -> Vm {
        let options = VmOptions {
            project: "p".into(),
            zones: vec!["europe-west4-a".into()],
            name: None,
            machine: "g4-standard-48".into(),
            provisioning: provisioning.into(),
            max_run_hours: None,
            disk_gb: None,
            remote_root: None,
            env: env.iter().map(|item| (*item).to_owned()).collect(),
        };
        Vm::resolve(job, options).unwrap()
    }

    fn options(provisioning: &str) -> Vm {
        vm(Job::H2b, provisioning, &[])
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
    fn the_jobs_have_their_own_defaults_and_start_lines() {
        let h2b = vm(Job::H2b, "spot", &[]);
        assert_eq!((h2b.name.as_str(), h2b.remote_root.as_str(), h2b.disk_gb, h2b.max_run_hours), ("baylee-h2b-fit", "h2b", 250, 12));
        assert_eq!(
            start_command(&h2b, "h2b_kernel.py"),
            "sudo env H2B_REMOTE_ROOT=h2b H2B_PROVISIONING=spot H2_WORK=/mnt/work /opt/k/bin/python ~/h2b_kernel.py run"
        );
        let k2 = vm(Job::K2Learner, "spot", &["K2_MAX_STEPS=900"]);
        assert_eq!(k2.remote_root, "k2/learner");
        assert_eq!(
            start_command(&k2, "k2_kernel.py"),
            "sudo env K2_REMOTE_ROOT=k2/learner K2_PROVISIONING=spot K2_MAX_STEPS=900 /opt/k/bin/python ~/k2_kernel.py run"
        );
        assert!(create_args(&k2, "europe-west4-a", 3600).contains(&"--labels=job=k2-learner".to_owned()));
    }

    #[test]
    fn only_the_jobs_own_settings_reach_the_start_line() {
        for bad in ["H2B_X=1", "K2_X=1;rm", "K2_x=1", "K2_X=$(id)", "K2_X"] {
            let options = VmOptions { project: "p".into(), zones: vec![], name: None, machine: "m".into(), provisioning: "spot".into(),
                                      max_run_hours: None, disk_gb: None, remote_root: None, env: vec![bad.into()] };
            assert!(Vm::resolve(Job::K2Learner, options).is_err(), "{bad}");
        }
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
    fn a_terminated_vm_whose_job_ended_is_deleted_not_left_to_bill() {
        assert_eq!(decide(Some("done"), Some("TERMINATED"), true), Action::Finish);
        assert!(matches!(decide(Some("error"), Some("TERMINATED"), false), Action::Abort(_)));
        assert!(matches!(decide(Some("STOP-4"), Some("STOPPED"), false), Action::Abort(_)));
    }

    #[test]
    fn a_transient_error_is_retried_with_backoff_and_only_a_long_outage_gives_up() {
        // pauses double from the poll interval to the five-minute cap
        let pauses: Vec<Retry> = (1..=7).map(|failures| retry_decision(0, failures, 60)).collect();
        assert_eq!(pauses, [60, 120, 240, 300, 300, 300, 300].map(Retry::After));
        // never a give-up before thirty minutes of failing in a row
        assert_eq!(retry_decision(OUTAGE_LIMIT_SECS - 1, 12, 60), Retry::After(300));
        assert_eq!(retry_decision(OUTAGE_LIMIT_SECS, 13, 60), Retry::GiveUp);
        assert_eq!(retry_decision(3 * 3600, 1, 60), Retry::GiveUp);
        // a poll interval above the cap is kept, a zero one does not spin
        assert_eq!(retry_decision(0, 1, 600), Retry::After(600));
        assert_eq!(retry_decision(0, 1, 0), Retry::After(1));
        assert_eq!(retry_decision(0, u32::MAX, 60), Retry::After(300));
    }

    #[test]
    fn only_an_absent_object_counts_as_no_status() {
        assert!(is_not_found("rclone cat failed: 2026/12/16 ERROR : object not found"));
        assert!(is_not_found("directory not found"));
        assert!(!is_not_found("Get \"https://www.googleapis.com/drive/v3/files\": dial tcp: lookup: no such host"));
        assert!(!is_not_found("couldn't connect: i/o timeout"));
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
