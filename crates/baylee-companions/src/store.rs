//! The packages this machine holds: `<state>/packages/<version>-<commit>/`,
//! each with its signed manifest, the signature and the programs of it a
//! gateway needs. What a manifest says is checked again each time a package
//! is taken up, not only when it arrived.

use crate::parts::PACKAGE_PROGRAMS;
use baylee_package::{Manifest, Refused, file_id, signed_manifest, unpack_only};
use ed25519_dalek::VerifyingKey;
use semver::Version;
use std::fs::{self, File};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::time::Duration;

const MANIFEST: &str = "manifest.json";
const SIGNATURE: &str = "manifest.json.sig";
/// Held shared by whoever runs a package's programs.
const USERS: &str = ".users";
/// What an unfinished package is called until it is whole.
const UNFINISHED: &str = ".new-";
/// What of an archive has come so far, by the archive's signed digest.
const PART: &str = ".part-";
/// An archive that was not what was signed, the same way.
const REFUSED: &str = ".refused-";
/// One that may not have been, once: the next time it stands as refused.
const DOUBTED: &str = ".doubted-";
/// How long half an archive is worth going on with, and a refusal stands:
/// after that somebody's bad line may have become a good one.
const LASTS: Duration = Duration::from_hours(24);

/// The signed pair a package begins with, checked.
#[derive(Clone, Debug)]
pub struct Signed {
    /// What it says.
    pub manifest: Manifest,
    /// The very bytes that were signed.
    pub bytes: Vec<u8>,
    /// And their signature.
    pub signature: Vec<u8>,
}

impl Signed {
    /// Whether a program that knows `keys` would take it.
    ///
    /// # Errors
    /// What such a program would say.
    pub(crate) fn known_to(&self, keys: &[VerifyingKey]) -> Result<(), Refused> {
        baylee_package::check_signature(&self.bytes, &self.signature, keys).map(drop)
    }
}

/// A checked package. While one is held no other gateway of this user
/// removes it.
#[derive(Debug)]
pub struct Held {
    /// Its version.
    pub version: Version,
    /// What was signed.
    pub manifest: Manifest,
    dir: PathBuf,
    _users: File,
}

impl Held {
    /// Where one of [`PACKAGE_PROGRAMS`] lies.
    #[must_use]
    pub fn program(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }

    /// Whether one of `keys` signed it.
    #[must_use]
    pub(crate) fn signed_by(&self, keys: &[VerifyingKey]) -> bool {
        let read = |name: &str, most| read_file(&self.dir.join(name), most).ok();
        read(MANIFEST, baylee_package::MOST_MANIFEST_BYTES)
            .zip(read(SIGNATURE, baylee_package::MOST_SIGNATURE_BYTES))
            .is_some_and(|(manifest, signature)| {
                baylee_package::check_signature(&manifest, &signature, keys).is_ok()
            })
    }

    /// Whether `signed` is this package's own manifest, byte for byte: a
    /// signature is over the bytes, and two of them may say the same.
    pub(crate) fn is_of(&self, signed: &Signed) -> bool {
        read_file(
            &self.dir.join(MANIFEST),
            baylee_package::MOST_MANIFEST_BYTES,
        )
        .is_ok_and(|had| had == signed.bytes)
    }

    /// Puts the signature of `signed`, which [`Self::is_of`] this package, in the
    /// place of its own. For whoever holds the store for writing.
    ///
    /// # Errors
    /// The file's.
    pub(crate) fn sign_anew(&self, signed: &Signed) -> io::Result<()> {
        let last = self.dir.join(SIGNATURE);
        if fs::read(&last).is_ok_and(|had| had == signed.signature) {
            return Ok(());
        }
        let new = self.dir.join(format!("{UNFINISHED}{SIGNATURE}"));
        let mut file = File::create(&new)?;
        file.write_all(&signed.signature)?;
        file.sync_all()?;
        fs::rename(&new, &last)
    }

    /// The signed digest of one of its programs.
    #[must_use]
    pub fn digest(&self, name: &str) -> Option<&str> {
        self.manifest
            .programs
            .iter()
            .find(|program| program.name == name)
            .map(|program| program.sha256.as_str())
    }
}

/// Where the packages of the state directory `state` lie.
#[must_use]
pub fn packages(state: &Path) -> PathBuf {
    state.join("packages")
}

/// The packages of one state directory.
#[derive(Clone, Debug)]
pub struct Store {
    dir: PathBuf,
    keys: Vec<VerifyingKey>,
}

impl Store {
    /// The store in `state`, a directory [`crate::state::open`] passed.
    ///
    /// # Errors
    /// The directory cannot be made.
    pub fn open(state: &Path, keys: Vec<VerifyingKey>) -> io::Result<Self> {
        let dir = packages(state);
        match baylee_package::create_private_dir(&dir) {
            Err(e) if e.kind() != io::ErrorKind::AlreadyExists => return Err(e),
            _ => {}
        }
        Ok(Self { dir, keys })
    }

    /// Checks a manifest and its signature for `version`.
    ///
    /// # Errors
    /// What the package crate refuses.
    pub fn signed(
        &self,
        version: &str,
        bytes: Vec<u8>,
        signature: Vec<u8>,
        glibc: Option<&str>,
    ) -> Result<Signed, Refused> {
        let manifest = signed_manifest(
            &bytes,
            &signature,
            &self.keys,
            &format!("v{version}"),
            glibc,
            &PACKAGE_PROGRAMS,
        )?;
        Ok(Signed {
            manifest,
            bytes,
            signature,
        })
    }

    /// Takes the store for writing: one gateway at a time fetches, whichever
    /// of this user's it is. Waits for another to be done.
    ///
    /// # Errors
    /// The lock file cannot be opened or locked.
    pub fn writing(&self) -> io::Result<Writing<'_>> {
        let lock = lock_file(&self.dir.join(".writing"))?;
        lock.lock()?;
        // What an earlier fetch left behind; nobody else is at one now.
        for entry in fs::read_dir(&self.dir)?.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            let aged = [PART, REFUSED, DOUBTED]
                .iter()
                .any(|kind| name.starts_with(kind));
            if name.starts_with(UNFINISHED) || (aged && !recent(&entry.path())) {
                let path = entry.path();
                let _ = fs::remove_dir_all(&path).or_else(|_| fs::remove_file(&path));
            }
        }
        Ok(Writing {
            store: self,
            _lock: lock,
        })
    }

    fn about(&self, kind: &str, signed: &Signed) -> PathBuf {
        self.dir
            .join(format!("{kind}{}", signed.manifest.archive.sha256))
    }

    /// Notes that the archive of `signed` is not what was signed, for every
    /// later run too.
    ///
    /// # Errors
    /// The note's.
    pub fn refuse(&self, signed: &Signed) -> io::Result<()> {
        File::create(self.about(REFUSED, signed))?;
        self.trust(signed);
        Ok(())
    }

    /// Notes that what came of the archive of `signed` was wrong in a way that
    /// says nothing yet about what is published. Whether that was so before,
    /// lately: then it is the source's doing.
    ///
    /// # Errors
    /// The note's.
    pub(crate) fn doubt(&self, signed: &Signed) -> io::Result<bool> {
        let note = self.about(DOUBTED, signed);
        let before = recent(&note);
        File::create(note)?;
        Ok(before)
    }

    /// It is whole after all, or refused for good.
    pub(crate) fn trust(&self, signed: &Signed) {
        let _ = fs::remove_file(self.about(DOUBTED, signed));
    }

    /// Whether it was refused lately.
    #[must_use]
    pub fn refused(&self, signed: &Signed) -> bool {
        recent(&self.about(REFUSED, signed))
    }

    /// Whether there is a package of `version`, which nobody checked.
    pub(crate) fn has(&self, version: &str) -> bool {
        self.dirs().iter().any(|dir| {
            let name = dir.file_name().unwrap_or_default().to_string_lossy();
            name.rsplit_once('-').is_some_and(|(v, _)| v == version)
        })
    }

    /// The package of `version`, every program of it checked.
    #[must_use]
    pub fn held(&self, version: &str) -> Option<Held> {
        self.taken(version).ok()
    }

    /// The same, or why the one that is here is not used.
    ///
    /// # Errors
    /// What the check said, and nothing where there is none.
    pub(crate) fn taken(&self, version: &str) -> Result<Held, Option<Refused>> {
        let mut refused = None;
        self.usable(
            |name| name.rsplit_once('-').is_some_and(|(v, _)| v == version),
            |why| refused = Some(why),
        )
        .into_iter()
        .next()
        .ok_or(refused)
    }

    /// Every package that is whole and is what was signed, newest first. Any
    /// other is passed over, with the reason in the log.
    #[must_use]
    pub fn all(&self) -> Vec<Held> {
        self.usable(|_| true, drop)
    }

    fn usable(&self, wanted: impl Fn(&str) -> bool, mut refused: impl FnMut(Refused)) -> Vec<Held> {
        let mut found: Vec<Held> = self
            .dirs()
            .into_iter()
            .filter(|dir| wanted(&dir.file_name().unwrap_or_default().to_string_lossy()))
            .filter_map(|dir| match self.take_up(&dir) {
                Ok(held) => held,
                Err(why) => {
                    tracing::warn!("the package in {} is not used: {why}", dir.display());
                    refused(why);
                    None
                }
            })
            .collect();
        found.sort_by(|a, b| b.version.cmp_precedence(&a.version));
        found
    }

    fn dirs(&self) -> Vec<PathBuf> {
        fs::read_dir(&self.dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|entry| !entry.file_name().to_string_lossy().starts_with('.'))
            .map(|entry| entry.path())
            .collect()
    }

    /// Checks one package; `None` when it is just being removed.
    fn take_up(&self, dir: &Path) -> Result<Option<Held>, Refused> {
        let io = |e: io::Error| Refused::Io(e.to_string());
        let users = lock_file(&dir.join(USERS)).map_err(io)?;
        if users.try_lock_shared().is_err() {
            return Ok(None);
        }
        let read = |name: &str, most: u64| read_file(&dir.join(name), most);
        let bytes = read(MANIFEST, baylee_package::MOST_MANIFEST_BYTES).map_err(io)?;
        let signature = read(SIGNATURE, baylee_package::MOST_SIGNATURE_BYTES).map_err(io)?;
        // The version is the directory's name's; what counts is what was
        // signed, and that names the directory.
        let name = dir.file_name().unwrap_or_default().to_string_lossy();
        let version = name.rsplit_once('-').map_or("", |(version, _)| version);
        let signed = self.signed(version, bytes, signature, None)?;
        for program in &signed.manifest.programs {
            if PACKAGE_PROGRAMS.contains(&program.name.as_str()) {
                let (digest, _) = file_id(&dir.join(&program.name)).map_err(io)?;
                if digest != program.sha256 {
                    return Err(Refused::ProgramDigest(program.name.clone()));
                }
            }
        }
        let version = Version::parse(&signed.manifest.version)
            .map_err(|e| Refused::MalformedManifest(e.to_string()))?;
        Ok(Some(Held {
            version,
            manifest: signed.manifest,
            dir: dir.to_owned(),
            _users: users,
        }))
    }

    /// Removes every package `keep` does not want and nobody runs. `false`
    /// where one was in use, which may be over a moment later.
    pub fn sweep(&self, keep: impl Fn(&str, &str) -> bool) -> bool {
        let mut free = true;
        for dir in self.dirs() {
            let name = dir.file_name().unwrap_or_default().to_string_lossy();
            let (version, commit) = name.rsplit_once('-').unwrap_or((&name, ""));
            if keep(version, commit) {
                continue;
            }
            let Ok(users) = lock_file(&dir.join(USERS)) else {
                continue;
            };
            if users.try_lock().is_err() {
                free = false;
                continue;
            }
            match fs::remove_dir_all(&dir) {
                Ok(()) => tracing::info!("removed the package {name}: nothing uses it any more"),
                Err(e) => tracing::warn!("{} could not be removed: {e}", dir.display()),
            }
        }
        free
    }
}

/// The store, held for writing.
#[derive(Debug)]
pub struct Writing<'a> {
    store: &'a Store,
    _lock: File,
}

/// An archive on its way. It stays when the fetch, or the whole gateway, ends
/// before it is whole, and the next fetch goes on from there.
#[derive(Debug)]
pub struct Part {
    /// Where it lies.
    pub path: PathBuf,
    /// Written at its end.
    pub file: File,
    /// How much of it is there.
    pub came: u64,
}

impl Part {
    /// Begins anew.
    ///
    /// # Errors
    /// The file's.
    pub fn restart(&mut self) -> io::Result<()> {
        self.file.set_len(0)?;
        self.came = 0;
        Ok(())
    }
}

impl Writing<'_> {
    /// What has come of the archive of `signed`, on the store's own disk.
    ///
    /// # Errors
    /// It cannot be made or opened.
    pub fn part(&self, signed: &Signed) -> io::Result<Part> {
        let path = self.store.about(PART, signed);
        let mut options = File::options();
        options.create(true).append(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let file = options.open(&path)?;
        let came = file.metadata()?.len();
        Ok(Part { path, file, came })
    }

    /// Puts the package in `archive` into the store.
    ///
    /// # Errors
    /// What the package crate refuses; nothing of it is left then.
    pub fn unpack(&self, signed: &Signed, archive: &Path) -> Result<Held, Refused> {
        self.place(signed, |dir| {
            unpack_only(archive, &signed.manifest, dir, Some(&PACKAGE_PROGRAMS))
        })
    }

    /// Puts the package into the store from the programs in `from`, where an
    /// installed package's lie beside each other: copied, so that what was
    /// checked is what is run whatever happens to the originals.
    ///
    /// # Errors
    /// A program there is not the signed one, or the copy failed.
    pub fn copy(&self, signed: &Signed, from: &Path) -> Result<Held, Refused> {
        self.place(signed, |dir| {
            let io = |e: io::Error| Refused::Io(e.to_string());
            baylee_package::create_private_dir(dir).map_err(io)?;
            for name in PACKAGE_PROGRAMS {
                fs::copy(from.join(name), dir.join(name)).map_err(io)?;
            }
            Ok(())
        })
    }

    fn place(
        &self,
        signed: &Signed,
        fill: impl FnOnce(&Path) -> Result<(), Refused>,
    ) -> Result<Held, Refused> {
        let io = |e: io::Error| Refused::Io(e.to_string());
        let manifest = &signed.manifest;
        let commit = &manifest.commit[..12];
        let last = self
            .store
            .dir
            .join(format!("{}-{commit}", manifest.version));
        let new = self
            .store
            .dir
            .join(format!("{UNFINISHED}{}-{commit}", manifest.version));
        let placed = fill(&new).and_then(|()| {
            fs::write(new.join(MANIFEST), &signed.bytes).map_err(io)?;
            fs::write(new.join(SIGNATURE), &signed.signature).map_err(io)?;
            if last.exists() {
                // It was there and did not pass, or nobody would be here.
                fs::remove_dir_all(&last).map_err(io)?;
            }
            fs::rename(&new, &last).map_err(io)?;
            // The rename has to be on the disk before a record names it.
            #[cfg(unix)]
            File::open(&self.store.dir)
                .and_then(|dir| dir.sync_all())
                .map_err(io)?;
            Ok(())
        });
        if let Err(why) = placed {
            let _ = fs::remove_dir_all(&new);
            return Err(why);
        }
        match self.store.take_up(&last) {
            Ok(Some(held)) => Ok(held),
            Ok(None) => Err(Refused::Io("another gateway is removing it".into())),
            Err(why) => {
                let _ = fs::remove_dir_all(&last);
                Err(why)
            }
        }
    }
}

/// Whether the file is there and was written lately.
fn recent(path: &Path) -> bool {
    fs::metadata(path)
        .and_then(|about| about.modified())
        .is_ok_and(|at| at.elapsed().is_ok_and(|age| age < LASTS))
}

/// A small file whole; one larger than it may be is an error.
fn read_file(path: &Path, most: u64) -> io::Result<Vec<u8>> {
    use io::Read as _;
    let mut bytes = Vec::new();
    File::open(path)?.take(most + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > most {
        return Err(io::Error::other(format!("{} is too large", path.display())));
    }
    Ok(bytes)
}

pub(crate) fn lock_file(path: &Path) -> io::Result<File> {
    File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)
}
