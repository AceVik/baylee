//! What `vendor/` promises (`vendor/README.md`): a patched copy of somebody
//! else's crate is the one the clients are built from, and it is the published
//! crate with the named change and nothing else.
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// [`digest`] of `wgpu-hal` 30.0.2 as crates.io publishes it, without its
/// `Cargo.lock` and Cargo's own `.cargo-ok`.
const PUBLISHED: &str = "07ada4d1a4d366357adebc993485195f0221240d73a4517f1fbda0a147ac4473";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Every file below `dir` by its path from there, with the line ends of the
/// repository: the published crate has a file with Windows' own.
fn files(dir: &Path, below: &str, into: &mut BTreeMap<String, Vec<u8>>) {
    for entry in fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        let name = format!("{below}{}", entry.file_name().to_str().unwrap());
        if entry.file_type().unwrap().is_dir() {
            files(&entry.path(), &format!("{name}/"), into);
        } else {
            let mut text = fs::read(entry.path()).unwrap();
            text.retain(|byte| *byte != b'\r');
            into.insert(name, text);
        }
    }
}

/// One digest of a whole folder: names and contents.
fn digest(dir: &Path) -> String {
    let mut all = BTreeMap::new();
    files(dir, "", &mut all);
    let mut hash = Sha256::new();
    for (name, text) in all {
        for part in [name.as_bytes(), &text] {
            hash.update((part.len() as u64).to_le_bytes());
            hash.update(part);
        }
    }
    hash.finalize()
        .iter()
        .fold(String::new(), |hex, byte| hex + &format!("{byte:02x}"))
}

/// Cargo only warns when a patch no longer fits what the lock file asks for,
/// and then takes the published crate: the client would die on Mali phones
/// again and no test would say so.
#[test]
fn the_lock_file_takes_the_patched_wgpu_hal_and_no_other() {
    let lock = fs::read_to_string(root().join("Cargo.lock")).unwrap();
    let copies: Vec<&str> = lock
        .split("[[package]]")
        .filter(|package| package.contains("\nname = \"wgpu-hal\"\n"))
        .collect();
    assert_eq!(copies.len(), 1, "one wgpu-hal: {copies:?}");
    assert!(copies[0].contains("\nversion = \"30.0.2\"\n"));
    assert!(
        !copies[0].contains("\nsource = "),
        "the published crate is locked, not `vendor/wgpu-hal`"
    );
}

#[test]
fn the_patched_wgpu_hal_is_the_published_one_with_the_named_change_alone() {
    let vendor = root().join("vendor");
    let temp = tempfile::tempdir().unwrap();
    let mut all = BTreeMap::new();
    files(&vendor.join("wgpu-hal"), "", &mut all);
    for (name, text) in all {
        let path = temp.path().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    assert_ne!(digest(temp.path()), PUBLISHED, "the change is missing");
    let undone = Command::new("git")
        .current_dir(temp.path())
        .args(["apply", "--reverse", "-p2"])
        .arg(vendor.join("wgpu-hal-10264.patch").canonicalize().unwrap())
        .status()
        .unwrap();
    assert!(
        undone.success(),
        "the change is not in the copy as it is upstream"
    );
    assert_eq!(digest(temp.path()), PUBLISHED);
}

/// CI's test jobs keep the crates of this repository in a cache of their own,
/// and a copy left out of it would be compiled by every run, with everything
/// that depends on it.
#[test]
fn ci_keeps_the_build_of_every_copy() {
    let ci = fs::read_to_string(root().join(".github/workflows/ci.yml")).unwrap();
    for entry in fs::read_dir(root().join("vendor")).unwrap() {
        let entry = entry.unwrap();
        if !entry.file_type().unwrap().is_dir() {
            continue;
        }
        let name = entry.file_name().into_string().unwrap();
        assert!(
            crate::ci_cache::is_ours(&name),
            "{name} is not ours to `ci_cache`"
        );
        for profile in ["gate", "ci-release"] {
            let kept = |package: &str| {
                let line = format!("            target/{profile}/build/{package}\n");
                ci.matches(&line).count()
            };
            assert!(kept("xtask") > 0);
            assert_eq!(kept(&name), kept("xtask"), "{name} in {profile}");
        }
    }
}
