//! `k2-pack upload`: packs from the build host to Drive, then the manifest.
//!
//! Runs where `rclone` is configured. Each pack is fetched by `rsync` into
//! `--staging`, checked against its entry's sha256, copied to
//! `REMOTE/pack-NNNN/` and removed; the credentials never leave this machine.
//! A pack is done when its three files are on the remote with the listed sizes.
//! `manifest.json` lists the packs in the order a learner follows them; it
//! says `complete` only when every pack the build planned is there.

use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{Context as _, Result, bail, ensure};
use serde_json::{Value, json};

use super::Options;
use super::check::{entries, verify};
use super::units::gate_ranges;

fn sh(command: &mut Command, what: &str) -> Result<Vec<u8>> {
    let out = command
        .output()
        .with_context(|| format!("starting {what}"))?;
    ensure!(
        out.status.success(),
        "{what} failed ({}): {}",
        out.status,
        String::from_utf8_lossy(&out.stderr).trim()
    );
    Ok(out.stdout)
}

fn remote_files(remote: &str) -> Result<Vec<(String, u64)>> {
    let mut cmd = Command::new("rclone");
    cmd.args(["lsjson", "-R", "--files-only", remote]);
    let out = cmd.output().context("starting rclone")?;
    if !out.status.success() {
        // A folder that is not there yet lists as an error with exit code 3.
        if out.status.code() == Some(3) {
            return Ok(Vec::new());
        }
        bail!(
            "rclone lsjson {remote}: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    let list: Value = serde_json::from_slice(&out.stdout)?;
    Ok(list
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|f| Some((f["Path"].as_str()?.to_owned(), f["Size"].as_u64()?)))
        .collect())
}

fn sha256_of(path: &Path) -> Result<String> {
    let out = sh(Command::new("sha256sum").arg(path), "sha256sum")?;
    Ok(String::from_utf8_lossy(&out)
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .to_owned())
}

/// One pass, or with `--follow` passes every half minute until the `--last`
/// packs of this shard are on the remote (the build is still producing them).
pub fn run(o: &Options) -> Result<()> {
    ensure!(
        !o.follow || o.last != usize::MAX,
        "--follow needs --last, the number of packs the build makes"
    );
    loop {
        let finished = pass(o)?;
        if !o.follow || finished {
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_secs(30));
    }
}

/// Whether every pack of this shard up to `--last` is on the remote.
fn pass(o: &Options) -> Result<bool> {
    ensure!(
        !o.from.is_empty() && !o.staging.as_os_str().is_empty() && !o.remote.is_empty(),
        "--from HOST:DIR --staging DIR --remote REMOTE"
    );
    let expected: usize = o.last;
    let mut moved = 0_usize;
    let local = o.staging.join("entries");
    fs::create_dir_all(&local)?;
    sh(
        Command::new("rsync")
            .args(["-a", "--include=pack-*.json", "--exclude=*"])
            .arg(format!("{}/entries/", o.from))
            .arg(format!("{}/", local.display())),
        "rsync entries",
    )?;
    let all = entries(&local)?;
    let ranges = gate_ranges(&o.gate_seeds)?;
    let check = verify(&all, &ranges)?;
    let mut there = remote_files(&o.remote)?;
    let mut listed = Vec::new();
    for (entry, _) in &all {
        let name = entry["name"].as_str().context("name")?;
        let files: Vec<(String, u64)> = [
            ("small.tar".to_owned(), entry["bytes"]["small_tar"].as_u64()),
            (
                format!("sets/{name}/pack.bin"),
                entry["bytes"]["pack_bin"].as_u64(),
            ),
            (
                format!("sets/{name}/pack.idx"),
                entry["bytes"]["pack_idx"].as_u64(),
            ),
        ]
        .into_iter()
        .map(|(p, s)| Ok((p, s.context("size")?)))
        .collect::<Result<_>>()?;
        if let Some((i, n)) = o.shard
            && entry["index"].as_u64().unwrap_or(0) % n != i
        {
            continue;
        }
        let done = files.iter().all(|(p, s)| {
            there
                .iter()
                .any(|(tp, ts)| *tp == format!("{name}/{p}") && ts == s)
        });
        if !done {
            let staged = o.staging.join("packs").join(name);
            if staged.exists() {
                fs::remove_dir_all(&staged)?;
            }
            fs::create_dir_all(&staged)?;
            sh(
                Command::new("rsync")
                    .arg("-a")
                    .arg(format!("{}/packs/{name}/", o.from))
                    .arg(format!("{}/", staged.display())),
                "rsync pack",
            )?;
            for (kind, path) in [
                ("small_tar", "small.tar".to_owned()),
                ("pack_bin", format!("sets/{name}/pack.bin")),
                ("pack_idx", format!("sets/{name}/pack.idx")),
            ] {
                let digest = sha256_of(&staged.join(&path))?;
                ensure!(
                    Some(digest.as_str()) == entry["sha256"][kind].as_str(),
                    "{name}/{path}: sha256 differs from the entry"
                );
            }
            sh(
                Command::new("rclone")
                    .args([
                        "copy",
                        "--transfers",
                        "4",
                        "--drive-chunk-size",
                        "64M",
                        "-q",
                    ])
                    .arg(&staged)
                    .arg(format!("{}/{name}", o.remote)),
                "rclone copy",
            )?;
            fs::remove_dir_all(&staged)?;
            there = remote_files(&o.remote)?;
            ensure!(
                files.iter().all(|(p, s)| there
                    .iter()
                    .any(|(tp, ts)| *tp == format!("{name}/{p}") && ts == s)),
                "{name}: not complete on the remote after the copy"
            );
            eprintln!("k2-pack: {name} uploaded");
        }
        if o.prune_source {
            let (host, dir) = o
                .from
                .split_once(':')
                .context("--prune-source needs --from HOST:DIR")?;
            sh(
                Command::new("ssh")
                    .arg(host)
                    .arg(format!("rm -rf '{dir}/packs/{name}'")),
                "ssh rm",
            )?;
        }
        listed.push(entry.clone());
        moved += 1;
    }
    if o.shard.is_some() {
        // A shard only moves packs; the run without --shard writes the manifest.
        return Ok(moved
            == (1..=expected)
                .filter(|n| o.shard.is_none_or(|(i, m)| *n as u64 % m == i))
                .count());
    }
    let sum = |split: &str, what: &str| {
        listed
            .iter()
            .map(|e| e[what][split].as_u64().unwrap_or(0))
            .sum::<u64>()
    };
    let manifest = json!({
        "schema": "k2-packs/1",
        "round": "r0",
        "complete": expected != usize::MAX && listed.len() == expected,
        "order": "pack-NNNN ascending is the order a learner follows them (critic5 --follow joins sorted names)",
        "split": listed.first().map(|e| e["split"].clone()),
        "gate_check": check,
        "totals": {
            "packs": listed.len(),
            "frames": {"total": sum("total", "frames"), "train": sum("train", "frames"), "calibration": sum("calibration", "frames"), "gate": sum("gate", "frames"), "other": sum("other", "frames")},
            "games": {"total": sum("total", "games"), "train": sum("train", "games"), "calibration": sum("calibration", "games"), "gate": sum("gate", "games")},
            "bytes": {"pack_bin": sum("pack_bin", "bytes"), "pack_idx": sum("pack_idx", "bytes"), "small_tar": sum("small_tar", "bytes")},
        },
        "layout": "NAME/small.tar (tables, markers, plan, cache: unpack into NAME/) + NAME/sets/NAME/pack.bin + pack.idx",
        "packs": listed,
    });
    let path = o.staging.join("manifest.json");
    fs::write(&path, serde_json::to_string_pretty(&manifest)?)?;
    sh(
        Command::new("rclone")
            .args(["copyto", "-q"])
            .arg(&path)
            .arg(format!("{}/manifest.json", o.remote)),
        "rclone manifest",
    )?;
    let check_path = o.staging.join("gate-check.json");
    fs::write(
        &check_path,
        serde_json::to_string_pretty(&manifest["gate_check"])?,
    )?;
    sh(
        Command::new("rclone")
            .args(["copyto", "-q"])
            .arg(&check_path)
            .arg(format!("{}/gate-check.json", o.remote)),
        "rclone gate-check",
    )?;
    eprintln!(
        "k2-pack: manifest of {} packs on {}",
        listed.len(),
        o.remote
    );
    Ok(listed.len() == expected)
}
