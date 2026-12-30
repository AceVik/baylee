//! A lock protects selection and replacement across processes. Fixed slot
//! names keep all user-supplied bytes out of filesystem paths.
use crate::{Error, Record, record::MAX_RECORD};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
};

#[cfg(windows)]
mod acl;

const SLOTS: [&str; 4] = ["1.quick", "2.quick", "3.quick", "4.quick"];

// PLATFORM(android): Android supplies both the activity and the no-backup directory.
#[cfg(not(target_os = "android"))]
mod desktop {
    use super::{Error, Path, Store};

    impl Store {
        /// Open a desktop profile under its trusted root.
        ///
        /// # Errors
        /// An unsafe or busy directory.
        pub fn open(root: &Path) -> Result<Self, Error> {
            Self::at(root)
        }
    }

    impl crate::Native {
        /// The sealer of this desktop process.
        ///
        /// # Errors
        /// Only a phone needs a live activity.
        #[allow(clippy::unnecessary_wraps)] // Android can fail to attach to the VM.
        pub fn current() -> Result<Self, Error> {
            Ok(Self)
        }

        /// Open the record directory of this profile.
        ///
        /// # Errors
        /// An unsafe or busy directory.
        pub fn store(&self, root: &Path) -> Result<Store, Error> {
            Store::open(root)
        }
    }
}

/// Private record directory. Drop the store to release its exclusive lock.
pub struct Store {
    dir: PathBuf,
    _lock: File,
}

/// What one of the fixed files holds.
enum Slot {
    Free,
    /// Not a record this build reads: damaged, or written by a newer one.
    Unreadable,
    Held(Record),
}

impl Store {
    /// Open an isolated fixture on any platform.
    ///
    /// # Errors
    /// The directory is unsafe or busy.
    #[cfg(feature = "dev-software")]
    pub fn fixture(root: &Path) -> Result<Self, Error> {
        Self::at(root)
    }

    /// Use the trusted profile root. Android uses the activity's no-backup directory.
    ///
    /// # Errors
    /// The directory is unsafe or another process is updating it.
    pub(crate) fn at(root: &Path) -> Result<Self, Error> {
        fs::create_dir_all(root).map_err(|_| Error::Io)?;
        let dir = root.canonicalize().map_err(|_| Error::Io)?.join("quick");
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            match fs::DirBuilder::new().mode(0o700).create(&dir) {
                Ok(()) => (),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => (),
                Err(_) => return Err(Error::Io),
            }
            private(&fs::symlink_metadata(&dir).map_err(|_| Error::Io)?, true)?;
        }
        #[cfg(windows)]
        acl::create_dir(&dir)?;
        let path = dir.join("lock");
        exists(&path)?;
        let lock = options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&path)
            .map_err(|_| Error::Io)?;
        exists(&path)?;
        lock.try_lock().map_err(|_| Error::Busy)?;
        Ok(Self { dir, _lock: lock })
    }

    fn slots(&self) -> Result<Vec<(PathBuf, Slot)>, Error> {
        SLOTS
            .iter()
            .map(|name| {
                let path = self.dir.join(name);
                let slot = if exists(&path)? {
                    let mut bytes = Vec::new();
                    options()
                        .read(true)
                        .open(&path)
                        .map_err(|_| Error::Io)?
                        .take(u64::try_from(MAX_RECORD + 1).map_err(|_| Error::Invalid)?)
                        .read_to_end(&mut bytes)
                        .map_err(|_| Error::Io)?;
                    Record::parse(&bytes).map_or(Slot::Unreadable, Slot::Held)
                } else {
                    Slot::Free
                };
                Ok((path, slot))
            })
            .collect()
    }

    fn offer(&self, account: [u8; 16]) -> PathBuf {
        self.dir
            .join(format!("{}.asked", uuid::Uuid::from_bytes(account)))
    }

    /// Whether this installation already offered the account a device sign-in.
    ///
    /// # Errors
    /// An unsafe file.
    pub fn offered(&self, account: [u8; 16]) -> Result<bool, Error> {
        exists(&self.offer(account))
    }

    /// Remember a shown offer without keeping a name or credential.
    ///
    /// # Errors
    /// Could not write the private marker.
    pub fn mark_offered(&self, account: [u8; 16]) -> Result<(), Error> {
        let path = self.offer(account);
        if !exists(&path)? {
            self.replace(&path, &[])?;
        }
        Ok(())
    }

    /// List all enrolled accounts. The names have yet to be authenticated. A
    /// file this build cannot read is left out: it shuts no other account out.
    ///
    /// # Errors
    /// Any unsafe file fails the read.
    pub fn records(&self) -> Result<Vec<Record>, Error> {
        Ok(self
            .slots()?
            .into_iter()
            .filter_map(|(_, slot)| match slot {
                Slot::Held(record) => Some(record),
                Slot::Free | Slot::Unreadable => None,
            })
            .collect())
    }

    /// Atomically install an account's current record. Return the replaced
    /// record so its platform key can be forgotten. An unreadable file gives
    /// way once no other place is free.
    ///
    /// # Errors
    /// Full store, unsafe permissions or failed durable write.
    pub fn put(&mut self, record: &Record) -> Result<Option<Record>, Error> {
        let binding = record.binding();
        let mut slots = self.slots()?;
        let index = slots
            .iter()
            .position(|(_, slot)| {
                matches!(slot, Slot::Held(old) if old.binding().account == binding.account
                    && old.binding().origin == binding.origin)
            })
            .or_else(|| slots.iter().position(|(_, s)| matches!(s, Slot::Free)))
            .or_else(|| {
                slots
                    .iter()
                    .position(|(_, s)| matches!(s, Slot::Unreadable))
            })
            .ok_or(Error::Full)?;
        let (path, slot) = slots.swap_remove(index);
        self.replace(&path, &record.encode()?)?;
        Ok(match slot {
            Slot::Held(old) => Some(old),
            Slot::Free | Slot::Unreadable => None,
        })
    }

    /// Remove only the selected enrolment. A newer device in its slot survives.
    ///
    /// # Errors
    /// Unsafe file, or failed deletion.
    pub fn remove(&mut self, record: &Record) -> Result<(), Error> {
        for (path, slot) in self.slots()? {
            if let Slot::Held(old) = slot
                && old.encode()? == record.encode()?
            {
                fs::remove_file(path).map_err(|_| Error::Io)?;
                #[cfg(unix)]
                self.sync()?;
                break;
            }
        }
        Ok(())
    }

    #[cfg(unix)]
    fn sync(&self) -> Result<(), Error> {
        File::open(&self.dir)
            .and_then(|dir| dir.sync_all())
            .map_err(|_| Error::Io)
    }

    fn replace(&self, path: &Path, bytes: &[u8]) -> Result<(), Error> {
        let temp = self.dir.join(format!(".{}.tmp", uuid::Uuid::now_v7()));
        let mut file = options()
            .write(true)
            .create_new(true)
            .open(&temp)
            .map_err(|_| Error::Io)?;
        let write = || {
            exists(&temp)?;
            file.write_all(bytes)
                .and_then(|()| file.sync_all())
                .map_err(|_| Error::Io)?;
            drop(file);
            #[cfg(unix)]
            {
                fs::rename(&temp, path).map_err(|_| Error::Io)?;
                self.sync()
            }
            #[cfg(windows)]
            acl::replace(&temp, path)
        };
        write().inspect_err(|_| {
            let _ = fs::remove_file(&temp);
        })
    }
}

fn options() -> OpenOptions {
    let options = OpenOptions::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        let mut options = options;
        options
            .mode(0o600)
            .custom_flags(rustix::fs::OFlags::NOFOLLOW.bits().cast_signed());
        options
    }
    #[cfg(windows)]
    {
        options
    }
}

#[cfg(unix)]
fn private(meta: &fs::Metadata, directory: bool) -> Result<(), Error> {
    use std::os::unix::fs::MetadataExt;
    let valid = if directory {
        meta.is_dir() && meta.mode() & 0o7777 == 0o700
    } else {
        meta.is_file() && meta.nlink() == 1 && meta.mode() & 0o7777 == 0o600
    };
    if !valid || meta.uid() != rustix::process::geteuid().as_raw() {
        return Err(Error::Io);
    }
    Ok(())
}

fn exists(path: &Path) -> Result<bool, Error> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_file() => {
            #[cfg(unix)]
            private(&meta, false)?;
            #[cfg(windows)]
            acl::check(path)?;
            Ok(true)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        _ => Err(Error::Io),
    }
}
