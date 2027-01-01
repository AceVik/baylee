//! Negative metadata checks. Neither a complete position nor a model is present.
#![cfg(feature = "onnx")]

use baylee_train_ops::files::{hex, sha256};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use std::{fs, path::Path, process::Command};

fn rejects(root: &Path, bindings: &Value, message: &str) {
    let pins = root.join("pins.json");
    fs::write(&pins, serde_json::to_vec(bindings).unwrap()).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_puzzle4"))
        .current_dir(root)
        .args([
            "--choice-pairs",
            "manifest.json",
            "--opening-bindings",
            "pins.json",
            "--model",
            "absent",
            "--out",
            "out",
        ])
        .output()
        .unwrap();
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert!(error.contains(message), "expected {message}, got {error}");
    assert!(!root.join("out").exists());
}

#[test]
fn opening_cannot_fall_back_to_legacy_or_change_its_role() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let manifest = root.join("manifest.json");
    let mut pairs = json!([{"split":"fit","position":"start","win":"w","loss":"l"}]);
    fs::write(&manifest, pairs.to_string()).unwrap();
    let empty = hex(&Sha256::digest([]));
    let mut pins = json!([{
        "split":"fit", "start_step":"first_main", "position_sha256":empty,
        "preset_sha256":empty, "view_sha256":empty, "pending_sha256":empty,
        "win_sha256":empty, "loss_sha256":empty
    }]);
    rejects(root, &json!([]), "one binding per opening");
    pins[0]["split"] = json!("dev");
    rejects(root, &pins, "opening split changed");
    pins[0]["split"] = json!("fit");
    pins[0]["start_step"] = json!("CombatBegin");
    rejects(root, &pins, "unknown opening start_step");
    pins[0]["start_step"] = json!("combat_begin");
    let start = root.join("start");
    fs::write(&start, "{}").unwrap();
    rejects(root, &pins, "opening position changed");
    pins[0]["position_sha256"] = json!(sha256(&start).unwrap());
    rejects(root, &pins, "missing field");
    fs::write(
        &start,
        r#"{"start_step":"first_main","start_step":"combat_begin"}"#,
    )
    .unwrap();
    pins[0]["position_sha256"] = json!(sha256(&start).unwrap());
    rejects(root, &pins, "duplicate field");
    pairs[0]["additional_losses"] = json!(["extra"]);
    fs::write(&manifest, pairs.to_string()).unwrap();
    rejects(root, &pins, "unbound additional losses");
}
