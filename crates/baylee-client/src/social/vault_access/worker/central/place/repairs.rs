//! Repair only a rejected local replica with an authenticated Central counterpart.
use super::{
    ChatDevice, Error, Local, MemoryDisk, Social, account_part, local_snapshot, merge, persist,
    social,
};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

#[derive(Default)]
pub(in super::super) struct Repairs {
    damaged: Vec<PathBuf>,
}

impl Repairs {
    pub(in super::super) fn merge_local(
        &mut self,
        machine: &mut Social,
        device: &ChatDevice,
        path: PathBuf,
        current: &mut MemoryDisk,
    ) -> Result<(), Error> {
        let keys = baylee_seal::DeviceSecrets::from_bytes(device.key.bytes());
        let archive = MemoryDisk {
            files: local_snapshot(&path)?,
        };
        // restore_archive authenticates before mutation. Recheck only on failure,
        // so conflicts between two intact histories still stop startup.
        match merge(machine, &keys, &archive, current) {
            Err(Error::Authentication)
                if device.history.as_ref().is_some_and(|snapshot| {
                    snapshot
                        .files
                        .iter()
                        .any(|file| file.name == social::disk::STATE_FILE)
                }) && Social::validate_archive_files(&keys, &archive).is_err() =>
            {
                self.damaged.push(path);
                Ok(())
            }
            result => result,
        }
    }

    /// The caller holds the account's exclusive guard. Keep even unreadable
    /// ciphertext, as it may contain messages that were never uploaded. All of
    /// `disk` stays on this device; `upload` gets what the account takes.
    pub(in super::super) async fn publish(
        self,
        target: &Path,
        device: &ChatDevice,
        disk: MemoryDisk,
        upload: impl AsyncFnOnce(BTreeMap<String, Vec<u8>>) -> Result<(), Error>,
    ) -> Result<Local, Error> {
        let replacing = self.damaged.iter().any(|path| path == target);
        let staged = target.with_extension(format!("repair-{}", uuid::Uuid::now_v7()));
        let destination = if replacing { staged.as_path() } else { target };
        if replacing {
            #[cfg(unix)]
            let builder = {
                use std::os::unix::fs::DirBuilderExt as _;
                let mut builder = fs::DirBuilder::new();
                builder.mode(0o700);
                builder
            };
            #[cfg(not(unix))]
            let builder = fs::DirBuilder::new();
            builder.create(&staged).map_err(|_| Error::Io)?;
        }
        let result =
            match persist(destination, &disk).and_then(|()| account_part(device, disk.files)) {
                Ok(files) => upload(files).await,
                Err(error) => Err(error),
            };
        if let Err(error) = result {
            if replacing {
                let _ = fs::remove_dir_all(&staged);
            }
            return Err(error);
        }
        // A crash between renames leaves an absent cache and a confirmed
        // remote archive. The next startup can populate the cache normally.
        for path in self.damaged {
            let mut backup = path.with_extension("").into_os_string();
            backup.push(format!("{}{}", social::disk::DAMAGED, uuid::Uuid::now_v7()));
            fs::rename(&path, backup).map_err(|_| Error::Io)?;
            if path == target {
                fs::rename(&staged, target).map_err(|_| Error::Io)?;
            }
        }
        Ok(Local::at(target.to_owned()))
    }
}
