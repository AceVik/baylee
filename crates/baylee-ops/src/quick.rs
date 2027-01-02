//! `baylee-server-package quick` and `staging-key`: the builder's half of
//! `cargo dev staging` (`docs/staging.md`).
//!
//! ```text
//! baylee-server-package quick <out> --commit <c> --key <file>
//! baylee-server-package staging-key <file>
//! ```
//!
//! - `quick`, in a checkout of `<c>`, clean: the programs a server package
//!   has, built as the release builds them (the same packages, the same
//!   features, the engines one by one) but in the cargo profile `quick`: no
//!   link-time optimisation and no profiles, in one warm target directory.
//!   Then the ordinary package out of them, signed with the staging key. Its
//!   version says what it is ([`package::quick_version`]), so no server takes
//!   it for a release. Each step's seconds go on a `STEP` line.
//! - `staging-key`: makes that key at `<file>` where there is none (0600,
//!   never printed, never overwritten), and prints its public half the way
//!   `/etc/baylee/server-release-keys` lists one.
//!
//! The release key never signs here: a key the repository lists
//! (`scripts/server/server-release-keys`) is refused, so nothing this makes
//! is good on a server that pins the release key alone.
use crate::deploy::build::Build;
use crate::deploy::workspace_version;
use crate::package::{self, Built, Names};
use crate::pipeline::{checkout_is, copy_into, fail, tool, write_private};
use crate::sh::{self, Run};
use ed25519_dalek::SigningKey;
use std::{fs, path::Path, process::Command, time::Instant};

/// The cargo profile (`Cargo.toml`) and its directory under `target`.
const PROFILE: &str = "quick";

/// Runs `step` and says how long it took, for the sender's table.
fn timed<T>(name: &str, step: impl FnOnce() -> Run<T>) -> Run<T> {
    let started = Instant::now();
    let done = step()?;
    println!("STEP {name} {:.1}", started.elapsed().as_secs_f64());
    Ok(done)
}

/// Builds, packs and signs `commit` into `out`, a directory that must not
/// exist yet.
pub(crate) fn quick(out: &Path, commit: &str, key: &Path) -> Run {
    // Before anything is built: a key that does not do is said at once.
    let key = read_key(key)?;
    let root = std::env::current_dir().map_err(|_| fail("no working directory"))?;
    checkout_is(&root, commit)?;
    let manifest = fs::read_to_string(root.join("Cargo.toml"))
        .map_err(|e| fail(&format!("Cargo.toml: {e}")))?;
    let version = workspace_version(&manifest)
        .map(|version| package::quick_version(version, commit))
        .ok_or_else(|| fail("Cargo.toml names no version"))?;
    let glibc = sh::glibc()
        .and_then(|said| said.strip_prefix("glibc ").map(str::to_owned))
        .ok_or_else(|| fail("this machine's glibc cannot be told (getconf GNU_LIBC_VERSION)"))?;
    let (cargo, rustc) = (tool("CARGO", "cargo"), tool("RUSTC", "rustc"));
    let build = Build {
        who: "baylee-server-package",
        root: &root,
        cargo: &cargo,
        rustc: &rustc,
        rustup: "rustup",
        profile: PROFILE,
        env: &[],
        tower: true,
    };
    timed("server programs", || build.servers())?;
    timed("adventure programs", || build.world())?;
    // Each variant is the same file in the target directory, so it is
    // copied out before the next one is built.
    let programs = out.with_extension("programs");
    let _ = fs::remove_dir_all(&programs);
    for artifact in baylee_pgo::EngineArtifact::ALL {
        timed(&format!("engine {}", artifact.name()), || {
            let built = build.plain_engine(artifact)?;
            copy_into(&built, &programs, artifact.binary())
        })?;
    }
    for program in package::PROGRAMS {
        if !programs.join(program).exists() {
            copy_into(&build.release().join(program), &programs, program)?;
        }
    }
    // What `/info` will say is the commit, clean: it was so all along.
    checkout_is(&root, commit)?;
    let compiler = sh::out_quiet(Command::new(&rustc).arg("-vV"))
        .ok_or_else(|| fail("rustc -vV did not answer"))?;
    timed("pack and sign", || {
        let manifest = package::pack(
            &Built {
                programs: &programs,
                version: &version,
                commit,
                glibc: &glibc,
                run: "",
                rustc: &compiler,
                profiles: &[],
                trees: &[],
            },
            out,
        )
        .map_err(|e| fail(&format!("packing: {e}")))?;
        let signature = out.join(Names::of(&version).signature);
        fs::write(&signature, package::sign(&key, &manifest))
            .map_err(|e| fail(&format!("{}: {e}", signature.display())))
    })?;
    let _ = fs::remove_dir_all(&programs);
    Ok(())
}

/// The staging key in `path`: this user's alone, and not one of the
/// repository's release keys.
///
/// # Errors
/// Refuses a missing, shared or malformed key and any server release key.
pub fn read_key(path: &Path) -> Run<SigningKey> {
    let of = |what: &str| fail(&format!("{} {what}", path.display()));
    let meta = fs::symlink_metadata(path)
        .map_err(|_| of("is not there: `cargo dev staging key` makes the staging key"))?;
    #[cfg(unix)]
    let private = std::os::unix::fs::MetadataExt::mode(&meta) & 0o777 == 0o600;
    #[cfg(not(unix))]
    let private = true;
    if !meta.is_file() || !private {
        return Err(of("is not a plain file of this user's alone (0600)"));
    }
    let mut seed = fs::read_to_string(path).map_err(|e| of(&format!("cannot be read: {e}")))?;
    let key = package::signing_key(&seed);
    seed.clear();
    let key = key.ok_or_else(|| of("holds no key"))?;
    if package::parse_keys(package::REPOSITORY_KEYS)
        .is_ok_and(|release| release.contains(&key.verifying_key()))
    {
        return Err(of("holds a release key, which signs no quick build"));
    }
    Ok(key)
}

/// `staging-key <file>`: the key, made where there is none, as a line of
/// `server-release-keys`. Nothing else goes to stdout.
pub(crate) fn staging_key(path: &Path) -> Run {
    if fs::symlink_metadata(path).is_err() {
        let dir = path
            .parent()
            .ok_or_else(|| fail(&format!("{} has no directory", path.display())))?;
        if !dir.is_dir() {
            package::create_private_dir(dir)
                .map_err(|e| fail(&format!("{}: {e}", dir.display())))?;
        }
        let mut seed = package::new_seed_text().map_err(|_| fail("no entropy"))?;
        let written = write_private(path, &format!("{seed}\n"));
        seed.clear();
        written.map_err(|e| fail(&format!("{}: {e}", path.display())))?;
    }
    let key = read_key(path)?;
    println!("# the staging key: for staging machines only, never on a live server");
    println!("{}", package::public_text(&key.verifying_key()));
    Ok(())
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt as _;

    /// Made once, this user's alone, and the same on every later run.
    #[test]
    fn the_staging_key_is_made_once_and_kept() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("keys/staging.key");
        assert_eq!(staging_key(&path), Ok(()));
        let mode = |path: &Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&path), 0o600);
        assert_eq!(mode(path.parent().unwrap()), 0o700);
        let seed = fs::read(&path).unwrap();
        assert_eq!(staging_key(&path), Ok(()));
        assert_eq!(fs::read(&path).unwrap(), seed);

        fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
        assert!(read_key(&path).is_err(), "others could have read it");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        fs::write(&path, "no key\n").unwrap();
        assert!(staging_key(&path).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"no key\n", "never overwritten");
    }

    #[test]
    fn a_missing_key_is_said_before_anything_is_built() {
        let dir = tempfile::tempdir().unwrap();
        let out = dir.path().join("out");
        assert!(quick(&out, &"a".repeat(40), &dir.path().join("none")).is_err());
        assert!(!out.exists());
    }
}
