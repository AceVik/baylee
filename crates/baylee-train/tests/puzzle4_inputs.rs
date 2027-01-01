//! Metadata rejection must precede model loading, output creation and replay.
#![cfg(feature = "onnx")]

use std::fs;
use std::process::Command;

#[test]
fn pair_import_rejects_scenario_overrides_before_loading_a_model() {
    let dir = tempfile::tempdir().unwrap();
    let manifest = dir.path().join("manifest.json");
    fs::write(
        &manifest,
        r#"[{"split":"fit","position":"start.json","win":"absent","loss":"absent"}]"#,
    )
    .unwrap();
    let out = dir.path().join("out");
    for (mode, field) in [
        ("--choice-pairs", "start_step"),
        ("--timing-pairs", "starting_tapped"),
    ] {
        // A single unsupported key suffices. No position, witness or weights.
        fs::write(
            dir.path().join("start.json"),
            format!(r#"{{"{field}":null}}"#),
        )
        .unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_puzzle4"))
            .arg(mode)
            .arg(&manifest)
            .arg("--out")
            .arg(&out)
            .arg("--model")
            .arg(dir.path().join("missing-model"))
            .output()
            .unwrap();
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success());
        assert!(error.contains("FirstMain"), "{error}");
        assert!(
            error.contains(&format!("unknown field `{field}`")),
            "{error}"
        );
        assert!(!out.exists());
    }
}
