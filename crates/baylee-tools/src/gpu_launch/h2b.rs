//! The terra12b fit's kit and its wait (data report, stream manifest and the stream-data branch).
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result};
use serde_json::{Value, json};

use super::{Spec, Vm, output, rclone, sha256_hex, stamp, strings, trainer_archive, upload_kit};

pub(super) const SPEC: Spec = Spec {
    label: "h2b-fit",
    vm_name: "baylee-h2b-fit",
    remote_root: "h2b",
    disk_gb: 250,
    max_run_hours: 12,
    kernel: "tools/trainer/h2b_kernel.py",
    env_prefix: "H2B",
    fixed_env: &[("H2_WORK", "/mnt/work")],
    log: "/var/log/h2b-kernel.log",
    artifacts: &["export/terra12b.tar"],
};

fn md5_of(remote_file: &str) -> Result<String> {
    let line = rclone(&["md5sum", remote_file])?;
    line.split_whitespace().next().map(str::to_owned).with_context(|| format!("no md5 for {remote_file}"))
}

pub(super) fn kit(root: &Path, vm: &Vm, dir: Option<&Path>, allow_dirty: bool) -> Result<()> {
    let dir: PathBuf = dir.map_or_else(|| PathBuf::from("/home/ace/baylee-training/h2b/kit"), Path::to_path_buf);
    let (file, trainer_sha) = trainer_archive(root, &dir, allow_dirty)?;
    let stream = format!("colab:{}/data/stream", vm.remote_root);
    let manifest = rclone(&["cat", &format!("{stream}/manifest.json")]).context("no stream manifest on Drive yet")?;
    let parsed: Value = serde_json::from_str(&manifest)?;
    let shard_bytes: u64 = parsed["train"].as_array().map_or(0, |shards| shards.iter().filter_map(|shard| shard["size"].as_u64()).sum());
    let kit_json = json!({
        "trainer": {"file": file, "sha256": trainer_sha},
        "stream_manifest_sha256": sha256_hex(manifest.as_bytes()),
        "terra12": {"net.pt": md5_of("colab:h2/fit/net.pt")?, "meta.json": md5_of("colab:h2/fit/meta.json")?},
    });
    std::fs::write(dir.join("h2b.kit.json"), serde_json::to_vec_pretty(&kit_json)?)?;
    upload_kit(&dir, vm)?;
    // H2: 16,052 steps on 15.1 GB of tar at 1.57 s/step; the same bytes-to-steps ratio gives a rough ETA.
    let hours = shard_bytes as f64 / 15_118_090_240.0 * 16_052.0 * 1.57 / 3600.0;
    println!(
        "kit {file} ({trainer_sha}) uploaded; stream: {} train shards, {:.1} GB; ETA ~{hours:.1} h at 1.57 s/step (rough, scaled from H2)",
        parsed["train"].as_array().map_or(0, Vec::len),
        shard_bytes as f64 / 1e9
    );
    Ok(())
}

/// What is still missing before the kit can be built (empty = ready).
fn missing(root: &Path, vm: &Vm) -> Vec<&'static str> {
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

pub(super) fn wait(root: &Path, vm: &Vm, poll_secs: u64) -> Result<()> {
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

