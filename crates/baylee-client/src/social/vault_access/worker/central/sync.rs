//! Bounded ciphertext snapshots. Central uploads run on the account worker.
#![forbid(unsafe_code)]
use super::super::{Error, Social, social};
use super::{
    ChatDevice, Handle,
    place::{Local, Place},
};
use social::disk::{ChatDisk, MemoryDisk};
use std::{
    collections::BTreeMap,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::Duration,
};
use web_time::Instant;

pub(crate) struct SyncState {
    local: Mutex<Local>,
    batch: Mutex<()>,
    place: Arc<Place>,
    device: ChatDevice,
    handle: Handle,
    changed: AtomicU64,
    uploaded: AtomicU64,
    pending: AtomicBool,
    failed: AtomicBool,
    local_failed: AtomicBool,
    last_attempt: Mutex<Option<Instant>>,
    complete: (Mutex<()>, std::sync::Condvar),
}

impl SyncState {
    pub(crate) fn folder(&self) -> Option<std::path::PathBuf> {
        Some(self.place.own()?.to_owned())
    }

    pub(super) fn new(
        place: Arc<Place>,
        local: Local,
        device: ChatDevice,
        handle: Handle,
    ) -> Arc<Self> {
        Arc::new(Self {
            local: Mutex::new(local),
            batch: Mutex::new(()),
            place,
            device,
            handle,
            changed: AtomicU64::new(1),
            uploaded: AtomicU64::new(1),
            pending: AtomicBool::new(false),
            failed: AtomicBool::new(false),
            local_failed: AtomicBool::new(false),
            last_attempt: Mutex::new(None),
            complete: (Mutex::new(()), std::sync::Condvar::new()),
        })
    }

    pub(crate) fn generation(&self) -> u64 {
        self.changed.load(Ordering::Acquire)
    }

    pub(crate) fn begin_batch(&self) -> Option<std::sync::MutexGuard<'_, ()>> {
        if let Ok(guard) = self.batch.lock() {
            Some(guard)
        } else {
            self.local_failed.store(true, Ordering::Release);
            None
        }
    }

    fn capture(&self) -> Result<(u64, BTreeMap<String, Vec<u8>>), Error> {
        let (generation, files) = {
            let _batch = self.batch.lock().map_err(|_| Error::Io)?;
            let local = self.local.lock().map_err(|_| Error::Io)?;
            if self.local_failed.load(Ordering::Acquire) {
                return Err(Error::Io);
            }
            (self.changed.load(Ordering::Acquire), local.snapshot()?)
        };
        Ok((generation, account_part(&self.device, files)?))
    }

    pub(crate) fn acknowledged(&self) -> Option<u64> {
        (!self.local_failed.load(Ordering::Acquire) && self.handle.is_active())
            .then(|| self.uploaded.load(Ordering::Acquire))
    }

    pub(crate) fn status(&self) -> crate::social::vault_access::SyncStatus {
        use crate::social::vault_access::SyncStatus;
        if self.failed.load(Ordering::Acquire) || self.local_failed.load(Ordering::Acquire) {
            SyncStatus::Failed
        } else if self.changed.load(Ordering::Acquire) == self.uploaded.load(Ordering::Acquire) {
            SyncStatus::Saved
        } else {
            SyncStatus::Pending
        }
    }

    pub(crate) fn queue(self: &Arc<Self>, force: bool) {
        if self.local_failed.load(Ordering::Acquire) {
            return;
        }
        if self.changed.load(Ordering::Acquire) == self.uploaded.load(Ordering::Acquire) {
            return;
        }
        let Ok(mut last) = self.last_attempt.lock() else {
            self.failed.store(true, Ordering::Release);
            return;
        };
        if !force && last.is_some_and(|time| time.elapsed() < Duration::from_secs(5)) {
            return;
        }
        if self
            .pending
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            return;
        }
        *last = Some(Instant::now());
        drop(last);
        let state = self.clone();
        if !self.handle.submit(async move |account| {
            let result = async {
                // A snapshot is consistent with a completed local disk operation. Never hold
                // this lock during network/KDF work, which must not block rendering.
                let (generation, files) = state.capture()?;
                account
                    .upload_chat_history(state.device.clone(), files)
                    .await
                    .map_err(|_| Error::Io)?;
                state.uploaded.store(generation, Ordering::Release);
                Ok::<(), Error>(())
            }
            .await;
            state.failed.store(result.is_err(), Ordering::Release);
            state.pending.store(false, Ordering::Release);
            state.complete.1.notify_all();
            // Writes racing the network upload need a second snapshot, including on logout
            // when this job may be the last owner of the account worker's sender.
            if result.is_ok() {
                state.queue(true);
            }
        }) {
            self.pending.store(false, Ordering::Release);
            self.failed.store(true, Ordering::Release);
        }
    }

    fn drain(self: &Arc<Self>) {
        if std::thread::panicking() {
            return;
        }
        self.queue(true);
        if !super::place::WAIT_ON_EXIT {
            return;
        }
        let until = Instant::now() + Duration::from_secs(30);
        let Ok(mut guard) = self.complete.0.lock() else {
            return;
        };
        while self.changed.load(Ordering::Acquire) != self.uploaded.load(Ordering::Acquire) {
            if !self.handle.is_active() {
                break;
            }
            if !self.pending.load(Ordering::Acquire)
                && (self.failed.load(Ordering::Acquire)
                    || self.local_failed.load(Ordering::Acquire))
            {
                break;
            }
            let remaining = until.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                break;
            }
            let Ok((next, _)) = self
                .complete
                .1
                .wait_timeout(guard, remaining.min(Duration::from_secs(1)))
            else {
                return;
            };
            guard = next;
        }
    }
}

pub(super) struct SyncDisk(pub(super) Arc<SyncState>);
impl SyncDisk {
    fn change(
        &self,
        operation: impl FnOnce(&mut dyn ChatDisk) -> Result<(), String>,
    ) -> Result<(), String> {
        let result = self
            .0
            .local
            .lock()
            .map_err(|_| Error::Io.to_string())
            .and_then(|mut local| {
                let result = operation(&mut local.disk);
                if result.is_ok() {
                    self.0.changed.fetch_add(1, Ordering::Release);
                } else {
                    self.0.local_failed.store(true, Ordering::Release);
                }
                result
            });
        if result.is_err() {
            // Do not publish a partial local snapshot or later call it synchronized.
            // Restart performs strict authentication/recovery before writing again.
            self.0.local_failed.store(true, Ordering::Release);
        }
        result
    }
}
impl Drop for SyncDisk {
    fn drop(&mut self) {
        self.0.drain();
    }
}
impl ChatDisk for SyncDisk {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        self.0.local.lock().ok()?.disk.read(path)
    }
    fn list(&self, dir: &str) -> Vec<String> {
        self.0
            .local
            .lock()
            .map_or_else(|_| Vec::new(), |local| local.disk.list(dir))
    }
    fn write(&mut self, path: &str, bytes: &[u8]) -> Result<(), String> {
        self.change(|disk| disk.write(path, bytes))
    }
    /// Beside the archive's files and not one of them ([`local_snapshot`]
    /// never reads it), so nothing is uploaded for it and a failure does not
    /// stop the history's synchronisation.
    fn keep(&mut self, path: &str, bytes: &[u8]) -> Result<(), String> {
        self.0
            .local
            .lock()
            .map_err(|_| Error::Io.to_string())?
            .disk
            .write(path, bytes)
    }
    fn append(&mut self, path: &str, bytes: &[u8]) -> Result<(), String> {
        self.change(|disk| disk.append(path, bytes))
    }
    fn remove(&mut self, path: &str) -> Result<(), String> {
        self.change(|disk| disk.remove(path))
    }
    fn remove_all(&mut self) -> Result<(), String> {
        self.change(|disk| disk.remove_all())
    }
}

/// What of a complete chat folder goes up ([`Social::archive_part`]): the
/// account's document takes a bounded number of conversations, this device
/// as many as it has.
pub(super) fn account_part(
    device: &ChatDevice,
    files: BTreeMap<String, Vec<u8>>,
) -> Result<BTreeMap<String, Vec<u8>>, Error> {
    let keys = baylee_seal::DeviceSecrets::from_bytes(device.key.bytes());
    Social::archive_part(&keys, MemoryDisk { files })
        .map(|part| part.files)
        .map_err(|_| Error::Format)
}

#[cfg(test)]
mod tests {
    use super::super::super::{OsEntropy, Scope};
    use super::super::place::snapshot;
    use super::*;
    use baylee_account::chat::DeviceKey;
    use std::sync::mpsc;
    fn fixture(handle: Handle) -> (Arc<SyncState>, std::path::PathBuf, impl Drop) {
        struct Cleanup(std::path::PathBuf);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let root = std::env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(format!("baylee-chat-failed-write-{}", uuid::Uuid::now_v7()));
        let cleanup = Cleanup(root.clone());
        std::fs::create_dir(&root).unwrap();
        let context = Arc::new(
            Place::at(
                &root,
                Scope::new("af03", "https://gateway.example").unwrap(),
            )
            .unwrap(),
        );
        let keys = baylee_seal::DeviceSecrets::generate(&mut OsEntropy);
        let device = ChatDevice {
            gateway: "https://gateway.example".into(),
            tag: "af03".into(),
            installation: context.installation().unwrap(),
            device: keys.device_id().into(),
            key: DeviceKey::new(keys.to_bytes()),
            retired: false,
            history: None,
        };
        let local = Local::at(root.join("test-chat"));
        (
            SyncState::new(context, local, device, handle),
            root,
            cleanup,
        )
    }

    #[test]
    fn a_quiet_frame_after_the_interval_submits_one_dirty_archive() {
        let (handle, jobs) = Handle::queued_for_test();
        let (state, _, _cleanup) = fixture(handle);
        let mut disk = SyncDisk(state.clone());
        disk.append("history/0123456789abcdef.log", b"one line")
            .unwrap();
        *state.last_attempt.lock().unwrap() = Instant::now().checked_sub(Duration::from_secs(5));
        let mut host = crate::social::SocialHost::default();
        host.vault.sync = Some(state.clone());
        let mut lobby =
            crate::lobby::LobbyState::from_settings(crate::settings::ClientSettings::default());
        super::super::super::follow(&mut host, &mut lobby);
        assert!(jobs.try_recv().is_ok());
        super::super::super::follow(&mut host, &mut lobby);
        assert!(jobs.try_recv().is_err());
        state.uploaded.store(state.generation(), Ordering::Release);
    }

    #[test]
    fn the_last_frame_submits_a_dirty_archive_without_another_edit() {
        use bevy::prelude::App;
        use bevy::window::AppLifecycle;
        let (handle, jobs) = Handle::queued_for_test();
        let (state, _, _cleanup) = fixture(handle);
        let mut disk = SyncDisk(state.clone());
        *state.last_attempt.lock().unwrap() = Some(Instant::now());
        disk.append("history/0123456789abcdef.log", b"one line")
            .unwrap();
        state.queue(false);
        assert!(jobs.try_recv().is_err());
        let mut app = App::new();
        let mut host = crate::social::SocialHost::default();
        host.vault.sync = Some(state.clone());
        app.insert_resource(host);
        crate::leaving::on_leaving(&mut app, crate::social::put_away);
        app.world_mut().write_message(AppLifecycle::WillSuspend);
        app.update();
        assert!(jobs.try_recv().is_ok());
        assert_eq!(state.acknowledged(), Some(1));
        state.pending.store(false, Ordering::Release);
        state.uploaded.store(state.generation(), Ordering::Release);
    }

    #[test]
    fn local_write_failure_blocks_publication_and_delivery_ack() {
        let (state, root, _cleanup) = fixture(Handle::unavailable_for_test());
        let mut disk = SyncDisk(state.clone());
        assert_eq!(state.acknowledged(), Some(1));
        let batch = state.begin_batch().unwrap();
        disk.append("history/0123456789abcdef.log", b"synthetic ciphertext")
            .unwrap();
        let snapshot_state = state.clone();
        let (started, starting) = mpsc::channel();
        let (done, completed) = mpsc::channel();
        let worker = std::thread::spawn(move || {
            started.send(()).unwrap();
            done.send(snapshot_state.capture()).unwrap();
        });
        starting.recv().unwrap();
        let blocked = completed.recv_timeout(Duration::from_millis(100)).is_err();
        disk.write("state.bin", b"synthetic state ciphertext")
            .unwrap();
        drop(batch);
        let (generation, files) = completed
            .recv_timeout(Duration::from_secs(5))
            .unwrap()
            .unwrap();
        worker.join().unwrap();
        assert!(blocked, "a partial effect batch must not publish");
        assert_eq!(generation, state.generation());
        assert_eq!(files.len(), 2);
        assert!(disk.write("../escape", b"synthetic ciphertext").is_err());
        assert_eq!(
            state.acknowledged(),
            None,
            "an earlier durable generation must not hide a failed current write"
        );
        state.queue(true);
        assert!(!state.pending.load(Ordering::Acquire));
        assert!(state.status() == crate::social::vault_access::SyncStatus::Failed);
        assert!(!root.join("escape").exists());
    }

    #[test]
    fn snapshot_requires_a_complete_bounded_chat_namespace() {
        struct Cleanup(std::path::PathBuf);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let root =
            std::env::temp_dir().join(format!("baylee-chat-snapshot-{}", uuid::Uuid::now_v7()));
        let _cleanup = Cleanup(root.clone());
        std::fs::create_dir_all(root.join("history")).unwrap();
        std::fs::write(
            root.join("history/0123456789abcdef.log"),
            b"synthetic ciphertext",
        )
        .unwrap();
        assert!(
            snapshot(&root).is_err(),
            "logs without their conversation mapping must not publish"
        );
        std::fs::write(root.join("state.bin"), b"synthetic state ciphertext").unwrap();
        assert_eq!(snapshot(&root).unwrap().len(), 2);
        std::fs::write(root.join("history/plaintext-or-unknown-file"), b"excluded").unwrap();
        assert!(snapshot(&root).is_err());
        std::fs::remove_file(root.join("history/plaintext-or-unknown-file")).unwrap();
        let file = std::fs::OpenOptions::new()
            .write(true)
            .open(root.join("history/0123456789abcdef.log"))
            .unwrap();
        file.set_len(16 * 1024 * 1024 + 1).unwrap();
        assert!(snapshot(&root).is_err());
    }
}
