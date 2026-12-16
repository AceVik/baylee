//! The RL generation 1 learner job: PPO on the 18-layer net (terra12b-deep) from its own on-policy games against the house, the games' filtering
//! report, the export of the result and the mirror-pair gate (`tools/trainer/rl_g1_kernel.py`).
//!
//! The games are collected before (`cargo tools k2-collect --g1`, on bigace or a G4 actor) and filed on Drive as blocks under
//! `colab:rl/g1/records/<block>/`. The kit names every block by the sha256 of its manifest, so the learner trains on exactly the games the
//! collection report was read for. Its wait holds until the games are all there and the Kritiker 2 learner has released the GPU.
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::{Spec, Vm, output, rclone, sha256_hex, stamp, strings, trainer_archive, upload_kit, vm_state};

pub(super) const SPEC: Spec = Spec {
    label: "rl-g1",
    vm_name: "baylee-rl-g1",
    remote_root: "rl/g1",
    disk_gb: 400,
    max_run_hours: 14,
    kernel: "tools/trainer/rl_g1_kernel.py",
    env_prefix: "RLG1",
    fixed_env: &[("RLG1_WORK", "/mnt/work")],
    log: "/var/log/rl-g1-kernel.log",
    artifacts: &["fit/net.pt", "gate/result.json"],
};

const RECORDS: &str = "colab:rl/g1/records";
const PLAN: &str = "colab:rl/g1/plan.json";
const BASE: &str = "colab:rl/g0/terra12b-deep";
const H2_KIT: &str = "colab:h2/kit";
const K2_ROOT: &str = "colab:k2/learner";
const K2_VM: &str = "baylee-k2-learner";
const K2_SERVICE: &str = "k2-learner-watch.service";
/// The games of a generation (Selbstlernen-Plan 3.3; 16,000 when the critic failed K1).
const GAMES: u64 = 8_000;
/// More capped or abnormal games than this share of a format's collection stop the kit (the plan's block limit, 4 %).
const MAX_EXCLUDED: f64 = 0.04;

/// The sha256 of a Drive file, streamed through rclone (Drive keeps md5 only).
fn drive_sha256(remote_file: &str) -> Result<String> {
    let mut child = Command::new("rclone").args(["cat", remote_file]).stdout(Stdio::piped()).spawn().context("start rclone")?;
    let mut pipe = child.stdout.take().context("rclone pipe")?;
    let (mut hasher, mut buffer) = (Sha256::new(), vec![0_u8; 1 << 22]);
    loop {
        let read = pipe.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    ensure!(child.wait()?.success(), "rclone cat {remote_file} failed");
    Ok(hasher.finalize().iter().map(|byte| format!("{byte:02x}")).collect())
}

/// One block's counts, as `k2-collect` wrote them into its manifest.
#[derive(Debug, Default, Clone, PartialEq)]
pub(super) struct Counts {
    pub games: u64,
    pub answer_cap: u64,
    pub strict_aborts: u64,
}

/// `{format: counts}` over the block manifests; a block's format is the one it was planned for, never a record's own label (B29).
pub(super) fn per_format(blocks: &[(String, Value)]) -> std::collections::BTreeMap<String, Counts> {
    let mut out: std::collections::BTreeMap<String, Counts> = std::collections::BTreeMap::new();
    for (_, manifest) in blocks {
        let format = manifest["block"]["format"].as_str().unwrap_or("unknown").to_owned();
        let counts = out.entry(format).or_default();
        counts.games += manifest["counts"]["games"].as_u64().unwrap_or(0);
        counts.answer_cap += manifest["counts"]["answer_cap"].as_u64().unwrap_or(0);
        counts.strict_aborts += manifest["counts"]["strict_aborts"].as_u64().unwrap_or(0);
    }
    out
}

/// Why the collection cannot be trained on yet (empty = complete): every planned block filed, and each format's excluded share within the limit.
pub(super) fn collection_blockers(planned: &[String], filed: &[(String, Value)], expected_games: u64) -> Vec<String> {
    let mut out = Vec::new();
    for id in planned {
        if !filed.iter().any(|(name, _)| name == id) {
            out.push(format!("block {id} is not filed"));
        }
    }
    let formats = per_format(filed);
    let games: u64 = formats.values().map(|counts| counts.games).sum();
    if games < expected_games {
        out.push(format!("{games} of {expected_games} games filed"));
    }
    for (format, counts) in &formats {
        let excluded = (counts.answer_cap + counts.strict_aborts) as f64 / counts.games.max(1) as f64;
        if excluded > MAX_EXCLUDED {
            out.push(format!("{format}: {:.1} % of the games capped or aborted, above {:.0} %", excluded * 100.0, MAX_EXCLUDED * 100.0));
        }
    }
    out
}

/// Every block was collected for PPO (`on_policy_training`) by the net the kit trains from.
pub(super) fn provenance_blockers(filed: &[(String, Value)], net_sha256: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (id, manifest) in filed {
        if manifest["purpose"] != json!("on_policy_training") {
            out.push(format!("block {id}: purpose {} is not on_policy_training", manifest["purpose"]));
        }
        if manifest["net"]["source_checkpoint_sha256"] != json!(net_sha256) {
            out.push(format!("block {id}: collected by another net than the kit's terra12b-deep"));
        }
    }
    out
}

fn filed_blocks() -> Result<Vec<(String, Value)>> {
    let listing = rclone(&["lsf", "--dirs-only", RECORDS]).context("no records on Drive")?;
    let mut out = Vec::new();
    for dir in listing.lines().map(|line| line.trim_end_matches('/')).filter(|line| !line.is_empty()) {
        if let Ok(text) = rclone(&["cat", &format!("{RECORDS}/{dir}/manifest.json")])
            && let Ok(mut value) = serde_json::from_str::<Value>(&text)
        {
            // the kernel checks the file it downloads against this, byte for byte
            value["_raw_sha256"] = json!(sha256_hex(text.as_bytes()));
            out.push((dir.to_owned(), value));
        }
    }
    Ok(out)
}

fn planned_blocks() -> Result<(Vec<String>, u64)> {
    let plan: Value = serde_json::from_str(&rclone(&["cat", PLAN]).context("no plan.json: file the plan beside the records")?)?;
    let blocks = plan["blocks"].as_array().context("plan.json has no blocks")?;
    let ids = blocks.iter().filter_map(|block| block["id"].as_str().map(str::to_owned)).collect();
    let games = blocks.iter().filter_map(|block| block["deals"].as_u64()).sum();
    Ok((ids, games))
}

/// The critic is used only when the K1 gate of its learner said passed.
pub(super) fn k1_passed(gate: &Value) -> bool {
    gate["passed"] == json!(true)
}

pub(super) fn kit(root: &Path, vm: &Vm, dir: Option<&Path>, allow_dirty: bool) -> Result<()> {
    let dir: PathBuf = dir.map_or_else(|| PathBuf::from("/home/ace/baylee-training/rl/g1-kit"), Path::to_path_buf);
    let (planned, expected) = planned_blocks()?;
    ensure!(expected >= GAMES || std::env::var_os("RLG1_KIT_ALLOW_SHORT").is_some(), "the plan holds {expected} games, the generation needs {GAMES}");
    let filed = filed_blocks()?;
    let blockers = collection_blockers(&planned, &filed, expected);
    ensure!(blockers.is_empty(), "the collection is not ready: {}", blockers.join("; "));
    let (file, trainer_sha) = trainer_archive(root, &dir, allow_dirty)?;
    // the binaries (eval4 with CUDA, convert4, train_ops, trajectory_cache4, h2_pair) are one tarball built for this commit
    let bins: Vec<PathBuf> = std::fs::read_dir(&dir)?.filter_map(|entry| entry.ok().map(|entry| entry.path())).filter(|path| path.file_name().is_some_and(|name| name.to_string_lossy().starts_with("bin-rl-"))).collect();
    ensure!(bins.len() == 1, "{} files named bin-rl-* in {} (exactly one)", bins.len(), dir.display());
    let bin_name = bins[0].file_name().context("bin name")?.to_string_lossy().into_owned();
    let bin_sha = sha256_hex(&std::fs::read(&bins[0])?);
    let h2 = rclone(&["cat", &format!("{H2_KIT}/kit.sha256")]).context("no kit.sha256 in the H2 kit")?;
    let entry = |prefix: &str| -> Result<(String, String)> {
        let hits: Vec<_> = h2.lines().filter_map(|line| line.split_once(char::is_whitespace)).filter(|(_, name)| name.trim().starts_with(prefix)).collect();
        ensure!(hits.len() == 1, "kit.sha256 names {} files for {prefix:?}", hits.len());
        Ok((hits[0].0.to_owned(), hits[0].1.trim().to_owned()))
    };
    let (req_sha, req_name) = entry("baylee-venv.requirements")?;
    let (decks_sha, decks_name) = entry("live-decks-")?;
    let (t11_net, _) = entry("terra11-main/net.pt")?;
    // the critic: only a passed K1 reads it
    let gate = rclone(&["cat", &format!("{K2_ROOT}/k1-gate.json")]).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok());
    // RLG1_FORCE_CRITIC=1: the owner's decision of 16 Dec to use the K2 critic although K1 was missed narrowly (recorded in the kit)
    let forced = std::env::var_os("RLG1_FORCE_CRITIC").is_some_and(|value| value == "1");
    let critic = match gate.as_ref().filter(|gate| forced || k1_passed(gate)) {
        Some(gate) => Some(json!({"src": format!("{K2_ROOT}/critic/critic.baked.pt"), "sha256": drive_sha256(&format!("{K2_ROOT}/critic/critic.baked.pt"))?,
                                  "gate_report": format!("{K2_ROOT}/k1-gate.json"), "k1_passed": k1_passed(gate), "forced_by_owner": forced && !k1_passed(gate)})),
        None => None,
    };
    let net_sha = drive_sha256(&format!("{BASE}/net.pt"))?;
    let provenance = provenance_blockers(&filed, &net_sha);
    ensure!(provenance.is_empty(), "the collection is not the base net's on-policy games: {}", provenance.join("; "));
    let meta_sha = drive_sha256(&format!("{BASE}/meta.json"))?;
    let blocks: Vec<Value> = filed.iter().map(|(id, manifest)| json!({"id": id, "sha256": manifest["_raw_sha256"]})).collect();
    let kit_json = json!({
        "trainer": {"file": file, "sha256": trainer_sha},
        "bins": {"file": bin_name, "sha256": bin_sha},
        "requirements": {"src": format!("{H2_KIT}/{req_name}"), "sha256": req_sha},
        "live_decks": {"src": format!("{H2_KIT}/{decks_name}"), "sha256": decks_sha},
        "base": {"src": BASE, "files": {"net.pt": net_sha, "meta.json": meta_sha}, "fp16_export": "colab:rl/g0/terra12b-deep.tar"},
        "terra11_main": {"net_sha256": t11_net, "fp16_export": "colab:h2/export/terra11-main.tar"},
        "critic": critic,
        "records": {"src": RECORDS, "blocks": blocks, "per_format": per_format(&filed).into_iter().map(|(format, counts)| (format, json!({"games": counts.games, "answer_cap": counts.answer_cap, "strict_aborts": counts.strict_aborts}))).collect::<serde_json::Map<_, _>>()},
        // generation 1 trains on complete returns (lambda 1); the critic, when K1 passed, is the advantages' baseline only
        "lambda": 1.0,
        "beta_kl_by_format": "standard=0.10,highlander=0.02,commander=0.02",
        "pilot_class": "terra-low",
    });
    std::fs::write(dir.join("rl-g1.kit.json"), serde_json::to_vec_pretty(&kit_json)?)?;
    upload_kit(&dir, vm)?;
    println!("kit {file} ({trainer_sha}) uploaded to colab:{}/kit; {} blocks; critic {}", vm.remote_root, blocks.len(), if let Some(critic) = &critic { if critic["forced_by_owner"] == json!(true) { "K2 (K1 NOT passed, forced by the owner)" } else { "K2 (K1 passed)" } } else { "none: the base value head (K1 not passed or not read)" });
    Ok(())
}

/// What still holds the generation back: the games, the K2 learner's state, its VM, its watcher.
pub(super) fn blockers(collection: &[String], k2_state: Option<&str>, k2_vm_present: bool, watcher_active: bool) -> Vec<String> {
    let mut out = collection.to_vec();
    match k2_state {
        Some("done" | "error") => {}
        Some(stop) if stop.starts_with("STOP-") => {}
        other => out.push(format!("the K2 learner state is {other:?}, not done/error/STOP")),
    }
    if k2_vm_present {
        out.push(format!("VM {K2_VM} still exists"));
    }
    if watcher_active {
        out.push(format!("{K2_SERVICE} is still active"));
    }
    out
}

pub(super) fn wait(_root: &Path, vm: &Vm, poll_secs: u64) -> Result<()> {
    let mut clear_polls = 0;
    loop {
        let collection = match (planned_blocks(), filed_blocks()) {
            (Ok((planned, expected)), Ok(filed)) => collection_blockers(&planned, &filed, expected),
            (Err(error), _) | (_, Err(error)) => vec![format!("{error}")],
        };
        let k2_state = rclone(&["cat", &format!("{K2_ROOT}/status.json")]).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok()).and_then(|value| value["state"].as_str().map(str::to_owned));
        let k2_vm = match vm_state(&Vm { name: K2_VM.to_owned(), ..vm.clone() }) {
            Ok(state) => state.is_some(),
            Err(error) => {
                eprintln!("{} gcloud: {error}", stamp());
                true
            }
        };
        let active = output("systemctl", &strings(&["--user", "is-active", K2_SERVICE]), None).is_ok_and(|text| text.trim() == "active");
        let todo = blockers(&collection, k2_state.as_deref(), k2_vm, active);
        println!("{} blockers: {todo:?}", stamp());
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

    fn block(format: &str, games: u64, cap: u64) -> (String, Value) {
        (format!("{format}-{games}-{cap}"), json!({"block": {"format": format}, "counts": {"games": games, "answer_cap": cap, "strict_aborts": 0}}))
    }

    #[test]
    fn the_format_of_a_block_is_the_planned_one_and_counts_add_up() {
        let formats = per_format(&[block("highlander", 1000, 5), block("highlander", 500, 0), block("standard", 1000, 0)]);
        assert_eq!(formats["highlander"], Counts { games: 1500, answer_cap: 5, strict_aborts: 0 });
        assert_eq!(formats["standard"].games, 1000);
    }

    #[test]
    fn every_planned_block_must_be_filed_and_the_excluded_share_stay_below_the_limit() {
        let filed = vec![block("standard", 1000, 0), block("commander", 1000, 50)];
        let planned: Vec<String> = filed.iter().map(|(id, _)| id.clone()).collect();
        let todo = collection_blockers(&planned, &filed, 2000);
        assert_eq!(todo.len(), 1, "{todo:?}");
        assert!(todo[0].contains("commander"));
        let mut more = planned.clone();
        more.push("missing".into());
        assert!(collection_blockers(&more, &filed, 3000).iter().any(|text| text.contains("missing")));
        let fine = vec![block("standard", 1000, 0), block("commander", 1000, 39)];
        let fine_ids: Vec<String> = fine.iter().map(|(id, _)| id.clone()).collect();
        assert!(collection_blockers(&fine_ids, &fine, 2000).is_empty());
    }

    #[test]
    fn the_critic_is_read_only_after_a_passed_k1() {
        assert!(k1_passed(&json!({"passed": true})));
        assert!(!k1_passed(&json!({"passed": false})));
        assert!(!k1_passed(&json!({})));
    }

    #[test]
    fn the_gpu_is_free_only_after_the_k2_learner_ended_its_vm_is_gone_and_its_watcher_stopped() {
        assert!(blockers(&[], Some("done"), false, false).is_empty());
        assert!(blockers(&[], Some("STOP-2"), false, false).is_empty());
        assert_eq!(blockers(&[], Some("fit"), false, false).len(), 1);
        assert_eq!(blockers(&[], Some("done"), true, true).len(), 2);
        assert_eq!(blockers(&["games".into()], None, true, true).len(), 4);
    }

    #[test]
    fn a_block_of_another_purpose_or_another_net_is_not_training_data() {
        let mut ok = block("standard", 1000, 0);
        ok.1["purpose"] = json!("on_policy_training");
        ok.1["net"] = json!({"source_checkpoint_sha256": "aa"});
        assert!(provenance_blockers(&[ok.clone()], "aa").is_empty());
        assert_eq!(provenance_blockers(&[ok.clone()], "bb").len(), 1);
        ok.1["purpose"] = json!("evaluation");
        assert_eq!(provenance_blockers(&[ok], "aa").len(), 1);
    }
}
