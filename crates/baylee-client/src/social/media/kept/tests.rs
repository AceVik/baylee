//! A file comes from the disk before anybody is asked for it, and stays there
//! for exactly as long as its message.

use super::super::{Files, LATER, LineKey, Opened, line, worker::Done};
use super::*;
use crate::{lobby::central::Handle, social::OsEntropy};
use baylee_client_core::social::{
    ChatPrefs, ConvId, Intent, Me, Social,
    media::{Description, Failure, Kind, Sealed, api, voice},
};
use baylee_protocol::social::Person;
use bevy::prelude::{Assets, Image};
use std::{fs, time::Instant};

const MOST: u64 = 500_000_000;

/// A folder of an account, removed when the test is over.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        let name = format!("baylee-kept-{}", uuid::Uuid::now_v7());
        let dir = std::env::temp_dir().join(name);
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn files(&self) -> Vec<PathBuf> {
        let dir = fs::read_dir(self.0.join("files-1"));
        let mut files: Vec<_> = dir.into_iter().flatten().flatten().collect();
        files.sort_by_key(fs::DirEntry::file_name);
        files.into_iter().map(|entry| entry.path()).collect()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Waits for what is done beside the window.
fn until(what: &str, mut done: impl FnMut() -> bool) {
    let start = Instant::now();
    while !done() {
        assert!(start.elapsed() < Duration::from_secs(20), "{what}");
        std::thread::sleep(Duration::from_millis(2));
    }
}

fn account() -> Social {
    let me = Me {
        tag: "0001".into(),
        handle: "Me#0001".into(),
        guest: false,
        gateway: String::new(),
    };
    let prefs = ChatPrefs::default();
    Social::start(me, None, None, prefs, 1_000, &mut OsEntropy).0
}

/// `m` as the next start has it, after its player turned the history off.
fn without_history(m: &Social) -> Social {
    let prefs = ChatPrefs {
        history_days: 0,
        ..m.prefs().clone()
    };
    let mut off = account();
    off.act(Intent::SetPrefs(prefs), 3_000, &mut OsEntropy);
    off
}

fn table() -> ConvId {
    "tbl:0194adcc-0000-7000-8000-000000000001".parse().unwrap()
}

fn conv() -> ConvId {
    ConvId::dm("0001", "0002").unwrap()
}

/// A message with a file of `len` bytes, and that file as it is sent. A short
/// recording is what this process reads without a second one.
fn message(m: &mut Social, what: Kind, len: usize) -> (LineKey, Media, Vec<u8>) {
    message_in(m, conv(), what, len)
}

fn message_in(m: &mut Social, conv: ConvId, what: Kind, len: usize) -> (LineKey, Media, Vec<u8>) {
    let (about, bytes) = if what == Kind::Voice {
        voice::encode(&vec![0; len]).unwrap()
    } else {
        let about = Description {
            what,
            width: 640,
            height: 360,
            ms: if what == Kind::Video { 1_000 } else { 0 },
            frames: if what == Kind::Video { 30 } else { 1 },
            preview: vec![0; 36],
        };
        (about, vec![7; len])
    };
    let sealed = Sealed::new(about, &bytes).unwrap();
    let id = uuid::Uuid::now_v7().into_bytes();
    let media = sealed.stored(api::Stored { id, expires: 1 }).unwrap();
    let key = LineKey {
        conv,
        id: uuid::Uuid::now_v7().to_string(),
    };
    let from = Person {
        tag: "0002".into(),
        handle: "Friend#0002".into(),
        guest: false,
    };
    let body = media.clone().body("File", "").unwrap();
    m.file_seeded_body(&key.conv, &from, &body, 2_000, &key.id);
    assert!(line(m, &key).is_some());
    (key, media, sealed.bytes)
}

/// An account with one message, which has a picture.
pub(in crate::social::media) fn a_message() -> (Social, LineKey) {
    let mut m = account();
    let (key, ..) = message(&mut m, Kind::Picture, 1);
    (m, key)
}

/// The window's side of one account, with its folder open.
fn files(m: &Social, folder: &Folder) -> Files {
    let mut files = Files {
        asked: true,
        ready: true,
        ..Files::default()
    };
    files.kept.open(folder.0.clone(), m.file_names(), MOST);
    files.kept.on = true;
    until("the folder opens", || files.kept.size().is_some());
    files
}

fn read(files: &mut Files, account: &Handle, m: &Social, key: &LineKey, online: bool) -> bool {
    let (file, _) = line(m, key).unwrap();
    let name = files.kept.name(&file.file_id());
    files.read(account, key, (file, name), online)
}

/// Keeps `sealed` as what was sent from here is kept.
fn put(files: &Files, media: &Media, sealed: &[u8]) {
    files.kept.put(&media.file_id(), &Arc::new(sealed.to_vec()));
    let name = files.kept.name(&media.file_id());
    until("it is kept", || files.kept.here(name).is_some());
}

#[test]
fn a_kept_file_opens_after_a_restart_while_nobody_can_be_asked() {
    let folder = Folder::new();
    let mut m = account();
    let (key, media, sealed) = message(&mut m, Kind::Voice, 48_000);
    let first = files(&m, &folder);
    put(&first, &media, &sealed);
    drop(first);
    assert_eq!(fs::read(&folder.files()[0]).unwrap(), sealed);

    let (account, jobs) = Handle::queued_for_test();
    let mut images = Assets::<Image>::default();
    let mut files = files(&m, &folder);
    // Baylee Central does not answer, and its files were never offered.
    files.ready = false;
    until("it opens", || {
        read(&mut files, &account, &m, &key, false);
        files.poll_reads(&m, &mut images);
        files.history.contains_key(&key)
    });
    let opened = &files.history[&key];
    assert!(opened.samples.as_ref().is_some_and(|s| !s.is_empty()));
    assert!(jobs.try_recv().is_err(), "the network was asked");
}

#[test]
fn a_damaged_file_is_fetched_again() {
    let folder = Folder::new();
    let mut m = account();
    let (key, media, sealed) = message(&mut m, Kind::Voice, 48_000);
    let mut files = files(&m, &folder);
    put(&files, &media, &sealed);
    let mut broken = sealed;
    broken[40_000] ^= 1;
    fs::write(&folder.files()[0], broken).unwrap();

    let (account, jobs) = Handle::queued_for_test();
    let mut images = Assets::<Image>::default();
    until("it is asked for", || {
        read(&mut files, &account, &m, &key, true);
        files.poll_reads(&m, &mut images);
        jobs.try_recv().is_ok()
    });
    assert!(folder.files().is_empty());
    assert!(files.history.is_empty());
}

#[test]
fn nothing_is_fetched_before_it_is_known_what_is_here() {
    let mut m = account();
    let (key, _, _) = message(&mut m, Kind::Voice, 48_000);
    let (account, jobs) = Handle::queued_for_test();
    let mut files = Files {
        ready: true,
        ..Files::default()
    };
    let (asks, _asked) = channel();
    files.kept.desk = Some(Desk {
        asks,
        namer: m.file_names(),
        most: Arc::default(),
        shelf: Arc::default(),
        tried: Arc::default(),
    });
    assert!(!read(&mut files, &account, &m, &key, true));
    assert!(jobs.try_recv().is_err());
    // Another client has the folder: this one asks Baylee Central.
    let desk = files.kept.desk.as_ref().unwrap();
    desk.tried.store(true, Ordering::Release);
    until("it is asked for", || {
        read(&mut files, &account, &m, &key, true);
        jobs.try_recv().is_ok()
    });
}

#[test]
fn another_client_with_the_folder_keeps_this_one_waiting_and_no_longer() {
    let folder = Folder::new();
    let m = account();
    let first = files(&m, &folder);
    let mut second = Files::default();
    second.kept.open(folder.0.clone(), m.file_names(), MOST);
    until("it is settled", || second.kept.settled());
    assert!(second.kept.size().is_none());
    drop(first);
    until("it has the folder", || second.kept.size().is_some());
}

#[test]
fn a_file_goes_with_its_message_and_others_stay() {
    let folder = Folder::new();
    let mut m = account();
    let (_, stays, sealed) = message(&mut m, Kind::Voice, 48_000);
    let (_, goes, gone) = message_in(&mut m, table(), Kind::Voice, 48_000);
    let mut files = files(&m, &folder);
    put(&files, &stays, &sealed);
    put(&files, &goes, &gone);
    files.tidy(&m, false);
    assert_eq!(files.swept, Some(0));
    m.act(Intent::ForgetTables(None), 3_000, &mut OsEntropy);
    files.tidy(&m, false);
    until("the other goes", || folder.files().len() == 1);
    let name = files.kept.name(&stays.file_id());
    assert!(files.kept.here(name).is_some());
    // Once: nothing was removed since.
    assert_eq!(files.swept, Some(m.files_lost()));
}

/// Its message was removed before the folder was open.
#[test]
fn a_file_goes_also_when_its_message_went_first() {
    let folder = Folder::new();
    let mut m = account();
    let (_, goes, gone) = message_in(&mut m, table(), Kind::Voice, 48_000);
    let mut files = files(&m, &folder);
    put(&files, &goes, &gone);
    m.act(Intent::ForgetTables(None), 3_000, &mut OsEntropy);
    files.tidy(&m, false);
    until("it goes", || folder.files().is_empty());
}

/// The history was not read whole, as after damage: Baylee Central may not
/// have the file any more.
#[test]
fn a_file_no_message_names_is_set_aside_and_not_removed() {
    let folder = Folder::new();
    let mut whole = account();
    let (key, media, sealed) = message(&mut whole, Kind::Voice, 48_000);
    // The same account, as it is without that message.
    let less = account();
    let mut first = files(&whole, &folder);
    first.kept.put(&media.file_id(), &Arc::new(sealed));
    until("it is kept", || folder.files().len() == 1);
    let aside = |folder: &Folder| {
        let files = folder.files();
        files.len() == 1 && files[0].extension().is_some_and(|end| end == "left")
    };
    first.tidy(&less, false);
    until("it is set aside", || aside(&folder));
    // While the player is on the way to another length nothing is decided.
    drop(first);
    let mut second = files(&whole, &folder);
    second.kept.on = false;
    second.tidy(&without_history(&less), true);
    assert!(second.swept.is_none());
    drop(second);

    // The history is whole again.
    let mut third = files(&whole, &folder);
    third.tidy(&whole, false);
    until("it is back", || {
        folder.files().len() == 1 && !aside(&folder)
    });
    let (account, _jobs) = Handle::queued_for_test();
    assert!(read(&mut third, &account, &whole, &key, false));
}

/// What one account keeps is not the next one's.
#[test]
fn a_folder_closes_with_its_account() {
    let (folder, other) = (Folder::new(), Folder::new());
    let m = account();
    let mut files = files(&m, &folder);
    files.tidy(&m, false);
    files.leave_folder();
    assert!(!files.kept.begun() && files.swept.is_none());
    // Another client may have it now.
    let mut next = Files::default();
    next.kept.open(folder.0.clone(), m.file_names(), MOST);
    until("it is free", || next.kept.size().is_some());
    files.kept.open(other.0.clone(), m.file_names(), MOST);
    until("the next one opens", || files.kept.size().is_some());
}

#[test]
fn without_a_history_nothing_new_is_kept() {
    let folder = Folder::new();
    let mut m = account();
    let (_, media, _) = message(&mut m, Kind::Voice, 48_000);
    let mut files = files(&m, &folder);
    let name = files.kept.name(&media.file_id());
    files.tidy(&m, false);
    assert!(files.kept.place(name).is_some());
    let prefs = ChatPrefs {
        history_days: 0,
        ..m.prefs().clone()
    };
    m.act(Intent::SetPrefs(prefs), 3_000, &mut OsEntropy);
    files.tidy(&m, false);
    assert!(files.kept.place(name).is_none());
}

#[test]
fn a_large_video_lies_on_the_disk_and_not_in_memory() {
    let folder = Folder::new();
    let mut m = account();
    let large = LIGHT as usize + 1;
    let (key, media, sealed) = message(&mut m, Kind::Video, large);
    let mut files = files(&m, &folder);
    let opened = Opened {
        samples: None,
        at: 1,
        cipher: Cipher::of(sealed.clone(), None),
        tile: bevy::asset::Handle::default(),
    };
    assert_eq!(opened.cipher.cost(), sealed.len());
    files.history.insert(key.clone(), opened);
    files.tidy(&m, false);
    put(&files, &media, &sealed);
    files.tidy(&m, false);
    let cipher = files.history[&key].cipher.clone();
    assert_eq!(cipher.cost(), 0);
    assert_eq!(&*cipher.open(&media).unwrap(), &vec![7; large]);

    // Emptied meanwhile: it can be asked for again, and does not come back
    // by itself.
    files.once.insert(key.clone());
    files.empty();
    until("it goes", || !cipher.lasts());
    files.tidy(&m, false);
    assert!(!files.history.contains_key(&key) && !files.once.contains(&key));
    assert!(files.parked.contains(&key));
    assert!(cipher.open(&media).is_none());
}

#[test]
fn one_large_video_comes_at_a_time_and_a_picture_beside_it() {
    let mut m = account();
    let large = LIGHT as usize + 1;
    let (first, ..) = message(&mut m, Kind::Video, large);
    let (second, ..) = message(&mut m, Kind::Video, large);
    let (picture, ..) = message(&mut m, Kind::Picture, 1_000);
    let (account, jobs) = Handle::queued_for_test();
    let mut files = Files {
        ready: true,
        ..Files::default()
    };
    // Another test may have the places for a moment.
    until("the first comes", || {
        read(&mut files, &account, &m, &first, true)
    });
    assert!(!read(&mut files, &account, &m, &second, true));
    until("the picture comes", || {
        read(&mut files, &account, &m, &picture, true)
    });
    // Both end, and give their places back.
    files.reads.clear();
    while jobs.try_recv().is_ok() {}
    until("the second comes", || {
        read(&mut files, &account, &m, &second, true)
    });
}

#[test]
fn what_broke_off_is_asked_for_again_a_few_times() {
    let mut m = account();
    let (key, ..) = message(&mut m, Kind::Voice, 48_000);
    let (account, jobs) = Handle::queued_for_test();
    let mut files = Files {
        ready: true,
        ..Files::default()
    };
    for wait in LATER {
        files.failed.insert(key.clone(), Failure::Busy);
        let now = crate::social::now_ms();
        files.broke_off(&key, now);
        assert_eq!(files.later[&key].1, now + wait);
        // Not before its time.
        files.resume(&account, &m);
        assert!(files.failed.contains_key(&key) && files.reads.is_empty());
        files.later.get_mut(&key).unwrap().1 = now;
        until("it is asked for", || {
            files.resume(&account, &m);
            files.reads.remove(&key).is_some()
        });
        assert!(!files.failed.contains_key(&key));
        let _ = jobs.try_recv();
    }
    // Then the player is asked.
    files.broke_off(&key, 1_000);
    assert_eq!(files.later[&key].1, u64::MAX);
}

#[test]
fn the_names_of_a_forged_message_do_not_reach_the_true_file() {
    let folder = Folder::new();
    let mut m = account();
    let (_, media, sealed) = message(&mut m, Kind::Voice, 48_000);
    let (forged, ..) = message(&mut m, Kind::Voice, 48_000);
    let mut files = files(&m, &folder);
    put(&files, &media, &sealed);
    // Baylee Central has nothing under the other one's secret.
    let (file, _) = line(&m, &forged).unwrap();
    files.gone.insert(file.file_id());
    files.kept.forget(&file.file_id());
    files.kept.keep_to(MOST - 1);
    let name = files.kept.name(&media.file_id());
    assert!(!files.gone.contains(&media.file_id()));
    assert!(files.kept.here(name).is_some());
}

/// The line's own way from the disk, as the worker does it.
#[test]
fn an_opened_file_says_what_it_is() {
    let folder = Folder::new();
    let mut m = account();
    let (_, media, sealed) = message(&mut m, Kind::Voice, 48_000);
    let files = files(&m, &folder);
    put(&files, &media, &sealed);
    let spot = files.kept.here(files.kept.name(&media.file_id())).unwrap();
    let (account, _jobs) = Handle::queued_for_test();
    let mut flight = None;
    until("a place is free", || {
        flight = super::super::Flight::look(&account, media.clone(), spot.clone());
        flight.is_some()
    });
    let mut answer = None;
    until("it answers", || {
        answer = flight.as_ref().and_then(super::super::Flight::poll);
        answer.is_some()
    });
    assert!(matches!(answer, Some(Ok(Done::Heard(Cipher::Here(_), _)))));
}
