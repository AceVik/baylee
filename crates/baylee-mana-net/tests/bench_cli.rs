//! The bench and model tool as a swap of the model uses it
//! (`MANA-CLIENT-TESTPLAN.md` K2, K3): it writes the sidecar of the built-in
//! model, and it refuses a kernel this machine does not run.
//!
//! It runs the tool as a process, so not on `wasm32`, where there is none.
#![cfg(not(target_family = "wasm"))]

use std::process::Command;

const BENCH: &str = env!("CARGO_BIN_EXE_mana_bench");

fn at(path: &str) -> String {
    format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))
}

/// The bench as a child process. Under `qemu-user` (a cross-built test run
/// by an emulator) the child needs the emulator's library prefix, which
/// the runner's `-L` does not hand down; the standard cross sysroot is the
/// default there, and a set `QEMU_LD_PREFIX` wins. Native runs ignore it.
fn bench() -> Command {
    let mut command = Command::new(BENCH);
    if cfg!(target_arch = "aarch64")
        && std::env::var_os("QEMU_LD_PREFIX").is_none()
        && std::path::Path::new("/usr/aarch64-linux-gnu").is_dir()
    {
        command.env("QEMU_LD_PREFIX", "/usr/aarch64-linux-gnu");
    }
    command
}

/// K2: `mana_bench sum models/mana-v2.bmn` is the sidecar's text.
#[test]
fn the_sum_of_the_built_in_model_is_its_sidecar() {
    let out = bench()
        .args(["sum", &at("models/mana-v2.bmn")])
        .output()
        .expect("the bench runs");
    assert!(out.status.success(), "{out:?}");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "e533e3c377728309\n");
    let sidecar = include_str!("../models/mana-v2.bmn.sum");
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), sidecar.trim());
}

/// K3: a kernel of another architecture ends the run with code 2. The model is
/// given, so this holds in a build without the built-in model too.
#[cfg(target_arch = "x86_64")]
#[test]
fn a_kernel_that_does_not_run_here_is_refused() {
    let out = bench()
        .args([
            "net",
            &at("tests/data/v2/rows.bin"),
            "--model",
            &at("models/mana-v2.bmn"),
            "--kernel",
            "neon",
            "--passes",
            "1",
        ])
        .output()
        .expect("the bench runs");
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("does not run here"),
        "{out:?}"
    );
}
