//! `baylee-deploy stage <rev> --from <dir>`: the signed server package lies
//! in a folder on this machine instead of on a GitHub release
//! (`docs/staging.md`; Central's deployer has the same).
//!
//! It is the release's package in every respect (`release.rs`) and is held to
//! the same: the keys pinned in `/etc/baylee/server-release-keys`, the
//! commit git resolves `<rev>` to here, this machine's glibc and the archive
//! against the signed manifest. What differs:
//!
//! - It works for a commit without a tag. The package's tag is then worked
//!   out from the commit, the version in its `Cargo.toml`, and never from
//!   what the folder says: the version's own, or its quick build's
//!   ([`package::quick_version`]).
//! - A quick build may pass, which a release's package never may. A machine
//!   that pins the release key alone refuses one all the same: no pinned key
//!   signed it.
//! - The folder is read once. Its three files are copied into
//!   `$state/package/kept/` and checked there, and the transaction holds
//!   the manifest's SHA-256: a run that goes on later (a hook that was not
//!   ready, a crash) checks that copy again, and takes no other files.
//! - There is nothing to wait for: what is missing or does not verify is
//!   refused. A refused folder leaves another deploy that is under way, and
//!   the copy it goes on with, as they are.
use super::{Deploy, Origin, Target, release::this_glibc, say, short};
use crate::package::{self, Expect, Names, Package, Refused};
use crate::sh::out_quiet;
use std::{
    fs,
    io::Read as _,
    path::{Path, PathBuf},
};

/// A package taken from a folder and verified.
pub(super) struct Taken {
    /// Where its programs are.
    pub programs: PathBuf,
    /// The SHA-256 of its manifest, which the transaction remembers it by.
    pub manifest: String,
}

impl Deploy {
    /// Copies the package in `dir` into the state directory and verifies the
    /// copy, for the full `commit` git resolves `target` to.
    pub(super) fn take_folder(
        &self,
        dir: &Path,
        target: &Target,
        commit: &str,
    ) -> Result<Taken, Refused> {
        let incoming = self.p.package.join("incoming");
        let _ = fs::remove_dir_all(&incoming);
        let taken = self.copy_and_verify(dir, &incoming, target, commit);
        if taken.is_err() {
            let _ = fs::remove_dir_all(&incoming);
        }
        taken
    }

    fn copy_and_verify(
        &self,
        dir: &Path,
        incoming: &Path,
        target: &Target,
        commit: &str,
    ) -> Result<Taken, Refused> {
        let tag = self.package_tag(dir, target, commit)?;
        let names = Names::of(version_of(&tag));
        if !self.p.package.is_dir() {
            package::create_private_dir(&self.p.package).map_err(io(&self.p.package))?;
        }
        package::create_private_dir(incoming).map_err(io(incoming))?;
        for (name, most) in [
            (&names.manifest, package::MOST_MANIFEST_BYTES),
            (&names.signature, package::MOST_SIGNATURE_BYTES),
            (&names.archive, package::MOST_ARCHIVE_BYTES),
        ] {
            take(&dir.join(name), &incoming.join(name), most)?;
        }
        let taken = self.verify_folder(incoming, &tag, commit)?;
        // Only now does it take the place of what was kept before.
        let kept = self.kept();
        let _ = fs::remove_dir_all(&kept);
        fs::rename(incoming, &kept).map_err(io(&kept))?;
        Ok(taken)
    }

    /// The package a deploy began with, from the copy made then: the same
    /// whole check, and the manifest the transaction remembers.
    pub(super) fn kept_package(
        &self,
        manifest: &str,
        target: &Target,
        commit: &str,
    ) -> Result<Taken, Refused> {
        let kept = self.kept();
        let tag = self.package_tag(&kept, target, commit)?;
        let taken = self.verify_folder(&kept, &tag, commit)?;
        if taken.manifest != manifest {
            let _ = fs::remove_dir_all(&taken.programs);
            return Err(Refused::Io(format!(
                "the package in {} is not the one this deploy began with",
                kept.display()
            )));
        }
        Ok(taken)
    }

    fn kept(&self) -> PathBuf {
        self.p.package.join("kept")
    }

    /// The whole check of the package in `dir`, a directory of ours.
    fn verify_folder(&self, dir: &Path, tag: &str, commit: &str) -> Result<Taken, Refused> {
        let keys = self.pinned_keys()?;
        let glibc = this_glibc()?;
        let names = Names::of(version_of(tag));
        let bytes = |name: &str| fs::read(dir.join(name));
        let manifest = bytes(&names.manifest).map_err(io(Path::new(&names.manifest)))?;
        let signature = bytes(&names.signature).ok();
        let archive = dir.join(&names.archive);
        let programs = self.p.package.join("programs");
        let _ = fs::remove_dir_all(&programs);
        let read = package::verify(
            &Package {
                manifest: &manifest,
                signature: signature.as_deref(),
                archive: Some(archive.as_path()).filter(|path| path.is_file()),
            },
            &keys,
            &Expect {
                tag,
                commit,
                glibc: Some(&glibc),
                quick: true,
            },
            &programs,
        )?;
        say(&format!(
            "server package {tag} verified: {} programs of {}{}",
            read.programs.len(),
            short(commit),
            if package::is_quick(&read.version) {
                ", a quick build (no link-time optimisation, no profiles)"
            } else {
                ""
            }
        ));
        Ok(Taken {
            programs,
            manifest: package::digest(&manifest),
        })
    }

    /// The tag the package in `dir` has to carry. For a tag, that one. For a
    /// commit, its version's quick build or its version, whichever `dir`
    /// holds; the version is the commit's own, as git has it here.
    fn package_tag(&self, dir: &Path, target: &Target, commit: &str) -> Result<String, Refused> {
        let tags = if let Some(tag) = &target.tag {
            vec![tag.clone()]
        } else {
            let manifest =
                out_quiet(&mut self.in_src(&["git", "show", &format!("{commit}:Cargo.toml")]))
                    .unwrap_or_default();
            let version = workspace_version(&manifest).ok_or_else(|| {
                Refused::Io(format!("{}'s Cargo.toml names no version", short(commit)))
            })?;
            vec![
                format!("v{}", package::quick_version(version, commit)),
                format!("v{version}"),
            ]
        };
        let manifest = |tag: &String| Names::of(version_of(tag)).manifest;
        tags.iter()
            .find(|tag| package::valid_version(version_of(tag)) && dir.join(manifest(tag)).exists())
            .cloned()
            .ok_or_else(|| {
                Refused::Io(format!(
                    "{} holds no {}",
                    dir.display(),
                    tags.iter()
                        .map(manifest)
                        .collect::<Vec<_>>()
                        .join(" and no ")
                ))
            })
    }

    /// Says why a folder's package was refused and keeps it for `status`.
    /// Under deploy hooks a transaction that was going on with its kept copy
    /// stops here, so the timer says so once and does not try every minute.
    pub(super) fn refuse_folder(&self, target: &Target, commit: &str, why: &Refused) {
        let what = match &target.origin {
            Origin::Folder(dir) => format!("the server package in {}", dir.display()),
            _ => "the server package kept for this deploy".to_owned(),
        };
        say(&format!(
            "refusing {what} for {}: {why}. Nothing was staged or built",
            short(commit)
        ));
        let _ = fs::write(
            self.p.state.join("refused"),
            format!("{}: {why}\n", short(commit)),
        );
        if matches!(target.origin, Origin::Kept(_))
            && let Some(mut txn) = self.txn_load().filter(|txn| txn.target == commit)
        {
            let _ = self.txn_fail(
                &mut txn,
                "package",
                "the deploy stopped before it changed anything",
            );
        }
    }
}

fn version_of(tag: &str) -> &str {
    tag.strip_prefix('v').unwrap_or_default()
}

fn io(path: &Path) -> impl Fn(std::io::Error) -> Refused + '_ {
    move |error| Refused::Io(format!("{}: {error}", path.display()))
}

/// Copies one plain file of at most `most` bytes. A file that is not there is
/// not copied: what a package lacks is for the check to say.
fn take(from: &Path, to: &Path, most: u64) -> Result<(), Refused> {
    let Ok(meta) = fs::symlink_metadata(from) else {
        return Ok(());
    };
    if !meta.is_file() {
        return Err(Refused::Io(format!("{} is no plain file", from.display())));
    }
    let too_large = || Refused::Io(format!("{} is larger than {most} bytes", from.display()));
    if meta.len() > most {
        return Err(too_large());
    }
    let source = fs::File::open(from).map_err(io(from))?;
    let mut copy = fs::File::create_new(to).map_err(io(to))?;
    let copied = std::io::copy(&mut source.take(most + 1), &mut copy).map_err(io(to))?;
    if copied > most {
        return Err(too_large());
    }
    // A machine that loses power goes on with what the transaction names.
    copy.sync_all().map_err(io(to))
}

/// `[workspace.package]`'s `version` in a `Cargo.toml`.
pub(crate) fn workspace_version(manifest: &str) -> Option<&str> {
    let mut within = false;
    manifest.lines().find_map(|line| {
        if line.starts_with('[') {
            within = line.trim() == "[workspace.package]";
        }
        let value = line.strip_prefix("version = \"").filter(|_| within)?;
        value.split_once('"').map(|(version, _)| version)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_version_is_the_workspace_s_and_no_dependency_s() {
        let manifest = "[workspace]\nversion = \"9.9.9\"\n\n[workspace.package]\nedition = \"2024\"\nversion = \"0.6.0-beta.o1\" # here\n\n[workspace.dependencies.x]\nversion = \"2\"\n";
        assert_eq!(workspace_version(manifest), Some("0.6.0-beta.o1"));
        assert_eq!(workspace_version("[package]\nversion = \"1.0.0\"\n"), None);
        assert_eq!(workspace_version(""), None);
    }

    #[test]
    fn only_a_plain_file_within_its_limit_is_taken() {
        let dir = tempfile::tempdir().unwrap();
        let at = |name: &str| dir.path().join(name);
        fs::write(at("file"), b"12345").unwrap();
        assert_eq!(take(&at("file"), &at("copy"), 5), Ok(()));
        assert_eq!(fs::read(at("copy")).unwrap(), b"12345");
        assert!(take(&at("file"), &at("small"), 4).is_err());
        assert!(!at("small").exists());
        assert_eq!(take(&at("absent"), &at("nothing"), 5), Ok(()));
        assert!(!at("nothing").exists());
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(at("file"), at("link")).unwrap();
            assert!(take(&at("link"), &at("linked"), 5).is_err());
        }
    }
}
