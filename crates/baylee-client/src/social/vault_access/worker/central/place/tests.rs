use super::super::restore::{start_shared, validate_size};
use super::*;
use crate::social::OsEntropy;
use crate::social::Session;
use baylee_account::chat::{DeviceKey, HistorySnapshot};
use baylee_client_core::social::ChatPrefs;
use baylee_seal::{DeviceSecrets, RestKind, at_rest_seal};
use bevy::tasks::block_on;
use std::sync::{atomic::Ordering, mpsc};

struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let path = std::env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(format!("baylee-chat-bootstrap-{}", uuid::Uuid::now_v7()));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn session() -> Session {
    Session {
        gateway: "https://gateway.example".into(),
        tag: "af03".into(),
        handle: "Alice#af03".into(),
        token: "synthetic token".into(),
        guest: false,
    }
}

#[test]
fn corrupt_replica_is_preserved_and_rebuilt_only_after_central_acknowledgement() {
    let temp = Temp::new();
    let session = session();
    let keys = DeviceSecrets::generate(&mut OsEntropy);
    let mut device = ChatDevice {
        gateway: session.gateway.clone(),
        tag: session.tag.clone(),
        installation: uuid::Uuid::now_v7().to_string(),
        device: keys.device_id().into(),
        key: DeviceKey::new(keys.to_bytes()),
        retired: false,
        history: None,
    };
    let (mut machine, mut disk, _) = start_shared(
        MemoryDisk::default(),
        &device,
        &session,
        ChatPrefs::default(),
        30,
    )
    .unwrap();
    let path = temp.0.join("central-test.chat");
    let state = path.join(social::disk::STATE_FILE);
    std::fs::create_dir(&path).unwrap();
    std::fs::write(&state, b"truncated").unwrap();
    let mut repairs = Repairs::default();
    assert!(matches!(
        repairs.merge_local(&mut machine, &device, path.clone(), &mut disk),
        Err(Error::Authentication)
    ));
    device.history = Some(HistorySnapshot {
        generation: 1,
        files: vec![],
    });
    assert!(matches!(
        repairs.merge_local(&mut machine, &device, path.clone(), &mut disk),
        Err(Error::Authentication)
    ));
    device
        .history
        .as_mut()
        .unwrap()
        .files
        .push(baylee_account::chat::HistoryFile {
            name: social::disk::STATE_FILE.into(),
            chunks: vec![],
        });
    repairs
        .merge_local(&mut machine, &device, path.clone(), &mut disk)
        .unwrap();
    assert!(matches!(
        block_on(repairs.publish(&path, &device, disk.clone(), async |_| Err(Error::Busy))),
        Err(Error::Busy)
    ));
    assert_eq!(std::fs::read(&state).unwrap(), b"truncated");
    assert_eq!(std::fs::read_dir(&temp.0).unwrap().count(), 1);

    // A login after a successful recovery must not produce another backup.
    for _ in 0..2 {
        let mut repairs = Repairs::default();
        repairs
            .merge_local(&mut machine, &device, path.clone(), &mut disk)
            .unwrap();
        block_on(repairs.publish(&path, &device, disk.clone(), async |_| Ok(()))).unwrap();
        assert_eq!(snapshot(&path).unwrap(), disk.files);
        assert_eq!(std::fs::read_dir(&temp.0).unwrap().count(), 2);
    }
    let backup = std::fs::read_dir(&temp.0)
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| p != &path)
        .unwrap();
    assert_eq!(
        std::fs::read(backup.join(social::disk::STATE_FILE)).unwrap(),
        b"truncated"
    );
    let history = path.join(social::disk::HISTORY_DIR);
    std::fs::create_dir_all(&history).unwrap();
    std::fs::write(history.join("0000000000000000.log"), b"orphaned").unwrap();
    std::fs::remove_file(&state).unwrap();
    assert!(matches!(snapshot(&path), Err(Error::Format)));
    let mut repairs = Repairs::default();
    repairs
        .merge_local(&mut machine, &device, path.clone(), &mut disk)
        .unwrap();
    block_on(repairs.publish(&path, &device, disk.clone(), async |_| Ok(()))).unwrap();
    assert_eq!(snapshot(&path).unwrap(), disk.files);
    assert_eq!(std::fs::read_dir(&temp.0).unwrap().count(), 3);
}

/// One installation of an account: what a start makes of the account's copy
/// and this device's folder, and what it uploads.
struct Installation {
    folder: PathBuf,
    device: ChatDevice,
}

impl Installation {
    fn new(root: &Path, name: &str, device: &ChatDevice) -> Self {
        Self {
            folder: root.join(name),
            device: device.clone(),
        }
    }

    /// As `restore::start` does it. The account's document takes the upload
    /// as `upload_chat_history` checks it.
    fn start(&self, account: Option<MemoryDisk>) -> (Social, MemoryDisk) {
        let mut device = self.device.clone();
        device.history = account.as_ref().map(manifest);
        let prefs = ChatPrefs {
            history_days: 365,
            ..ChatPrefs::default()
        };
        let base = account.unwrap_or_default();
        let (mut machine, mut disk, _) =
            start_shared(base, &device, &session(), prefs, 30).unwrap();
        let mut repairs = Repairs::default();
        repairs
            .merge_local(&mut machine, &device, self.folder.clone(), &mut disk)
            .unwrap();
        for effect in machine.restore(&disk, crate::social::now_ms(), &mut OsEntropy) {
            social::disk::apply(&effect, &mut disk).unwrap().unwrap();
        }
        validate_size(&disk).unwrap();
        let mut taken = MemoryDisk::default();
        block_on(repairs.publish(&self.folder, &device, disk, async |files| {
            taken.files = files;
            manifest(&taken).validate().map_err(|_| Error::Format)
        }))
        .expect("the account takes it");
        (machine, taken)
    }
}

fn manifest(disk: &MemoryDisk) -> HistorySnapshot {
    HistorySnapshot {
        generation: 1,
        files: disk
            .files
            .keys()
            .map(|name| baylee_account::chat::HistoryFile {
                name: name.clone(),
                chunks: Vec::new(),
            })
            .collect(),
    }
}

/// A complete chat folder with one line each in `convs`, at the time beside
/// it.
fn folder_of(keys: &DeviceSecrets, convs: &[(String, u64)]) -> MemoryDisk {
    use social::history;
    let mut disk = MemoryDisk::default();
    let index: Vec<_> = convs
        .iter()
        .map(|(id, _)| serde_json::json!({ "id": id, "title": "Chat" }))
        .collect();
    let state = serde_json::json!({
        "v": 1, "device_id": keys.device_id(), "registered": true, "convs": index,
    });
    let state = at_rest_seal(
        keys.vault_key(),
        RestKind::State,
        social::disk::STATE_FILE,
        &serde_json::to_vec(&state).unwrap(),
        &mut OsEntropy,
    );
    disk.write(social::disk::STATE_FILE, &state.unwrap())
        .unwrap();
    for (n, (id, at)) in convs.iter().enumerate() {
        let id = id.parse().unwrap();
        let record = history::Record {
            id: format!("0194adcc-0000-7000-8000-{n:012x}"),
            at: *at,
            from: baylee_protocol::social::Person {
                tag: "0012".into(),
                handle: "Bob#0012".into(),
                guest: false,
            },
            mine: false,
            body: social::Body {
                text: format!("line {n}"),
                ..social::Body::default()
            },
            evidence: None,
            unchecked: false,
        };
        let line = history::seal_record(keys.vault_key(), &id, &record, &mut OsEntropy).unwrap();
        disk.append(&history::file_path(keys.vault_key(), &id), &line)
            .unwrap();
    }
    disk
}

fn readable(machine: &Social) -> usize {
    let said = |c: &&social::Conversation| !c.lines.is_empty();
    machine.conversations().iter().filter(said).count()
}

/// The account's document takes 1024 logs, and a client that finds more
/// opens no chat. Past [`social::ARCHIVE_KEEPS`] the older tables stay on
/// this device; nothing is deleted anywhere for it.
#[test]
fn more_conversations_than_the_account_takes_stay_on_the_device_and_open_again() {
    let temp = Temp::new();
    let keys = DeviceSecrets::generate(&mut OsEntropy);
    let device = ChatDevice {
        gateway: session().gateway,
        tag: session().tag,
        installation: uuid::Uuid::now_v7().to_string(),
        device: keys.device_id().into(),
        key: DeviceKey::new(keys.to_bytes()),
        retired: false,
        history: None,
    };
    let now = crate::social::now_ms();
    let (day, minute) = (86_400_000, 60_000);
    // The private chats are the oldest of all.
    let mut convs: Vec<(String, u64)> = (0..40)
        .map(|n| (format!("dm:0{n:03x}:af03"), now - 200 * day + n * minute))
        .chain((0..5).map(|n| {
            let group = format!("grp:0194adcc-0000-7000-8000-{n:012x}");
            (group, now - 150 * day)
        }))
        .collect();
    let games: Vec<String> = (0..1055_u64)
        .map(|n| format!("tbl:0194adcd-0000-7000-8000-{n:012x}"))
        .collect();
    let when = |n: usize| now - 100 * day + n as u64 * minute;
    convs.extend(
        games
            .iter()
            .enumerate()
            .map(|(n, id)| (id.clone(), when(n))),
    );
    assert_eq!(convs.len(), 1100);

    let first = Installation::new(&temp.0, "first.chat", &device);
    persist(&first.folder, &folder_of(&keys, &convs)).unwrap();
    let (machine, account) = first.start(None);
    assert_eq!(readable(&machine), 1100);
    assert!(machine.older_tables_stay_here());
    assert_eq!(account.files.len(), 1 + social::ARCHIVE_KEEPS);

    // The next start opens the chat again, with every one of them.
    let (machine, account) = first.start(Some(account));
    assert_eq!(readable(&machine), 1100);
    assert_eq!(snapshot(&first.folder).unwrap().len(), 1 + 1100);

    // Another device reads what went up: every private chat and group, and
    // the newest tables.
    let second = Installation::new(&temp.0, "second.chat", &device);
    let (machine, account) = second.start(Some(account));
    assert_eq!(readable(&machine), social::ARCHIVE_KEEPS);
    let there = |id: &str| {
        let id = id.parse().unwrap();
        machine
            .conversation(&id)
            .is_some_and(|c| !c.lines.is_empty())
    };
    assert!(convs[..45].iter().all(|(id, _)| there(id)));
    assert!(there(&games[1054]) && there(&games[100]) && !there(&games[99]));

    // What it uploaded lacks the rest; the first device keeps them.
    let (machine, _) = first.start(Some(account));
    assert_eq!(readable(&machine), 1100, "missing there is not deleted");
}

#[cfg(unix)]
#[test]
fn a_dangling_state_symlink_is_not_a_missing_cache() {
    let temp = Temp::new();
    std::os::unix::fs::symlink(temp.0.join("absent"), temp.0.join(social::disk::STATE_FILE))
        .unwrap();
    assert!(matches!(local_snapshot(&temp.0), Err(Error::Io)));
}

#[test]
fn first_import_retains_verified_peer_keys_and_never_overlays_a_remote_root() {
    let temp = Temp::new();
    let session = session();
    let keys = DeviceSecrets::generate(&mut OsEntropy);
    let peer = DeviceSecrets::generate(&mut OsEntropy);
    let mut device = ChatDevice {
        gateway: session.gateway.clone(),
        tag: session.tag.clone(),
        installation: uuid::Uuid::now_v7().to_string(),
        device: keys.device_id().into(),
        key: DeviceKey::new(keys.to_bytes()),
        retired: false,
        history: None,
    };
    let state = serde_json::json!({
        "v":1,"device_id":keys.device_id(),"registered":true,"convs":[],
        "keys":{"accounts":{"0012":{
            "handle":"Bob#0012","first_seen":1,
            "devices":[{"id":peer.device_id(),"ik":peer.ik(),"dk":peer.dk(),"label":"old verified device","added_at":1}],
            "verified_iks":[peer.ik()],"requires_confirmation":false
        }}}
    });
    let ciphertext = at_rest_seal(
        keys.vault_key(),
        RestKind::State,
        social::disk::STATE_FILE,
        &serde_json::to_vec(&state).unwrap(),
        &mut OsEntropy,
    )
    .unwrap();
    let path = temp.0.join(social::disk::STATE_FILE);
    std::fs::write(&path, &ciphertext).unwrap();
    let base = local_initial(&device, [temp.0.clone()]).unwrap().unwrap();
    let (machine, _, _) = start_shared(base, &device, &session, ChatPrefs::default(), 30).unwrap();
    let peer_keys = machine.contact_keys("0012").unwrap();
    assert!(
        peer_keys.verified(),
        "migration must not turn an existing verified peer back into TOFU"
    );
    assert_eq!(peer_keys.public_keys(), vec![(peer.ik(), peer.dk())]);
    assert_eq!(std::fs::read(&path).unwrap(), ciphertext);

    let original = device.key.clone();
    device.key = DeviceKey::new(peer.to_bytes());
    assert!(matches!(
        local_initial(&device, [temp.0.clone()]),
        Err(Error::Authentication)
    ));
    device.key = original;
    std::fs::write(&path, b"damaged authenticated state").unwrap();
    assert!(matches!(
        local_initial(&device, [temp.0.clone()]),
        Err(Error::Authentication)
    ));
    device.history = Some(HistorySnapshot {
        generation: 1,
        files: vec![],
    });
    assert!(
        local_initial(&device, [temp.0.clone()]).unwrap().is_none(),
        "an existing Central root prohibits any local state overlay"
    );
    assert!(
        matches!(
            start_shared(
                MemoryDisk::default(),
                &device,
                &session,
                ChatPrefs::default(),
                30
            ),
            Err(Error::Format)
        ),
        "a published archive without its state must not silently reset peer trust"
    );
}

#[test]
fn session_handoff_waits_for_the_actual_guard_release_and_is_bounded_and_cancellable() {
    let temp = Temp::new();
    let scope = Scope::new("af03", "https://gateway.example").unwrap();
    let first = ContextGuard::open(&temp.0, scope.clone()).unwrap();
    let cancelled = AtomicBool::new(false);
    assert!(matches!(
        wait_for_context(&temp.0, scope.clone(), &cancelled, Duration::ZERO),
        Err(Error::Busy)
    ));
    cancelled.store(true, Ordering::Release);
    assert!(wait_for_context(&temp.0, scope.clone(), &cancelled, Duration::from_secs(1)).is_err());
    let root = temp.0.clone();
    let (ready, started) = mpsc::channel();
    let (done, finished) = mpsc::channel();
    let worker = std::thread::spawn(move || {
        ready.send(()).unwrap();
        let result = wait_for_context(
            &root,
            scope,
            &AtomicBool::new(false),
            Duration::from_secs(5),
        );
        let _ = done.send(result);
    });
    started.recv().unwrap();
    // The previous process still owns the OS lock: the new operation must not
    // finish or apply any state until the previous session releases it.
    let early = finished.recv_timeout(Duration::from_millis(150));
    let waiting = matches!(early, Err(mpsc::RecvTimeoutError::Timeout));
    drop(first);
    worker.join().unwrap();
    let second = early.unwrap_or_else(|_| finished.recv().unwrap());
    assert!(waiting);
    drop(second.unwrap());
}

/// Messages that only the damaged folder had name no file after this start.
/// The files they may have named wait for as long as it lies there.
#[test]
fn a_chat_file_outlives_the_damage_to_its_history() {
    use social::{
        disk::files::Shelf,
        media::{Description, Kind, Sealed, api},
    };
    use std::{collections::BTreeSet, time::SystemTime};
    let temp = Temp::new();
    let keys = DeviceSecrets::generate(&mut OsEntropy);
    let device = ChatDevice {
        gateway: session().gateway,
        tag: session().tag,
        installation: uuid::Uuid::now_v7().to_string(),
        device: keys.device_id().into(),
        key: DeviceKey::new(keys.to_bytes()),
        retired: false,
        history: None,
    };
    let here = Installation::new(&temp.0, "central-test.chat", &device);
    let (machine, account) = here.start(None);
    let state = here.folder.join(social::disk::STATE_FILE);
    std::fs::write(state, b"truncated").unwrap();

    let about = Description {
        what: Kind::Picture,
        width: 4,
        height: 3,
        ms: 0,
        frames: 1,
        preview: vec![0; 36],
    };
    let sealed = Sealed::new(about, b"picture").unwrap();
    let id = uuid::Uuid::now_v7().into_bytes();
    let file = sealed.stored(api::Stored { id, expires: 1 }).unwrap();
    let name = machine.file_names().name(&file.file_id());
    let held = |aside: bool| {
        let shelf = Shelf::open(&temp.0, 1 << 20, 0, Box::new(|_| None)).unwrap();
        let shelf = std::sync::Arc::new(shelf);
        if !aside {
            assert!(shelf.put(name, &vec![7; 70_000]));
        }
        shelf.hold_to(
            &BTreeSet::new(),
            shelf.clock(),
            Duration::from_hours(30 * 24),
        );
        shelf.has(name)
    };
    assert!(held(false));
    let left = temp.0.join(format!("files-1/{name}.left"));
    let long_ago = || {
        let file = std::fs::File::options().write(true).open(&left).unwrap();
        file.set_modified(SystemTime::UNIX_EPOCH).unwrap();
    };
    here.start(Some(account));
    long_ago();
    assert!(held(true), "the damaged folder may name it");
    for entry in std::fs::read_dir(&temp.0).unwrap().flatten() {
        if entry.file_name().to_string_lossy().contains("damaged") {
            std::fs::remove_dir_all(entry.path()).unwrap();
        }
    }
    long_ago();
    assert!(!held(true));
}
