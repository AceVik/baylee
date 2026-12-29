//! The packages this machine holds: `<state>/packages/<version>-<commit>/`,
//! each with its signed manifest, the signature and the programs of it a
//! gateway needs. What a manifest says is checked again each time a package
//! is taken up, not only when it arrived.

use crate::parts::PACKAGE_PROGRAMS;
use baylee_package::{Manifest, Refused, file_id, signed_manifest, unpack_only};
use ed25519_dalek::VerifyingKey;
use semver::Version;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

const MANIFEST: &str = "manifest.json";
const SIGNATURE: &str = "manifest.json.sig";
/// Held shared by whoever runs a package's programs.
const USERS: &str = ".users";
/// What an unfinished package or download is called until it is whole.
const UNFINISHED: &str = ".new-";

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
            if entry.file_name().to_string_lossy().starts_with(UNFINISHED) {
                let path = entry.path();
                let _ = fs::remove_dir_all(&path).or_else(|_| fs::remove_file(&path));
            }
        }
        Ok(Writing {
            store: self,
            _lock: lock,
        })
    }

    /// The package of `version`, every program of it checked.
    #[must_use]
    pub fn held(&self, version: &str) -> Option<Held> {
        self.usable(|name| name.rsplit_once('-').is_some_and(|(v, _)| v == version))
            .into_iter()
            .next()
    }

    /// Every package that is whole and is what was signed, newest first. Any
    /// other is passed over, with the reason in the log.
    #[must_use]
    pub fn all(&self) -> Vec<Held> {
        self.usable(|_| true)
    }

    fn usable(&self, wanted: impl Fn(&str) -> bool) -> Vec<Held> {
        let mut found: Vec<Held> = self
            .dirs()
            .into_iter()
            .filter(|dir| wanted(&dir.file_name().unwrap_or_default().to_string_lossy()))
            .filter_map(|dir| match self.take_up(&dir) {
                Ok(held) => held,
                Err(why) => {
                    tracing::warn!("the package in {} is not used: {why}", dir.display());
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

    /// Removes every package `keep` does not want and nobody runs.
    pub fn sweep(&self, keep: impl Fn(&str, &str) -> bool) {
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
                continue;
            }
            match fs::remove_dir_all(&dir) {
                Ok(()) => tracing::info!("removed the package {name}: nothing uses it any more"),
                Err(e) => tracing::warn!("{} could not be removed: {e}", dir.display()),
            }
        }
    }
}

/// The store, held for writing.
#[derive(Debug)]
pub struct Writing<'a> {
    store: &'a Store,
    _lock: File,
}

impl Writing<'_> {
    /// An empty file for a download, on the store's own disk; gone when it is
    /// dropped.
    ///
    /// # Errors
    /// It cannot be made.
    pub fn download(&self) -> io::Result<tempfile::NamedTempFile> {
        tempfile::Builder::new()
            .prefix(UNFINISHED)
            .tempfile_in(&self.store.dir)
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

fn lock_file(path: &Path) -> io::Result<File> {
    File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)
}
