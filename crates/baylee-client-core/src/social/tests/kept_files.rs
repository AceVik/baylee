//! Which chat files an account still names, and which were removed with their
//! messages. Only the second go from a device at once, so a message that could
//! not be read must never be among them.

use std::collections::BTreeSet;

use baylee_protocol::social::{Conv, Person};
use baylee_seal::{DeviceSecrets, RestKind, at_rest_seal, testkit::Seeded};

use super::archive::{NOW, persist, start};
use crate::social::{
    Body, ChatDisk as _, ComposerKey, ConvId, Intent, MemoryDisk, Social,
    convs::LINES_KEPT,
    disk, history,
    media::{Description, FileId, Kind, Sealed, api},
};

const DM: &str = "dm:0012:af03";
const TABLE: &str = "tbl:0194adcc-0000-7000-8000-000000000001";
const DAY: u64 = 86_400_000;

/// Message `n` of Bob's, with a picture of its own.
fn message(n: u32, at: u64) -> (history::Record, FileId) {
    let about = Description {
        what: Kind::Picture,
        width: 4,
        height: 3,
        ms: 0,
        frames: 1,
        preview: vec![0; 36],
    };
    let mut id = [0x80; 16];
    id[6] = 0x70;
    id[12..].copy_from_slice(&n.to_be_bytes());
    let sealed = Sealed::new(about, &n.to_be_bytes()).unwrap();
    let file = sealed.stored(api::Stored { id, expires: 1 }).unwrap();
    let name = file.file_id();
    let record = history::Record {
        id: format!("0194adcc-0000-7000-8000-{n:012x}"),
        at,
        from: Person {
            tag: "0012".into(),
            handle: "Bob#0012".into(),
            guest: false,
        },
        mine: false,
        body: Body {
            attachment: file.body("Picture", "").unwrap().attachment,
            ..Body::default()
        },
        evidence: None,
        unchecked: false,
    };
    (record, name)
}

/// What a device kept of `conv`: its state and one log of `records`.
fn kept(
    device: &DeviceSecrets,
    conv: &str,
    records: &[history::Record],
    rng: &mut Seeded,
) -> MemoryDisk {
    let key = device.vault_key();
    let mut disk = MemoryDisk::default();
    let state = serde_json::json!({"v": 1, "device_id": device.device_id(),
        "convs": [{"id": conv, "title": "Bob"}]});
    let state = serde_json::to_vec(&state).unwrap();
    let state = at_rest_seal(key, RestKind::State, disk::STATE_FILE, &state, rng).unwrap();
    disk.write(disk::STATE_FILE, &state).unwrap();
    let id: Conv = conv.parse().unwrap();
    for record in records {
        let record = history::seal_record(key, &id, record, rng).unwrap();
        disk.append(&history::file_path(key, &id), &record).unwrap();
    }
    disk
}

/// A start from `disk` at `now`, with so many days of history.
fn restored(
    device: &DeviceSecrets,
    disk: &mut MemoryDisk,
    (days, now): (u16, u64),
    rng: &mut Seeded,
) -> Social {
    use crate::social::{ChatPrefs, Me, vault};
    let me = Me {
        tag: "af03".into(),
        handle: "Alice#af03".into(),
        guest: false,
        gateway: "https://gw.test".into(),
    };
    let prefs = ChatPrefs {
        history_days: days,
        ..ChatPrefs::default()
    };
    let secrets = vault::encode_secrets(device).to_string();
    let stored = disk.read(disk::STATE_FILE);
    let (mut social, effects) = Social::start(me, stored, Some(secrets), prefs, now, rng);
    persist(&effects, disk);
    let effects = social.restore(&disk.clone(), now, rng);
    persist(&effects, disk);
    social
}

/// The list shows the last of a long conversation. The others are in the
/// history all the same, and come back when it is read from elsewhere.
#[test]
fn a_message_too_old_for_the_list_keeps_its_file() {
    let mut rng = Seeded::new(7);
    let device = DeviceSecrets::generate(&mut rng);
    let many = u32::try_from(LINES_KEPT).unwrap() + 20;
    let (records, files): (Vec<_>, BTreeSet<_>) =
        (0..many).map(|n| message(n, 1000 + u64::from(n))).unzip();
    let mut disk = kept(&device, DM, &records, &mut rng);

    let mut social = restored(&device, &mut disk, (30, NOW), &mut rng);
    let conv: ConvId = DM.parse().unwrap();
    assert_eq!(social.conversation(&conv).unwrap().lines.len(), LINES_KEPT);
    assert_eq!(social.files(), files);

    // Cleared from the window, they are back at the next start.
    social.act(Intent::OpenConv(conv.clone()), NOW, &mut rng);
    social.composer_mut().typed("/clear");
    social.key(ComposerKey::Enter, NOW, &mut rng);
    assert!(social.conversation(&conv).unwrap().lines.len() < 2);
    assert_eq!(social.files(), files);

    // And merged into a device that has none of them.
    let (mut other, mut empty) = start(&device, 30, &mut rng);
    let effects = other.restore_archive(&device, &disk, &empty, NOW, &mut rng);
    persist(&effects.unwrap(), &mut empty);
    assert_eq!(other.files(), files);
}

#[test]
fn a_shorter_history_names_fewer_files() {
    let mut rng = Seeded::new(8);
    let device = DeviceSecrets::generate(&mut rng);
    let now = 100 * DAY;
    let (old, goes) = message(1, now - 20 * DAY);
    let (new, stays) = message(2, now - DAY);
    let mut disk = kept(&device, DM, &[old, new], &mut rng);
    let social = restored(&device, &mut disk, (30, now), &mut rng);
    assert_eq!(social.files().len(), 2);
    assert!(social.lost_files().is_empty());
    // The same from this device's own log and from the account's archive.
    let archive = disk.clone();
    let social = restored(&device, &mut disk, (7, now), &mut rng);
    assert_eq!(social.files(), BTreeSet::from([stays]));
    assert_eq!(social.lost_files(), BTreeSet::from([goes]));
    let (mut other, empty) = start(&device, 7, &mut rng);
    let merged = other.restore_archive(&device, &archive, &empty, now, &mut rng);
    assert!(merged.is_ok());
    assert_eq!(other.files(), BTreeSet::from([stays]));
    assert_eq!(other.lost_files(), BTreeSet::from([goes]));

    let social = restored(&device, &mut disk, (0, now), &mut rng);
    assert!(social.files().is_empty());
    assert_eq!(social.lost_files(), BTreeSet::from([stays]));
}

/// The player shortens the history or turns it off: what is listed stays, and
/// its files with it, until the next start prunes both.
#[test]
fn a_shorter_history_takes_nothing_before_its_messages() {
    let mut rng = Seeded::new(10);
    let device = DeviceSecrets::generate(&mut rng);
    let now = 100 * DAY;
    let (record, file) = message(1, now - 20 * DAY);
    let mut disk = kept(&device, DM, &[record], &mut rng);
    let mut social = restored(&device, &mut disk, (30, now), &mut rng);
    for history_days in [7, 0] {
        let prefs = crate::social::ChatPrefs {
            history_days,
            ..social.prefs().clone()
        };
        social.act(Intent::SetPrefs(prefs), now, &mut rng);
        assert_eq!(social.files(), BTreeSet::from([file]));
        assert_eq!((social.files_lost(), social.lost_files().len()), (0, 0));
    }
}

/// A damaged line, and one whose attachment only a later version knows: their
/// files are not named, and nobody removed them.
#[test]
fn what_cannot_be_read_is_not_called_lost() {
    let mut rng = Seeded::new(11);
    let device = DeviceSecrets::generate(&mut rng);
    let (first, stays) = message(1, NOW - 3);
    let mut disk = kept(&device, DM, &[first], &mut rng);
    let key = device.vault_key();
    let id: Conv = DM.parse().unwrap();
    let path = history::file_path(key, &id);
    let (second, _) = message(2, NOW - 2);
    let mut damaged = history::seal_record(key, &id, &second, &mut rng).unwrap();
    *damaged.last_mut().unwrap() ^= 1;
    disk.append(&path, &damaged).unwrap();
    let (third, _) = message(3, NOW - 1);
    let mut later = serde_json::to_value(&third).unwrap();
    later["body"]["attachment"]["kind"] = "hologram".into();
    let later = serde_json::to_vec(&later).unwrap();
    let name = history::file_name(key, &id);
    let later = at_rest_seal(key, RestKind::History, &name, &later, &mut rng).unwrap();
    disk.append(&path, &disk::frame(&later)).unwrap();

    let social = restored(&device, &mut disk, (30, NOW), &mut rng);
    assert_eq!(social.conversation(&id).unwrap().lines.len(), 2);
    assert_eq!(social.files(), BTreeSet::from([stays]));
    assert!(social.lost_files().is_empty());
}

#[test]
fn a_deleted_chat_names_no_files_and_says_that_some_were_lost() {
    let mut rng = Seeded::new(9);
    let device = DeviceSecrets::generate(&mut rng);
    let (record, file) = message(1, NOW - 1);
    let mut disk = kept(&device, TABLE, &[record], &mut rng);
    let mut social = restored(&device, &mut disk, (30, NOW), &mut rng);
    assert_eq!(social.files().len(), 1);
    let before = social.files_lost();
    social.act(Intent::ForgetTables(None), NOW, &mut rng);
    assert!(social.files().is_empty());
    assert!(social.files_lost() > before);
    assert_eq!(social.lost_files(), BTreeSet::from([file]));
}

/// A chat that went on after it was deleted.
#[test]
fn what_was_deleted_of_a_long_chat_names_no_file() {
    use crate::social::Conversation;
    let id: ConvId = DM.parse().unwrap();
    let mut conv = Conversation::new(id.clone(), "Bob".into());
    let many = u32::try_from(LINES_KEPT).unwrap() + 20;
    for n in 0..many {
        conv.insert(message(n, 1000 + u64::from(n)).0.line(&id, "af03"));
    }
    assert_eq!(conv.files().count(), LINES_KEPT + 20);
    conv.drop_until(1009);
    assert_eq!(conv.files().count(), LINES_KEPT + 10);
    conv.drop_until(1000 + u64::from(many) - 2);
    assert_eq!(conv.files().count(), 1);
}
