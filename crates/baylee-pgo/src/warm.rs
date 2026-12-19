//! A target directory the client's training keeps from one release to the next.
//!
//! The instrumented build compiles every crate built for the target with
//! `-Cprofile-generate`, and the flag reaches rustc through the wrapper
//! ([`crate::wrap_rustc`]), past cargo, which cannot see it. Cargo still sees the
//! toolchain, the target, the profile, the features, `Cargo.lock` and every
//! source file, so a kept directory is safe for a crate exactly when what cargo
//! cannot see is the same as when that crate was compiled. That is the
//! directory's name: a hash of the toolchain (`rustc -vV`), the target, the cargo
//! profile, the flags as the wrapper hands them on, the pinned crates and the
//! wrapper's own source ([`Identity`]). A crate kept there was compiled with what
//! a cold build would compile it with now, and its instrumentation, the
//! functions and hashes the counts are recorded under, is the same.
//!
//! The workspace's own crates are built fresh every time all the same
//! (`cargo clean --workspace`): the pins, the harness's feature and the build's
//! stamp act on them, and a version commit changes every one of them anyway. So
//! the link is fresh as well, and what is kept is the third-party crates.
//!
//! Only the training uses it. What ships is built from the profile in a directory
//! emptied first ([`crate::ClientPlan::ship_renderer`]): a profile's content
//! reaches every crate, and a kept crate would keep another profile's code and
//! replay its report.
//!
//! One directory a target is kept: a new toolchain's removes the old one's, and
//! the workspace's crates are removed before each build, so what grows between
//! toolchains is only the third-party crates a release changed.

use std::{
    fs::{self, File},
    path::{Path, PathBuf},
    process::Command,
};

use super::{Failure, PINNED_CRATES, run};

/// The file in a kept directory that says what it was kept for.
const IDENTITY: &str = "identity";

/// The lock a training holds on the whole root while it builds and plays: two
/// trainings on one machine would share a screen, and the second's eviction
/// could remove the first's directory.
const LOCK: &str = "lock";

/// Everything that reaches rustc past cargo in the instrumented build, and the
/// toolchain, target and profile that cargo would see anyway, which keep one
/// directory per toolchain and target.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Identity {
    /// What `rustc -vV` says in the checkout.
    pub toolchain: String,
    /// The target triple.
    pub triple: String,
    /// The cargo profile.
    pub profile: String,
    /// The wrapper's flags, with `<raw>` where the counts' directory goes:
    /// that directory is inside the kept one, so it follows from the name.
    pub flags: Vec<String>,
}

impl Identity {
    /// The text written beside the build and hashed into its directory's name.
    fn text(&self) -> String {
        format!(
            "triple: {}\nprofile: {}\nflags: {}\npin: {}\nwrapper: {:016x}\n{}",
            self.triple,
            self.profile,
            self.flags.join(" "),
            PINNED_CRATES.join(","),
            fnv1a(WRAPPER_SOURCE.as_bytes()),
            self.toolchain.trim_end(),
        )
    }

    /// The directory's name.
    fn key(&self) -> String {
        format!("{:016x}", fnv1a(self.text().as_bytes()))
    }
}

/// The wrapper's code, which decides which crate gets which flag and which
/// hash: a change to it is a change no crate's fingerprint shows.
const WRAPPER_SOURCE: &str = include_str!("lib.rs");

/// FNV-1a, 64 bits: a directory name, not a digest anyone relies on for
/// security. Its output is fixed by its definition, so a name survives a new
/// compiler.
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// What `rustc -vV` says, asked in the checkout so its `rust-toolchain.toml`
/// picks the toolchain cargo will build with.
pub(crate) fn toolchain(root: &Path) -> Result<String, Failure> {
    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let output = Command::new(rustc)
        .arg("-vV")
        .current_dir(root)
        .output()
        .map_err(|e| Failure(format!("asking rustc: {e}")))?;
    if !output.status.success() {
        return Err(Failure(format!("asking rustc: {}", output.status)));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// The kept directory for `identity` under `root`, without touching it.
pub(crate) fn directory(root: &Path, identity: &Identity) -> PathBuf {
    root.join(identity.key())
}

/// A kept directory, locked for one training.
#[derive(Debug)]
pub(crate) struct Kept {
    /// `<root>/<key>`.
    pub dir: PathBuf,
    /// The directories of the same target an older identity left, removed.
    pub evicted: Vec<PathBuf>,
    /// Held until the training's counts are merged.
    _lock: File,
}

impl Kept {
    /// Locks `root`, removes this target's other directories, and readies this
    /// one: the workspace's own crates cleaned out of both builds, and the
    /// counts' directory emptied.
    ///
    /// `cargo` runs `cargo clean` in the checkout `checkout`.
    ///
    /// # Errors
    /// [`Failure`] when the root cannot be made or locked, a directory cannot be
    /// removed, or `cargo clean` fails.
    pub(crate) fn open(
        root: &Path,
        identity: &Identity,
        cargo: &Path,
        checkout: &Path,
    ) -> Result<Self, Failure> {
        let io = |what: &Path, e: std::io::Error| Failure(format!("{}: {e}", what.display()));
        fs::create_dir_all(root).map_err(|e| io(root, e))?;
        let lock_path = root.join(LOCK);
        let lock = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&lock_path)
            .map_err(|e| io(&lock_path, e))?;
        // Locked once: a handle that locks again what it holds deadlocks on
        // Windows (it did, on bigace, 19.12.2026), where flock would not.
        match lock.try_lock() {
            Ok(()) => {}
            Err(fs::TryLockError::WouldBlock) => {
                eprintln!(
                    "waiting for {}: another training on this machine holds it",
                    lock_path.display()
                );
                lock.lock().map_err(|e| io(&lock_path, e))?;
            }
            Err(fs::TryLockError::Error(e)) => return Err(io(&lock_path, e)),
        }

        let key = identity.key();
        let dir = root.join(&key);
        let evicted = evict(root, &key, &identity.triple)?;
        fs::create_dir_all(&dir).map_err(|e| io(&dir, e))?;
        let named = dir.join(IDENTITY);
        fs::write(&named, identity.text()).map_err(|e| io(&named, e))?;
        for build in [dir.join("generate"), dir.join("engine")] {
            if build.is_dir() {
                clean_workspace(cargo, checkout, &build, identity)?;
            }
        }
        super::clear_directory(&dir.join("raw"))?;
        Ok(Self {
            dir,
            evicted,
            _lock: lock,
        })
    }
}

/// Removes every directory under `root` whose identity names `triple` and that
/// is not `key`: one toolchain a target. Nothing without an identity is
/// touched, so a root shared with anything else loses nothing of it.
fn evict(root: &Path, key: &str, triple: &str) -> Result<Vec<PathBuf>, Failure> {
    let entries = fs::read_dir(root).map_err(|e| Failure(format!("{}: {e}", root.display())))?;
    let own = format!("triple: {triple}");
    let mut evicted = Vec::new();
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        if entry.file_name() == key || !path.is_dir() {
            continue;
        }
        let Ok(text) = fs::read_to_string(path.join(IDENTITY)) else {
            continue;
        };
        if text.lines().next() == Some(own.as_str()) {
            super::clear_directory(&path)?;
            evicted.push(path);
        }
    }
    evicted.sort();
    Ok(evicted)
}

/// Removes the workspace's own crates from a kept build, every version of
/// them: what the next build compiles fresh, and what would otherwise pile up
/// with each version number.
fn clean_workspace(
    cargo: &Path,
    checkout: &Path,
    build: &Path,
    identity: &Identity,
) -> Result<(), Failure> {
    run(
        Command::new(cargo)
            .args(["clean", "--locked", "--quiet", "--workspace"])
            .args(["--profile", &identity.profile])
            .args(["--target", &identity.triple])
            .arg("--target-dir")
            .arg(build)
            .current_dir(checkout)
            .env_remove("CARGO_TARGET_DIR"),
        &format!("cleaning the workspace out of {}", build.display()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity(toolchain: &str, triple: &str) -> Identity {
        Identity {
            toolchain: toolchain.to_owned(),
            triple: triple.to_owned(),
            profile: "dist".to_owned(),
            flags: vec!["-Cprofile-generate=<raw>".to_owned()],
        }
    }

    /// The name is a function of what it is kept for, and every part of that
    /// changes it: a crate built with other flags, pins or another compiler
    /// never lands where this build would take it as fresh.
    #[test]
    fn every_part_of_the_identity_names_another_directory() {
        let base = identity("rustc 1.100.1", "x86_64-pc-windows-msvc");
        assert_eq!(base.key(), base.clone().key());
        assert_eq!(base.key().len(), 16);
        let mut others = vec![
            identity("rustc 1.101.0", "x86_64-pc-windows-msvc"),
            identity("rustc 1.100.1", "aarch64-apple-darwin"),
        ];
        let mut profile = base.clone();
        profile.profile = "release".to_owned();
        others.push(profile);
        let mut flags = base.clone();
        flags.flags.push("-Cllvm-args=-x".to_owned());
        others.push(flags);
        for other in others {
            assert_ne!(base.key(), other.key(), "{other:?}");
        }
        let text = base.text();
        assert!(
            text.starts_with("triple: x86_64-pc-windows-msvc\n"),
            "{text}"
        );
        assert!(text.contains(&PINNED_CRATES.join(",")), "{text}");
        assert!(text.contains("\nwrapper: "), "{text}");
    }

    /// FNV-1a's published values: the name may not move with the compiler.
    #[test]
    fn the_hash_is_fnv_1a() {
        assert_eq!(fnv1a(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a(b"a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(fnv1a(b"foobar"), 0x8594_4171_f739_67e8);
    }

    /// A stand-in for cargo that logs what it is asked.
    #[cfg(unix)]
    fn cargo(dir: &Path) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let cargo = dir.join("bin/cargo");
        fs::create_dir_all(cargo.parent().unwrap()).unwrap();
        let log = dir.join("cargo.log");
        fs::write(
            &cargo,
            format!("#!/bin/sh\necho \"$*\" >> {}\n", log.display()),
        )
        .unwrap();
        fs::set_permissions(&cargo, fs::Permissions::from_mode(0o755)).unwrap();
        cargo
    }

    /// One toolchain a target: the old toolchain's directory goes, another
    /// target's and anything without an identity stay.
    #[cfg(unix)]
    #[test]
    fn a_new_toolchain_evicts_the_old_one_of_its_target_only() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("warm");
        let cargo = cargo(dir.path());
        let old = identity("rustc 1.100.1", "aarch64-apple-darwin");
        let intel = identity("rustc 1.100.1", "x86_64-apple-darwin");
        for kept in [&old, &intel] {
            let opened = Kept::open(&root, kept, &cargo, dir.path()).unwrap();
            fs::create_dir_all(opened.dir.join("generate/deps")).unwrap();
        }
        let foreign = root.join("someone-elses");
        fs::create_dir_all(&foreign).unwrap();

        let new = identity("rustc 1.101.0", "aarch64-apple-darwin");
        let opened = Kept::open(&root, &new, &cargo, dir.path()).unwrap();
        assert_eq!(opened.evicted, [directory(&root, &old)]);
        assert!(!directory(&root, &old).exists());
        assert!(directory(&root, &intel).join("generate/deps").is_dir());
        assert!(foreign.is_dir());
        assert_eq!(opened.dir, directory(&root, &new));
        let written = fs::read_to_string(opened.dir.join(IDENTITY)).unwrap();
        assert_eq!(written, new.text());
    }

    /// A kept build loses the workspace's crates before every build, in both
    /// of its directories, and the counts of the last training.
    #[cfg(unix)]
    #[test]
    fn the_workspace_is_cleaned_out_and_the_counts_emptied() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("warm");
        let cargo = cargo(dir.path());
        let kept = identity("rustc 1.100.1", "x86_64-unknown-linux-gnu");
        let first = Kept::open(&root, &kept, &cargo, dir.path()).unwrap();
        assert!(
            !dir.path().join("cargo.log").exists(),
            "nothing to clean in a new directory"
        );
        for build in ["generate", "engine"] {
            fs::create_dir_all(first.dir.join(build)).unwrap();
        }
        fs::create_dir_all(first.dir.join("raw")).unwrap();
        fs::write(first.dir.join("raw/old.profraw"), b"counts").unwrap();
        drop(first);

        let second = Kept::open(&root, &kept, &cargo, dir.path()).unwrap();
        assert!(second.evicted.is_empty());
        assert!(!second.dir.join("raw").exists());
        let log = fs::read_to_string(dir.path().join("cargo.log")).unwrap();
        let cleans: Vec<&str> = log.lines().collect();
        assert_eq!(cleans.len(), 2, "{log}");
        for (clean, build) in cleans.iter().zip(["generate", "engine"]) {
            assert!(
                clean.starts_with(
                    "clean --locked --quiet --workspace --profile dist \
                     --target x86_64-unknown-linux-gnu --target-dir "
                ) && clean.ends_with(&format!("/{build}")),
                "{clean}"
            );
        }
    }

    /// A second training on the machine waits for the first, and a training
    /// takes the lock once: a handle that locked twice hung on Windows. A new
    /// root has nothing to clean, so no cargo runs, on every platform.
    #[test]
    fn the_root_is_held_while_a_training_runs() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("warm");
        let open = || {
            Kept::open(
                &root,
                &identity("rustc 1.100.1", "aarch64-apple-darwin"),
                Path::new("no-cargo-runs-here"),
                dir.path(),
            )
            .unwrap()
        };
        let kept = open();
        let other = File::options().write(true).open(root.join(LOCK)).unwrap();
        assert!(other.try_lock().is_err());
        drop(kept);
        assert!(other.try_lock().is_ok());
        other.unlock().unwrap();
        drop(open());
    }
}
