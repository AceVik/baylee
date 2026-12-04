//! The CLI preview lists pending admissions from an explicit selection.

use std::process::Command;

#[test]
fn dry_run_omits_cards_already_in_the_pool() {
    let result = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["batch", "--card", "Aetheric Amplifier", "--dry-run"])
        .output()
        .expect("run xtask batch preview");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let preview = String::from_utf8(result.stdout).expect("UTF-8 preview");
    assert_eq!(preview.trim(), "batch: --dry-run, nothing written");
}
