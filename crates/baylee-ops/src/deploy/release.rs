//! Deploying the release's signed server package instead of building the
//! tag here (`BAYLEE_DEPLOY_FROM=release` in `/etc/baylee/deploy.env`; owner,
//! 16.12.2026; `docs/release/deploy-hooks.md` §"Release packages").
//!
//! For a tag, the manifest, its signature and the archive are downloaded
//! over HTTPS from the package's own GitHub release, `server/<tag>`
//! ([`package::release_tag`]), into `$state/package/`, and
//! [`crate::package::verify`] holds them to the keys pinned in
//! `/etc/baylee/server-release-keys` (root's alone, not a link, in a
//! directory that is root's alone, as `release-signers` must be), to the
//! commit git says the tag names, and to this machine's glibc. Only then are
//! the programs the stage's, and `prepare`, the drain and the switch go on as
//! for a build.
//!
//! - No manifest yet (`404`), a manifest without its signature or archive
//!   yet, or a download that failed on the way: not ready, tried again on
//!   the next timer run.
//! - A signature or an archive that does not fit the manifest, while the
//!   manifest asked for again is gone or another: a release republished
//!   while it was fetched, so not ready either.
//! - Anything else that does not verify, and a set that stays as it was:
//!   refused, said once, and not tried again every minute (the newest tag
//!   seen is remembered, never an older one); nothing is built in its
//!   place. `baylee-deploy stage <tag>` tries the
//!   package again once it is put right; `baylee-deploy stage <tag>
//!   --from-source` builds the tag here, as before.
use super::{Deploy, Target, say, short};
use crate::package::{self, Expect, Names, Package, Refused};
use std::{
    fs,
    io::Read as _,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

/// Where release assets are; a tag's server package is under
/// [`package::release_tag`].
const RELEASES: &str = "https://github.com/AceVik/baylee/releases/download";
/// The most a pinned key file may weigh.
const MOST_KEY_FILE_BYTES: u64 = 64 << 10;

/// What came of asking for a tag's package.
pub(super) enum Fetched {
    /// Not published yet, or the download failed on the way: ask again.
    NotYet,
    /// Verified; the programs are in this directory.
    Ready(PathBuf),
    /// Refused: not to be asked again until an operator says so.
    Refused(Refused),
}

/// What a release offered: the manifest's bytes, and the signature's and the
/// archive where it has them.
struct Downloaded {
    manifest: Vec<u8>,
    signature: Option<Vec<u8>>,
    archive: Option<PathBuf>,
}

/// What came of one download.
enum Download {
    Got,
    Missing,
    TooLarge,
    Failed(String),
}

impl Deploy {
    /// The tag's package, downloaded and verified, for the full `commit` git
    /// says the tag names.
    pub(super) fn fetch_package(&self, tag: &str, commit: &str) -> Fetched {
        let keys = match self.pinned_keys() {
            Ok(keys) => keys,
            Err(refused) => return Fetched::Refused(refused),
        };
        let got = match self.download(tag) {
            Ok(got) => got,
            Err(fetched) => return fetched,
        };
        // The manifest goes up last, but a release republished by hand, or a
        // re-run, may stand without the rest for a moment: wait for it.
        if got.signature.is_none() || got.archive.is_none() {
            say(&format!(
                "{tag}'s server package is not complete yet (no {}); asked again on the next run",
                if got.signature.is_none() {
                    "signature"
                } else {
                    "archive"
                }
            ));
            return Fetched::NotYet;
        }
        let glibc = match this_glibc() {
            Ok(glibc) => glibc,
            Err(refused) => return Fetched::Refused(refused),
        };
        let programs = self.p.package.join("programs");
        match package::verify(
            &Package {
                manifest: &got.manifest,
                signature: got.signature.as_deref(),
                archive: got.archive.as_deref(),
            },
            &keys,
            &Expect {
                tag,
                commit,
                glibc: Some(&glibc),
                // Whatever key signed it: a release is never a quick build.
                quick: false,
            },
            &programs,
        ) {
            Ok(manifest) => {
                say(&format!(
                    "server package of {tag} verified: {} programs of {}, built by run {}",
                    manifest.programs.len(),
                    short(commit),
                    if manifest.run.is_empty() {
                        "-"
                    } else {
                        &manifest.run
                    }
                ));
                if let Some(dir) = got.archive.as_deref().and_then(Path::parent) {
                    let _ = fs::remove_dir_all(dir);
                }
                Fetched::Ready(programs)
            }
            // Files that do not fit together may be one republished while it
            // was fetched: its manifest is then gone or another. Only a set
            // that stays as it was is refused (and remembered).
            Err(refused)
                if matches!(
                    refused,
                    Refused::BadSignature
                        | Refused::UnknownKey
                        | Refused::ArchiveSize { .. }
                        | Refused::ArchiveDigest
                ) && self.manifest_moved(tag, &got.manifest) =>
            {
                say(&format!(
                    "{tag}'s server package changed while it was fetched ({refused}); asked again on the next run"
                ));
                Fetched::NotYet
            }
            Err(refused) => Fetched::Refused(refused),
        }
    }

    /// Whether the release's manifest is no longer `first`: gone, another,
    /// or not to be fetched now (which is no verdict either).
    fn manifest_moved(&self, tag: &str, first: &[u8]) -> bool {
        let Some(version) = tag.strip_prefix('v') else {
            return false;
        };
        let name = Names::of(version).manifest;
        let dir = self.p.package.join("again");
        let _ = fs::remove_dir_all(&dir);
        if package::create_private_dir(&dir).is_err() {
            return true;
        }
        let moved = match fetch(tag, &name, &dir, package::MOST_MANIFEST_BYTES) {
            Download::Got => fs::read(dir.join(&name)).map_or(true, |again| again != first),
            Download::Missing | Download::TooLarge | Download::Failed(_) => true,
        };
        let _ = fs::remove_dir_all(&dir);
        moved
    }

    /// The tag's manifest, and its signature and archive where the release
    /// has them, downloaded into a fresh `$state/package/download/`.
    fn download(&self, tag: &str) -> Result<Downloaded, Fetched> {
        let version = tag
            .strip_prefix('v')
            .filter(|v| package::valid_version(v))
            .ok_or_else(|| {
                Fetched::Refused(Refused::Field {
                    field: "tag",
                    found: tag.to_owned(),
                    expected: "v and a version".into(),
                })
            })?;
        let names = Names::of(version);
        let base = &self.p.package;
        let download = base.join("download");
        let _ = fs::remove_dir_all(base);
        package::create_private_dir(base)
            .and_then(|()| package::create_private_dir(&download))
            .map_err(|error| {
                Fetched::Refused(Refused::Io(format!("{}: {error}", base.display())))
            })?;
        let present = |name: &str, most: u64| -> Result<Option<PathBuf>, Fetched> {
            match fetch(tag, name, &download, most) {
                Download::Got => Ok(Some(download.join(name))),
                Download::Missing => Ok(None),
                Download::TooLarge => Err(Fetched::Refused(Refused::Io(format!(
                    "{name} is larger than {most} bytes"
                )))),
                Download::Failed(why) => {
                    say(&format!(
                        "the server package of {tag} could not be fetched ({name}: {why}); tried again on the next run"
                    ));
                    Err(Fetched::NotYet)
                }
            }
        };
        let Some(manifest) = present(&names.manifest, package::MOST_MANIFEST_BYTES)? else {
            say(&format!(
                "waiting for {tag}'s server package: the release has no {} yet; 'baylee-deploy stage {tag} --from-source' builds it here instead",
                names.manifest
            ));
            return Err(Fetched::NotYet);
        };
        // The release is published whole (`gh release create` uploads to a
        // draft), and the archive and the signature go up before the manifest
        // when they are added to one: a manifest alone is no longer "not yet".
        let signature = present(&names.signature, package::MOST_SIGNATURE_BYTES)?;
        let archive = present(&names.archive, package::MOST_ARCHIVE_BYTES)?;
        let read = |path: &Path, most: u64| -> Result<Vec<u8>, Fetched> {
            let mut bytes = Vec::new();
            fs::File::open(path)
                .and_then(|file| file.take(most).read_to_end(&mut bytes))
                .map_err(|e| Fetched::Refused(Refused::Io(format!("{}: {e}", path.display()))))?;
            Ok(bytes)
        };
        Ok(Downloaded {
            manifest: read(&manifest, package::MOST_MANIFEST_BYTES)?,
            signature: signature
                .map(|path| read(&path, package::MOST_SIGNATURE_BYTES))
                .transpose()?,
            archive,
        })
    }

    /// The public keys a package must be signed by: `server-release-keys`,
    /// root's alone and not a link, in a directory that is root's alone. A
    /// missing file refuses: a server set to take packages takes none
    /// unsigned.
    pub(super) fn pinned_keys(&self) -> Result<Vec<ed25519_dalek::VerifyingKey>, Refused> {
        let file = &self.p.release_keys;
        let Ok(meta) = fs::symlink_metadata(file) else {
            return Err(Refused::KeyFile(format!(
                "{} is missing (docs/deploy-hooks.md §\"Release packages\")",
                file.display()
            )));
        };
        for path in [&self.p.etc, file] {
            if !super::root_alone(path, self.p.trusted_uid) {
                return Err(Refused::KeyFile(format!(
                    "{} is a link, or not root's alone",
                    path.display()
                )));
            }
        }
        if !meta.is_file() || meta.len() > MOST_KEY_FILE_BYTES {
            return Err(Refused::KeyFile(format!(
                "{} is not a small plain file",
                file.display()
            )));
        }
        let text = fs::read_to_string(file)
            .map_err(|e| Refused::KeyFile(format!("{}: {e}", file.display())))?;
        package::parse_keys(&text)
    }

    /// Records a refused package: said once, its tag remembered so `watch`
    /// does not ask again every minute, kept for `status`, and with deploy
    /// hooks the transaction stopped before anything changed.
    pub(super) fn refuse_package(&self, target: &Target, commit: &str, why: &Refused) {
        let tag = target.tag.as_deref().unwrap_or(&target.rev);
        say(&format!(
            "refusing the server package of {tag}: {why}. Nothing was staged or built. 'baylee-deploy stage {tag}' tries the package again once it is put right; 'baylee-deploy stage {tag} --from-source' builds it here"
        ));
        let _ = fs::write(self.p.state.join("refused"), format!("{tag}: {why}\n"));
        let _ = self.seen_release(tag);
        let _ = fs::remove_dir_all(&self.p.package);
        if self.hooks_configured() {
            let mut txn = self
                .txn_load()
                .filter(|t| t.target == commit)
                .unwrap_or_default();
            commit.clone_into(&mut txn.target);
            "prepare".clone_into(&mut txn.phase);
            tag.clone_into(&mut txn.tag);
            "release".clone_into(&mut txn.from);
            let _ = self.txn_fail(
                &mut txn,
                "package",
                "the deploy stopped before it changed anything",
            );
        }
    }
}

/// This machine's glibc (`glibc 2.43`), which a package's programs must not
/// be too new for. One that cannot be told refuses every package.
pub(super) fn this_glibc() -> Result<String, Refused> {
    crate::sh::glibc().ok_or_else(|| {
        Refused::Io("this machine's glibc cannot be told (getconf GNU_LIBC_VERSION)".into())
    })
}

/// Downloads one asset of `tag`'s release into `dir`: written beside as
/// `.part` and renamed once whole, so a cut download is never taken for one.
fn fetch(tag: &str, name: &str, dir: &Path, most: u64) -> Download {
    let part = dir.join(format!("{name}.part"));
    let output = Command::new("curl")
        .args([
            "-sS",
            "-L",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--tlsv1.2",
            "--connect-timeout",
            "30",
            "--max-time",
            "1800",
            "--max-filesize",
            &most.to_string(),
            "-o",
        ])
        .arg(&part)
        .args([
            "-w",
            "%{http_code}",
            &format!("{RELEASES}/{}/{name}", package::release_tag(tag)),
        ])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output();
    let Ok(output) = output else {
        return Download::Failed("curl did not run".into());
    };
    let code = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    match output.status.code() {
        Some(0) if code == "200" => {
            let whole = fs::metadata(&part).is_ok_and(|m| m.is_file() && m.len() <= most);
            if !whole {
                let _ = fs::remove_file(&part);
                return Download::TooLarge;
            }
            match fs::rename(&part, dir.join(name)) {
                Ok(()) => Download::Got,
                Err(error) => Download::Failed(error.to_string()),
            }
        }
        Some(0) if code == "404" => {
            let _ = fs::remove_file(&part);
            Download::Missing
        }
        // `--max-filesize` exceeded.
        Some(63) => {
            let _ = fs::remove_file(&part);
            Download::TooLarge
        }
        status => {
            let _ = fs::remove_file(&part);
            Download::Failed(match status {
                Some(0) => format!("HTTP {code}"),
                Some(status) => format!("curl status {status}"),
                None => "curl was killed".into(),
            })
        }
    }
}
