//! The Kritiker 2 stage-1 learner job: its kit (trainer, hashes of everything the kernel fetches) and its wait (the round-0 packs complete and
//! the GCP GPU free: the terra12b fit ended, its VM gone, its watcher not running).
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};

use super::{Spec, Vm, output, rclone, sha256_hex, stamp, strings, trainer_archive, upload_kit, vm_state};

pub(super) const SPEC: Spec = Spec {
    label: "k2-learner",
    vm_name: "baylee-k2-learner",
    remote_root: "k2/learner",
    disk_gb: 250,
    max_run_hours: 30,
    kernel: "tools/trainer/k2_kernel.py",
    env_prefix: "K2",
    fixed_env: &[],
    log: "/var/log/k2-kernel.log",
    artifacts: &["critic/critic.pt", "k1-gate.json"],
};

const PACKS: &str = "colab:k2/r0/packs";
const H2_KIT: &str = "colab:h2/kit";
const H2B_VM: &str = "baylee-h2b-fit";
const H2B_STATUS: &str = "colab:h2b/status.json";
const H2B_SERVICE: &str = "h2b-watch.service";

/// The sha256 a kit manifest (`sha256sum` lines) names for the one file whose name starts with `prefix`.
fn manifest_entry(manifest: &str, prefix: &str) -> Result<(String, String)> {
    let hits: Vec<(String, String)> = manifest
        .lines()
        .filter_map(|line| line.split_once(char::is_whitespace))
        .map(|(sha, name)| (sha.to_owned(), name.trim().to_owned()))
        .filter(|(_, name)| if prefix.contains('/') { name == prefix } else { !name.contains('/') && name.starts_with(prefix) })
        .collect();
    ensure!(hits.len() == 1, "kit.sha256 names {} files for {prefix:?}", hits.len());
    Ok((hits[0].0.clone(), hits[0].1.clone()))
}

/// Why the packs are not usable yet (empty = complete and clean).
fn packs_blockers(manifest: &Value) -> Vec<String> {
    let mut out = Vec::new();
    if manifest["complete"] != json!(true) {
        out.push("packs manifest is not complete".to_owned());
    }
    let check = &manifest["gate_check"];
    if check["gate_seeds_in_packs"] != json!(0) || check["deals_in_two_splits_or_packs"] != json!(0) {
        out.push("gate check: a gate seed in the packs, or a deal in two splits".to_owned());
    }
    if manifest["packs"].as_array().is_none_or(Vec::is_empty) {
        out.push("manifest lists no packs".to_owned());
    }
    out
}

pub(super) fn kit(root: &Path, vm: &Vm, dir: Option<&Path>, allow_dirty: bool) -> Result<()> {
    let dir: PathBuf = dir.map_or_else(|| PathBuf::from("/home/ace/baylee-training/k2/learner-kit"), Path::to_path_buf);
    let manifest = rclone(&["cat", &format!("{PACKS}/manifest.json")]).context("no packs manifest on Drive")?;
    let parsed: Value = serde_json::from_str(&manifest)?;
    let blockers = packs_blockers(&parsed);
    if !blockers.is_empty() {
        bail!("the packs are not ready: {}", blockers.join("; "));
    }
    let (file, trainer_sha) = trainer_archive(root, &dir, allow_dirty)?;
    let h2 = rclone(&["cat", &format!("{H2_KIT}/kit.sha256")]).context("no kit.sha256 in the H2 kit")?;
    let (ops_sha, ops_name) = manifest_entry(&h2, "bin-ops-")?;
    let (req_sha, req_name) = manifest_entry(&h2, "baylee-venv.requirements")?;
    let (net_sha, _) = manifest_entry(&h2, "terra11-main/net.pt")?;
    let (meta_sha, _) = manifest_entry(&h2, "terra11-main/meta.json")?;
    let kit_json = json!({
        "trainer": {"file": file, "sha256": trainer_sha},
        "ops": {"src": format!("{H2_KIT}/{ops_name}"), "sha256": ops_sha},
        "requirements": {"src": format!("{H2_KIT}/{req_name}"), "sha256": req_sha},
        // the net round 0 was played by: its own value head is the base head of K1
        "init": {"src": format!("{H2_KIT}/terra11-main"), "files": {"net.pt": net_sha, "meta.json": meta_sha}},
        "packs_manifest_sha256": sha256_hex(manifest.as_bytes()),
        "packs": {"count": parsed["packs"].as_array().map_or(0, Vec::len), "totals": parsed["totals"]},
    });
    std::fs::write(dir.join("k2.kit.json"), serde_json::to_vec_pretty(&kit_json)?)?;
    upload_kit(&dir, vm)?;
    println!(
        "kit {file} ({trainer_sha}) uploaded to colab:{}/kit; {} packs, frames {}; init terra11-main",
        vm.remote_root,
        kit_json["packs"]["count"],
        parsed["totals"]["frames"]
    );
    Ok(())
}

/// What still holds the GPU back (empty = go): the packs, the terra12b state, its VM, its watcher.
fn blockers(packs: Option<&Value>, h2b_state: Option<&str>, h2b_vm_present: bool, watcher_active: bool) -> Vec<String> {
    let mut out = packs.map_or_else(|| vec!["no packs manifest".to_owned()], packs_blockers);
    match h2b_state {
        Some("done" | "error") => {}
        Some(stop) if stop.starts_with("STOP-") => {}
        other => out.push(format!("terra12b state is {other:?}, not done/error/STOP")),
    }
    if h2b_vm_present {
        out.push(format!("VM {H2B_VM} still exists"));
    }
    if watcher_active {
        out.push(format!("{H2B_SERVICE} is still active"));
    }
    out
}

pub(super) fn wait(_root: &Path, vm: &Vm, poll_secs: u64) -> Result<()> {
    let mut clear_polls = 0;
    loop {
        let packs = rclone(&["cat", &format!("{PACKS}/manifest.json")]).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok());
        let h2b_state = rclone(&["cat", H2B_STATUS]).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok()).and_then(|value| value["state"].as_str().map(str::to_owned));
        let h2b_vm = match vm_state(&Vm { name: H2B_VM.to_owned(), ..vm.clone() }) {
            Ok(state) => state.is_some(),
            Err(error) => {
                eprintln!("{} gcloud: {error}", stamp());
                true // not known: not clear
            }
        };
        let active = output("systemctl", &strings(&["--user", "is-active", H2B_SERVICE]), None).is_ok_and(|text| text.trim() == "active");
        let todo = blockers(packs.as_ref(), h2b_state.as_deref(), h2b_vm, active);
        println!("{} blockers: {todo:?}", stamp());
        // two clear polls in a row: a VM that is absent between a preemption and its recreation must not count
        clear_polls = if todo.is_empty() { clear_polls + 1 } else { 0 };
        if clear_polls >= 2 {
            println!("READY");
            return Ok(());
        }
        std::thread::sleep(Duration::from_secs(poll_secs));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KIT: &str = "e04  baylee-venv.requirements.txt\n506  bin-main-df2.tar.zst\n230  bin-ops-b22.tar.zst\n3a9  terra11-main/net.pt\na19  terra11-main/meta.json\n";

    #[test]
    fn the_kit_manifest_names_one_file_per_prefix() {
        assert_eq!(manifest_entry(KIT, "bin-ops-").unwrap(), ("230".to_owned(), "bin-ops-b22.tar.zst".to_owned()));
        assert_eq!(manifest_entry(KIT, "terra11-main/net.pt").unwrap().0, "3a9");
        assert!(manifest_entry(KIT, "bin-").is_err(), "two bin- files");
        assert!(manifest_entry(KIT, "missing").is_err());
    }

    fn manifest(complete: bool, seeds: u32, twice: u32) -> Value {
        json!({"complete": complete, "gate_check": {"gate_seeds_in_packs": seeds, "deals_in_two_splits_or_packs": twice}, "packs": [{"name": "pack-0001"}]})
    }

    #[test]
    fn the_packs_must_be_complete_and_clean() {
        assert!(packs_blockers(&manifest(true, 0, 0)).is_empty());
        assert_eq!(packs_blockers(&manifest(false, 0, 0)).len(), 1);
        assert_eq!(packs_blockers(&manifest(true, 1, 0)).len(), 1);
        assert_eq!(packs_blockers(&manifest(true, 0, 2)).len(), 1);
    }

    #[test]
    fn the_gpu_is_free_only_after_terra12b_ended_its_vm_is_gone_and_its_watcher_stopped() {
        let ok = manifest(true, 0, 0);
        assert!(blockers(Some(&ok), Some("done"), false, false).is_empty());
        assert!(blockers(Some(&ok), Some("STOP-3"), false, false).is_empty());
        assert_eq!(blockers(Some(&ok), Some("training"), false, false).len(), 1, "no VM during a preemption gap is not an end");
        assert_eq!(blockers(Some(&ok), Some("done"), true, false).len(), 1);
        assert_eq!(blockers(Some(&ok), Some("done"), false, true).len(), 1);
        assert_eq!(blockers(None, None, true, true).len(), 4);
    }
}
