//! Local Adventure. The coordinator and both workers dial the loopback
//! gateway. Only the coordinator learns the throwaway realm database URL.

#[cfg(test)]
mod tests;

use super::{
    STATE_FILE, StackState,
    postgres::LocalPostgres,
    services::{ManagedChild, probe_http_200, staged_exe},
};
use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use std::{
    fs, io,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant},
};

pub(super) const DATABASE: &str = "baylee_realm_dev";
const WORKERS: [&str; 2] = ["baylee-world-server-1", "baylee-world-server-2"];
const REALM_TOKEN: &str = "BAYLEE_REALM_TOKEN";
const WORKER_TOKEN: &str = "BAYLEE_WORLD_TOKEN";

pub(super) struct Credentials {
    realm: String,
    worker: String,
}

impl Credentials {
    pub(super) fn generate() -> Result<Self> {
        Ok(Self {
            realm: crate::secret::hex(32)?,
            worker: crate::secret::hex(32)?,
        })
    }
}

/// Always override the calling shell, including when Adventure is disabled.
pub(super) fn configure_gateway(cmd: &mut Command, credentials: Option<&Credentials>) {
    if let Some(keys) = credentials {
        cmd.env(REALM_TOKEN, &keys.realm)
            .env(WORKER_TOKEN, &keys.worker);
    } else {
        cmd.env_remove(REALM_TOKEN).env_remove(WORKER_TOKEN);
    }
}

fn process(bin_dir: &Path, binary: &str, port: u16) -> Command {
    let mut cmd = Command::new(staged_exe(bin_dir, binary));
    // Whitelist the common process environment. In particular never inherit
    // the developer's production URL, auth tokens or unrelated service keys.
    cmd.env_clear();
    for key in [
        "SYSTEMROOT",
        "WINDIR",
        "TMP",
        "TEMP",
        "TMPDIR",
        "RUST_BACKTRACE",
        "BAYLEE_WORLD_CONTENT",
        "BAYLEE_REALM_LOG",
        "BAYLEE_WORLD_LOG",
    ] {
        if let Some(value) = std::env::var_os(key) {
            cmd.env(key, value);
        }
    }
    cmd.env("BAYLEE_WORLD_GATEWAY", format!("ws://127.0.0.1:{port}"));
    cmd
}

fn worker(bin_dir: &Path, port: u16, credentials: &Credentials) -> Command {
    let mut cmd = process(bin_dir, "baylee-world-server", port);
    // Let the worker use its full default capacity. Either local process
    // can then host the complete pack if its peer is stopped.
    cmd.env(WORKER_TOKEN, &credentials.worker);
    cmd
}

fn realm(bin_dir: &Path, port: u16, credentials: &Credentials, database: &str) -> Command {
    let mut cmd = process(bin_dir, "baylee-realm", port);
    cmd.env(REALM_TOKEN, &credentials.realm)
        .env("DATABASE_URL", database);
    // Only the coordinator resolves its credential source at startup.
    for key in [
        "BAYLEE_REALM_STORY_MODEL",
        "BAYLEE_REALM_STORY_REMOTE_LIMIT",
        "BAYLEE_ADVENTURE_KEYCHAIN",
        "BAYLEE_ADVENTURE_ENV_FILE",
    ] {
        if let Some(value) = std::env::var_os(key) {
            cmd.env(key, value);
        }
    }
    cmd
}

pub(super) fn start(
    pg: &LocalPostgres,
    bin_dir: &Path,
    logs_dir: &Path,
    port: u16,
    credentials: &Credentials,
) -> Result<Vec<ManagedChild>> {
    let mut children = vec![ManagedChild::spawn(
        "baylee-realm",
        &mut realm(bin_dir, port, credentials, &pg.url(DATABASE)),
        logs_dir,
    )?];
    for name in WORKERS {
        children.push(ManagedChild::spawn(
            name,
            &mut worker(bin_dir, port, credentials),
            logs_dir,
        )?);
    }
    // A connected realm alone cannot serve a player. Wait for its readiness
    // signal and both socket registrations before opening the client.
    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        for child in &mut children {
            if let Some(status) = child.exited()? {
                bail!(
                    "{} exited early with {status}, see {}",
                    child.name(),
                    logs_dir.display()
                );
            }
        }
        if ready(port, WORKERS.len()) {
            println!("Adventure realm ready with two world workers.");
            return Ok(children);
        }
        std::thread::sleep(Duration::from_millis(150));
    }
    bail!(
        "Adventure did not report two workers and a ready realm, see {}",
        logs_dir.display()
    )
}

#[derive(Deserialize)]
struct Health {
    online: bool,
    workers: usize,
}

fn health(body: &str) -> Option<Health> {
    #[derive(Deserialize)]
    struct Gateway {
        ok: bool,
        world: Health,
    }
    let response: Gateway = serde_json::from_str(body).ok()?;
    response.ok.then_some(response.world)
}

fn ready(port: u16, expected: usize) -> bool {
    probe_http_200(port, "/health")
        .as_deref()
        .and_then(health)
        .is_some_and(|state| state.online && state.workers == expected)
}

pub(super) fn report(body: Option<&str>) -> bool {
    let Some(state) = body.and_then(health) else {
        println!("  adventure: no world health from gateway");
        return false;
    };
    let up = state.online && state.workers > 0;
    println!(
        "  adventure: {} ({} of {} workers connected)",
        if up { "up" } else { "DOWN" },
        state.workers,
        WORKERS.len()
    );
    up
}

/// Like `stack down`, signal the supervisor. Only it can identify a worker
/// by its owned Child handle. No OS signal is sent to a recorded PID.
fn request(state_dir: &Path, supervisor: u32, slot: u8) -> PathBuf {
    state_dir.join(format!("fail-worker-{supervisor}-{slot}"))
}

fn take_request(state_dir: &Path, slot: u8) -> io::Result<bool> {
    match fs::remove_file(request(state_dir, std::process::id(), slot)) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

/// A previous development run could have died with a pending request and
/// the same process number. Clear its requests under the supervisor lock.
pub(super) fn clear_requests(state_dir: &Path) -> Result<()> {
    for (slot, _) in (1_u8..).zip(WORKERS) {
        take_request(state_dir, slot)?;
    }
    Ok(())
}

pub(super) fn fail_worker(state_dir: &Path, slot: u8) -> Result<i32> {
    // Serialize the readiness check and the command. Two simultaneous
    // requests for different slots must never both claim success.
    let request_lock = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(state_dir.join("fail-worker.lock"))?;
    request_lock
        .try_lock()
        .context("another worker failure is pending")?;
    let raw = fs::read(state_dir.join(STATE_FILE)).context("no running stack in this directory")?;
    let state: StackState = serde_json::from_slice(&raw)?;
    ensure!(state.world, "this stack was started without --world");
    ensure!(
        ready(state.gateway_port, WORKERS.len()),
        "a ready realm with two workers is required"
    );
    let path = request(state_dir, state.supervisor_pid, slot);
    fs::File::create_new(&path).context("could not request Adventure worker failure")?;
    let deadline = Instant::now() + Duration::from_secs(20);
    while Instant::now() < deadline {
        if !path.try_exists()? && ready(state.gateway_port, 1) {
            println!("Adventure worker {slot} stopped. The realm is online with one worker.");
            return Ok(0);
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    let _ = fs::remove_file(path);
    bail!("the realm did not confirm one remaining worker, check stack status and logs")
}

/// One deliberate failure per run. Unexpected exits still fail the stack.
pub(super) fn check_requests(state_dir: &Path, children: &mut Vec<ManagedChild>) -> Result<()> {
    if let Some(index) = requested_worker(state_dir, children.iter().map(ManagedChild::name))? {
        let worker = children[index].name();
        // ManagedChild::drop kills and waits. The remaining children
        // stay under the same exit checks as an ordinary stack.
        drop(children.remove(index));
        println!("Stopped {worker} to exercise Adventure failover.");
    }
    Ok(())
}

fn requested_worker(
    state_dir: &Path,
    children: impl Iterator<Item = &'static str>,
) -> Result<Option<usize>> {
    let mut positions = [None; WORKERS.len()];
    for (index, child) in children.enumerate() {
        if let Some(slot) = WORKERS.iter().position(|name| *name == child) {
            positions[slot] = Some(index);
        }
    }
    if positions.iter().all(Option::is_some) {
        for (slot, position) in (1_u8..).zip(positions) {
            if take_request(state_dir, slot)? {
                return Ok(position);
            }
        }
    }
    Ok(None)
}
