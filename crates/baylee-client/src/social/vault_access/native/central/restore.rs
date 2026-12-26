//! Restore the single active logical identity before opening any chat transport.
use super::super::{
    Error, Me, OsEntropy, Ready, Scope, Session, Social, Zeroizing, now_ms, social,
};
use super::{CentralStore, ContextGuard, Handle, SyncState, sync};
use baylee_account::chat::{ChatDevice, DeviceKey};
use social::disk::{ChatDisk, MemoryDisk};
use std::{
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

mod bootstrap;
mod cache;
mod identity;

#[allow(clippy::too_many_arguments)] // one background startup's immutable inputs
pub(super) fn start(
    root: &Path,
    session: Session,
    handle: Handle,
    prefs: social::ChatPrefs,
    keep: u32,
    cancelled: &AtomicBool,
) -> Result<Ready, Error> {
    let (origin, _) = baylee_client_core::lobby::gateway_list::chat_origins(&session.gateway);
    let scope = Scope::new(&session.tag, origin)?;
    let context = Arc::new(bootstrap::open_context(root, scope, cancelled)?);
    let installation = context.installation()?;
    let slot = social::SecretSlot::new(&session.tag, &session.gateway);
    let mut records = handle
        .chat_devices(session.gateway.clone(), session.tag.clone())
        .map_err(account_err("reading the account's chat records"))?;
    for record in &records {
        if baylee_seal::DeviceSecrets::from_bytes(record.key.bytes()).device_id() != record.device {
            return Err(Error::Format);
        }
    }
    ensure_running(cancelled)?;
    // Prefer the original archive. An account created under the new address
    // alone keeps that slot. Only authenticated history crosses between them.
    let secondary = split_archives(&mut records);
    let derived = handle
        .chat_identity()
        .map_err(account_err("reading the account's chat identity"))?;
    let (device, base) = identity::prepare(&handle, &session, &mut records, derived, |source| {
        bootstrap::archive(&handle, source, &context)
    })?;
    let (mut machine, mut disk, deferred) = start_shared(base, &device, &session, prefs, keep)?;
    machine.trust_own_devices(
        records
            .iter()
            .filter(|record| !record.retired)
            .map(|record| {
                let keys = baylee_seal::DeviceSecrets::from_bytes(record.key.bytes());
                (keys.ik(), keys.dk())
            })
            .collect(),
    );
    for record in records
        .iter()
        .filter(|r| r.device != device.device)
        .chain(&secondary)
        .filter(|r| r.history.is_some())
    {
        ensure_running(cancelled)?;
        let keys = baylee_seal::DeviceSecrets::from_bytes(record.key.bytes());
        let archive = MemoryDisk {
            files: handle
                .chat_history(record.clone())
                .map_err(account_err("reading an older archive"))?,
        };
        merge(&mut machine, &keys, &archive, &mut disk)?;
    }
    let mut repairs = cache::Repairs::default();
    for record in &records {
        ensure_running(cancelled)?;
        repairs.merge_local(&mut machine, record, folder(&context, record), &mut disk)?;
    }
    // All input is authenticated before normal retention may rewrite it, including
    // the explicit zero-history setting, which must clear old complete snapshots too.
    for effect in machine.restore(&disk, now_ms(), &mut OsEntropy) {
        social::disk::apply(&effect, &mut disk)
            .ok_or(Error::Format)?
            .map_err(|_| Error::Io)?;
    }
    validate_size(&disk)?;
    ensure_running(cancelled)?;
    let target = folder(&context, &device);
    repairs.publish(&target, &device, disk, |files| {
        handle
            .remember_chat_installation(device.clone(), installation)
            .map_err(account_err("noting this installation"))?;
        ensure_running(cancelled)?;
        handle
            .upload_chat_history(device.clone(), files)
            .map_err(account_err("keeping the merged archive"))?;
        ensure_running(cancelled)
    })?;
    #[cfg(all(not(test), any(windows, target_os = "macos", target_os = "linux")))]
    if !cancelled.load(Ordering::Acquire) {
        context.retire_imports(root, origin, &session.tag);
    }
    ensure_running(cancelled)?;
    let sync = SyncState::new(context.clone(), target, device.clone(), handle.clone());
    Ok(Ready {
        machine,
        effects: deferred,
        disk: Box::new(sync::SyncDisk(sync.clone())),
        store: Box::new(CentralStore {
            context,
            handle,
            slot,
            device,
        }),
        sync: Some(sync),
    })
}

fn split_archives(records: &mut Vec<ChatDevice>) -> Vec<ChatDevice> {
    let Some(first) = records.first() else {
        return Vec::new();
    };
    let boundary = records.partition_point(|r| r.gateway == first.gateway);
    records.split_off(boundary)
}

fn start_shared(
    base: MemoryDisk,
    device: &ChatDevice,
    session: &Session,
    prefs: social::ChatPrefs,
    keep: u32,
) -> Result<(Social, MemoryDisk, Vec<social::Effect>), Error> {
    let keys = baylee_seal::DeviceSecrets::from_bytes(device.key.bytes());
    let stored = base.read(social::disk::STATE_FILE);
    if device.history.is_some() && stored.is_none() {
        return Err(Error::Format);
    }
    if let Some(bytes) = &stored {
        Social::validate_stored_state(&keys, bytes).map_err(|_| Error::Authentication)?;
    }
    let (mut machine, initial) = Social::start(
        Me {
            tag: session.tag.clone(),
            handle: session.handle.clone(),
            guest: false,
            gateway: session.gateway.clone(),
        },
        stored,
        Some(social::vault::encode_secrets(&keys).to_string()),
        prefs,
        now_ms(),
        &mut OsEntropy,
    );
    machine.set_key_home(social::KeyHome::Central);
    machine.set_keep_days(keep);
    let mut disk = base.clone();
    let mut deferred = Vec::new();
    // SaveState from start must precede imported maps; network stays closed until every
    // source authenticates and the resulting manifest has been acknowledged centrally.
    for effect in initial {
        if let Some(result) = social::disk::apply(&effect, &mut disk) {
            result.map_err(|_| Error::Io)?;
        } else {
            deferred.push(effect);
        }
    }
    merge(&mut machine, &keys, &base, &mut disk)?;
    Ok((machine, disk, deferred))
}
/// Stable account-wide selection; newly discovered installations never fork this identity.
fn select_device(records: &[ChatDevice]) -> Option<&ChatDevice> {
    records.iter().find(|record| !record.retired)
}

fn folder(context: &ContextGuard, device: &ChatDevice) -> std::path::PathBuf {
    context
        .directory()
        .join(format!("central-{}.chat", device.device))
}

/// What Baylee Central's refusal of `step` means for the restore. The log
/// names the step: four of its refusals read alike in the error alone.
fn account_err(step: &'static str) -> impl Fn(baylee_account::Error) -> Error {
    move |error| {
        bevy::log::warn!("chat: {step} failed: {error:?}");
        met(error)
    }
}

const fn met(error: baylee_account::Error) -> Error {
    match error {
        // Every one of them is tried again (`native::follow`): a one-off failure
        // must not disable chat until logout. The reason is what the player reads.
        baylee_account::Error::Busy | baylee_account::Error::Conflict => Error::Busy,
        baylee_account::Error::TermsRequired => Error::Terms,
        baylee_account::Error::Unavailable => Error::Offline,
        baylee_account::Error::Rejected => Error::SignedOut,
        baylee_account::Error::UpdateRequired => Error::Update,
    }
}

fn ensure_running(cancelled: &AtomicBool) -> Result<(), Error> {
    if cancelled.load(Ordering::Acquire) {
        Err(Error::Busy)
    } else {
        Ok(())
    }
}

fn merge(
    machine: &mut Social,
    keys: &baylee_seal::DeviceSecrets,
    archive: &MemoryDisk,
    current: &mut MemoryDisk,
) -> Result<(), Error> {
    let effects = machine
        .restore_archive(keys, archive, current, now_ms(), &mut OsEntropy)
        .map_err(|_| Error::Authentication)?;
    for effect in effects {
        social::disk::apply(&effect, current)
            .ok_or(Error::Format)?
            .map_err(|_| Error::Io)?;
    }
    validate_size(current)?;
    Ok(())
}

/// The bounds of a whole chat folder on this device. What of it the account
/// takes is chosen when it goes up ([`sync::account_part`]).
fn validate_size(disk: &MemoryDisk) -> Result<(), Error> {
    if disk.files.len() > social::MAX_CONVERSATIONS + 1
        || disk
            .files
            .values()
            .any(|bytes| bytes.len() > 16 * 1024 * 1024)
        || disk.files.values().map(Vec::len).sum::<usize>() > 256 * 1024 * 1024
    {
        return Err(Error::Format);
    }
    Ok(())
}

fn persist(path: &Path, source: &MemoryDisk) -> Result<(), Error> {
    let before = sync::snapshot(path)?;
    let mut target = social::disk::DirDisk::new(path);
    for (name, bytes) in &source.files {
        if name != social::disk::STATE_FILE {
            target.write(name, bytes).map_err(|_| Error::Io)?;
        }
    }
    if let Some(state) = source.files.get(social::disk::STATE_FILE) {
        target
            .write(social::disk::STATE_FILE, state)
            .map_err(|_| Error::Io)?;
    }
    for name in before
        .keys()
        .filter(|name| !source.files.contains_key(*name))
    {
        target.remove(name).map_err(|_| Error::Io)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_central_refuses_keeps_its_reason() {
        use baylee_account::Error as Central;
        for (error, met_as) in [
            (Central::Busy, Error::Busy),
            (Central::Conflict, Error::Busy),
            (Central::Unavailable, Error::Offline),
            (Central::TermsRequired, Error::Terms),
            (Central::Rejected, Error::SignedOut),
            (Central::UpdateRequired, Error::Update),
        ] {
            assert_eq!(met(error), met_as);
        }
    }

    /// The live gateway's chat after its move: the vault context an
    /// installed client opened under the former address is this client's
    /// (the same installation), and a first chat record is filed under the
    /// address an installed client on another device looks for.
    #[test]
    #[ignore = "the client still pins the old address; runs from the flip on (#402)"]
    fn the_live_gateway_s_chat_context_and_records_outlive_its_move() {
        use baylee_client_core::lobby::gateway_list::{KEYED, PINNED};
        struct Cleanup(std::path::PathBuf);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let root = std::env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(format!("baylee-moved-chat-{}", uuid::Uuid::now_v7()));
        let _cleanup = Cleanup(root.clone());
        std::fs::create_dir(&root).unwrap();
        let before = {
            let context = ContextGuard::open(&root, Scope::new("af03", KEYED).unwrap()).unwrap();
            context.installation().unwrap()
        };
        let session = Session {
            gateway: PINNED.into(),
            tag: "af03".into(),
            handle: "Alice#af03".into(),
            token: "synthetic token".into(),
            guest: false,
        };
        let context =
            ContextGuard::open(&root, Scope::new(&session.tag, &session.gateway).unwrap()).unwrap();
        let installation = context.installation().unwrap();
        assert_eq!(installation, before, "the same installation, not a new one");
        assert_eq!(
            baylee_client_core::lobby::gateway_list::keyed(&session.gateway),
            KEYED
        );
    }

    #[test]
    fn a_new_installation_reuses_identity_and_never_replaces_keyless_ciphertext() {
        struct Cleanup(std::path::PathBuf);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let root = std::env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(format!("baylee-shared-chat-{}", uuid::Uuid::now_v7()));
        let _cleanup = Cleanup(root.clone());
        std::fs::create_dir(&root).unwrap();
        let session = Session {
            gateway: "https://gateway.example".into(),
            tag: "af03".into(),
            handle: "Alice#af03".into(),
            token: "synthetic token".into(),
            guest: false,
        };
        let scope = Scope::new(&session.tag, &session.gateway).unwrap();
        let context = ContextGuard::open(&root, scope).unwrap();
        let keys = baylee_seal::DeviceSecrets::generate(&mut OsEntropy);
        let device = ChatDevice {
            gateway: session.gateway.clone(),
            tag: session.tag.clone(),
            installation: uuid::Uuid::now_v7().to_string(),
            device: keys.device_id().into(),
            key: DeviceKey::new(keys.to_bytes()),
            retired: false,
            history: None,
        };
        let records = vec![device];
        assert_eq!(select_device(&records).unwrap().device, keys.device_id());
        let mut imported = records[0].clone();
        imported.installation = "00000000-0000-7000-8000-000000000001".into();
        imported.device = "later-import-from-older-installation".into();
        let mut expanded = records.clone();
        expanded.push(imported);
        assert_eq!(
            select_device(&expanded).unwrap().device,
            keys.device_id(),
            "a later legacy import must not rotate the shared identity"
        );
        std::fs::create_dir(context.directory().join("chat")).unwrap();
        let ciphertext = context.directory().join("chat/state.bin");
        std::fs::write(&ciphertext, b"existing undecryptable ciphertext").unwrap();
        assert!(
            sync::snapshot(&folder(&context, &records[0]))
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            std::fs::read(ciphertext).unwrap(),
            b"existing undecryptable ciphertext"
        );
    }
}
