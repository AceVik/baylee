use super::*;
use crate::social::{
    disk::names::Namer,
    media::{Description, Kind, Media, Sealed},
};

const MIB: u64 = 1 << 20;
/// What a small picture takes, sealed.
const SMALL: u32 = 65_571;

/// An account's folder, removed when the test is over.
struct Account(PathBuf);

impl Account {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!("baylee-chatfiles-{}", uuid::Uuid::now_v7()));
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn open(&self, most: u64) -> Arc<Shelf> {
        self.open_on(most, 0, |_| None)
    }

    fn open_on(
        &self,
        most: u64,
        floor: u64,
        room: impl Fn(&Path) -> Option<u64> + Send + Sync + 'static,
    ) -> Arc<Shelf> {
        Arc::new(Shelf::open(&self.0, most, floor, Box::new(room)).unwrap())
    }

    fn path(&self, name: impl std::fmt::Display) -> PathBuf {
        self.0.join(FOLDER).join(name.to_string())
    }

    /// Everything in the account's folder, as paths from it.
    fn lies(&self) -> Vec<String> {
        fn walk(dir: &Path, root: &Path, out: &mut Vec<String>) {
            for entry in fs::read_dir(dir).unwrap().flatten() {
                if entry.file_type().unwrap().is_dir() {
                    walk(&entry.path(), root, out);
                } else {
                    let path = entry.path();
                    let path = path.strip_prefix(root).unwrap().to_str().unwrap();
                    out.push(path.replace('\\', "/"));
                }
            }
        }
        let mut out = Vec::new();
        walk(&self.0, &self.0, &mut out);
        out.retain(|path| path != "files-1.lock");
        out.sort();
        out
    }
}

impl Drop for Account {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn name(n: u8) -> FileName {
    FileName([n; 8])
}

/// A file of `len` bytes, different for every `n`.
fn bytes(n: u8, len: u32) -> Vec<u8> {
    (0..len)
        .map(|i| (i % 251).to_le_bytes()[0].wrapping_mul(7).wrapping_add(n))
        .collect()
}

fn picture(plain: &[u8]) -> (Media, Vec<u8>) {
    let about = Description {
        what: Kind::Picture,
        width: 4,
        height: 3,
        ms: 0,
        frames: 1,
        preview: vec![0; 36],
    };
    let sealed = Sealed::new(about, plain).unwrap();
    let file = sealed.stored(api::Stored {
        id: [1, 2, 3, 4, 5, 6, 0x70, 0, 0x80, 0, 0, 0, 0, 0, 0, 1],
        expires: 1,
    });
    (file.unwrap(), sealed.bytes)
}

#[test]
fn a_file_lies_there_as_it_came_and_says_nothing() {
    let account = Account::new();
    let shelf = account.open(MIB);
    let (file, sealed) = picture(b"a secret picture");
    let name = Namer::new(&[7; 32]).name(&file.file_id());
    assert!(!shelf.has(name) && shelf.read(name, SMALL).is_none());
    assert!(shelf.put(name, &sealed));
    assert!(shelf.has(name));
    assert_eq!(shelf.total(), u64::from(SMALL));
    assert!(shelf.write(name, SMALL).is_none(), "it is here");

    assert_eq!(account.lies(), [format!("files-1/{name}")]);
    assert_eq!(name.to_string().len(), 16);
    assert_eq!(fs::read(account.path(name)).unwrap(), sealed);
    let read = shelf.read(name, SMALL).unwrap();
    assert_eq!(&**file.open(&*read).unwrap(), b"a secret picture");
    // The next start finds it.
    drop(shelf);
    let shelf = account.open(MIB);
    assert_eq!(shelf.read(name, SMALL), Some(sealed));
    assert_eq!(shelf.total(), u64::from(SMALL));
}

#[test]
fn a_name_needs_the_accounts_key_and_all_of_the_reference() {
    let (file, _) = picture(b"one");
    // The same bytes under the same id, with a key of its own.
    let (forged, _) = picture(b"one");
    assert_eq!(file.id, forged.id);
    let namer = Namer::new(&[7; 32]);
    assert_eq!(namer.name(&file.file_id()), namer.name(&file.file_id()));
    assert_ne!(namer.name(&file.file_id()), namer.name(&forged.file_id()));
    let other = Namer::new(&[8; 32]);
    assert_ne!(namer.name(&file.file_id()), other.name(&file.file_id()));
    let shown = format!("{namer:?} {:?} {:?}", file.file_id(), name(0xAB));
    assert_eq!(shown, "Namer(..) FileId(..) FileName(..)");
}

#[cfg(unix)]
#[test]
fn only_the_player_may_read_it() {
    use std::os::unix::fs::PermissionsExt as _;
    let account = Account::new();
    let shelf = account.open(MIB);
    assert!(shelf.put(name(1), &bytes(1, SMALL)));
    let mode = |path: PathBuf| fs::metadata(path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(account.path(name(1))), 0o600);
    assert_eq!(mode(account.0.join(FOLDER)), 0o700);
}

#[test]
fn a_cut_or_longer_file_counts_as_not_there() {
    for len in [0, 1, SMALL - 1, SMALL + 1] {
        let account = Account::new();
        let shelf = account.open(MIB);
        assert!(shelf.put(name(1), &bytes(1, SMALL)));
        fs::write(account.path(name(1)), bytes(1, len)).unwrap();
        assert!(shelf.read(name(1), SMALL).is_none(), "{len}");
        assert!(!shelf.has(name(1)));
        assert_eq!(shelf.total(), 0);
        assert!(account.lies().is_empty(), "{len}");
        // It can come again.
        assert!(shelf.put(name(1), &bytes(1, SMALL)));
        assert_eq!(shelf.read(name(1), SMALL), Some(bytes(1, SMALL)));
    }
}

/// A file as large as a disk allows, a pipe or a link in the place of a chat
/// file must not fill the memory, wait or lead elsewhere.
#[cfg(unix)]
#[test]
fn what_is_no_file_of_ours_is_neither_read_nor_followed() {
    let account = Account::new();
    drop(account.open(MIB));
    let secret = account.0.join("elsewhere");
    fs::write(&secret, bytes(3, SMALL)).unwrap();
    std::os::unix::fs::symlink(&secret, account.path(name(1))).unwrap();
    let huge = File::create(account.path(name(2))).unwrap();
    huge.set_len(1 << 40).unwrap();
    fs::write(account.path("letter.txt"), b"not ours").unwrap();
    fs::write(account.path(format!("{}.PART", name(5))), b"not ours").unwrap();

    let shelf = account.open(MIB);
    assert_eq!(shelf.total(), 0);
    assert!(shelf.read(name(1), SMALL).is_none() && shelf.read(name(2), SMALL).is_none());
    assert_eq!(fs::read(&secret).unwrap(), bytes(3, SMALL));
    // Only what has a name of ours is removed.
    let others = format!("files-1/{}.PART", name(5));
    assert_eq!(account.lies(), ["elsewhere", &others, "files-1/letter.txt"]);

    // Put there while the folder is in use.
    assert!(shelf.put(name(4), &bytes(4, SMALL)));
    fs::remove_file(account.path(name(4))).unwrap();
    std::os::unix::fs::symlink(&secret, account.path(name(4))).unwrap();
    assert!(shelf.read(name(4), SMALL).is_none());
    std::os::unix::fs::symlink(&secret, account.path(format!("{}.part", name(6)))).unwrap();
    assert!(!shelf.put(name(6), &bytes(6, SMALL)));
    assert_eq!(fs::read(&secret).unwrap(), bytes(3, SMALL));
}

#[cfg(unix)]
#[test]
fn a_folder_that_is_a_link_is_not_used() {
    let account = Account::new();
    let other = Account::new();
    std::os::unix::fs::symlink(&other.0, account.0.join(FOLDER)).unwrap();
    assert!(Shelf::open(&account.0, MIB, 0, Box::new(|_| None)).is_err());
}

#[test]
fn what_came_of_a_file_stays_and_only_the_rest_is_written() {
    let account = Account::new();
    let shelf = account.open(MIB);
    let all = bytes(1, 300_000);
    let mut writer = shelf.write(name(1), 300_000).unwrap();
    writer.take(&all[..100_000]);
    // All of it counts while it is on its way, and nobody else writes it.
    assert_eq!(shelf.total(), 300_000);
    assert!(shelf.write(name(1), 300_000).is_none());
    drop(writer);
    assert_eq!(shelf.total(), 100_000);
    assert!(!shelf.has(name(1)) && shelf.read(name(1), 300_000).is_none());
    assert_eq!(account.lies(), [format!("files-1/{}.part", name(1))]);

    drop(shelf);
    let shelf = account.open(MIB);
    assert_eq!(shelf.total(), 100_000);
    // An attempt that ends earlier takes nothing away.
    let mut writer = shelf.write(name(1), 300_000).unwrap();
    writer.take(&all[..40_000]);
    drop(writer);
    assert_eq!(shelf.total(), 100_000);
    let mut writer = shelf.write(name(1), 300_000).unwrap();
    for part in all.chunks(65_536) {
        writer.take(part);
    }
    assert!(writer.finish());
    assert_eq!(shelf.read(name(1), 300_000), Some(all));
    assert_eq!(account.lies(), [format!("files-1/{}", name(1))]);
}

#[test]
fn a_changed_beginning_is_replaced() {
    for (at, len) in [(0, 100_000), (70_000, 100_000), (99_999, 400_000)] {
        let account = Account::new();
        let shelf = account.open(MIB);
        let all = bytes(1, 300_000);
        let mut lies = bytes(1, len);
        lies[at] ^= 1;
        drop(shelf);
        fs::write(account.path(format!("{}.part", name(1))), lies).unwrap();
        let shelf = account.open(MIB);
        assert!(shelf.put(name(1), &all));
        assert_eq!(shelf.read(name(1), 300_000), Some(all), "{at}");
    }
}

#[test]
fn what_is_not_the_file_leaves_nothing() {
    let account = Account::new();
    let shelf = account.open(MIB);
    let mut writer = shelf.write(name(1), SMALL).unwrap();
    writer.take(&bytes(9, SMALL));
    writer.discard();
    assert!(account.lies().is_empty());
    assert_eq!(shelf.total(), 0);
    // Too short a stream is no file, and too long a one neither.
    let mut writer = shelf.write(name(2), SMALL).unwrap();
    writer.take(&bytes(2, SMALL - 1));
    assert!(!writer.finish());
    let mut writer = shelf.write(name(3), SMALL).unwrap();
    writer.take(&bytes(3, SMALL + 1));
    assert!(!writer.finish());
    assert!(!shelf.has(name(2)) && !shelf.has(name(3)));
    for len in [0, 100, api::MAX_FILE + 1] {
        assert!(shelf.write(name(4), len).is_none(), "{len}");
    }
}

#[test]
fn the_files_nobody_looked_at_for_longest_go_first() {
    let account = Account::new();
    let most = u64::from(SMALL) * 3;
    let shelf = account.open(most);
    for n in 1..=3 {
        assert!(shelf.put(name(n), &bytes(n, SMALL)));
    }
    assert!(shelf.read(name(1), SMALL).is_some());
    assert!(shelf.put(name(4), &bytes(4, SMALL)));
    let here = |shelf: &Shelf| (1..=5).filter(|n| shelf.has(name(*n))).collect::<Vec<_>>();
    assert_eq!(here(&shelf), [1, 3, 4]);
    assert_eq!(shelf.total(), most);

    // The order is the disk's own, so the next start knows it.
    let at = |n: u8, secs| {
        let file = File::options().write(true).open(account.path(name(n)));
        let time = SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(secs);
        file.unwrap().set_modified(time).unwrap();
    };
    at(3, 30);
    at(4, 20);
    at(1, 10);
    drop(shelf);
    let shelf = account.open(most);
    assert!(shelf.read(name(1), SMALL).is_some());
    drop(shelf);
    let shelf = account.open(most);
    assert!(shelf.put(name(5), &bytes(5, SMALL)));
    assert_eq!(here(&shelf), [1, 3, 5]);

    // A lower limit holds at once, also one set while the client was shut.
    shelf.keep_to(u64::from(SMALL) * 2);
    assert_eq!(here(&shelf), [1, 5]);
    drop(shelf);
    let shelf = account.open(u64::from(SMALL));
    assert_eq!(here(&shelf), [5]);
    shelf.keep_to(0);
    assert_eq!(shelf.total(), 0);
    assert!(!shelf.put(name(1), &bytes(1, SMALL)));
    assert!(account.lies().is_empty());
}

#[test]
fn a_file_larger_than_the_limit_drives_no_other_out() {
    let account = Account::new();
    let shelf = account.open(200_000);
    assert!(shelf.put(name(1), &bytes(1, SMALL)));
    assert!(!shelf.put(name(2), &bytes(2, 200_001)));
    assert!(shelf.has(name(1)));
}

#[test]
fn a_nearly_full_disk_gets_no_fuller() {
    let free = Arc::new(AtomicU64::new(10 * MIB));
    let account = Account::new();
    let asked = free.clone();
    let shelf = account.open_on(100 * MIB, MIB, move |_| Some(asked.load(Ordering::Relaxed)));
    assert!(shelf.put(name(1), &bytes(1, SMALL)));
    assert!(shelf.put(name(2), &bytes(2, SMALL)));
    // Others filled it: what is here stays.
    free.store(MIB + 10, Ordering::Relaxed);
    assert!(shelf.has(name(1)) && shelf.has(name(2)));
    // A new one takes an older one's place.
    assert!(shelf.put(name(3), &bytes(3, SMALL)));
    assert!(!shelf.has(name(1)) && shelf.has(name(2)) && shelf.has(name(3)));
    assert_eq!(shelf.total(), 2 * u64::from(SMALL));
    // One that is larger than all of them finds no room, and takes none away.
    assert!(!shelf.put(name(4), &bytes(4, 300_000)));
    assert!(shelf.has(name(2)) && shelf.has(name(3)));
}

#[test]
fn without_a_history_only_the_files_a_message_names_stay() {
    let account = Account::new();
    let shelf = account.open(MIB);
    for n in 1..=3 {
        assert!(shelf.put(name(n), &bytes(n, SMALL)));
    }
    let coming = shelf.write(name(4), SMALL).unwrap();
    let now = shelf.clock();
    // Came after the list was begun, which so knows nothing of it.
    assert!(shelf.put(name(5), &bytes(5, SMALL)));
    shelf.hold_to(&BTreeSet::from([name(2), name(9)]), now, Duration::ZERO);
    let here: Vec<_> = (1..=5).filter(|n| shelf.has(name(*n))).collect();
    assert_eq!(here, [2, 5]);

    // Its message went while it came.
    let mut coming = coming;
    coming.take(&bytes(4, SMALL));
    assert!(!coming.finish());
    assert!(!shelf.has(name(4)));
    let lie = [2, 5].map(|n| format!("files-1/{}", name(n)));
    assert_eq!(account.lies(), lie);
    // And the next message with it may have it again.
    assert!(shelf.put(name(4), &bytes(4, SMALL)));
}

const DAYS: Duration = Duration::from_hours(30 * 24);

/// Holds the folder against the files `named`, as a start does.
fn hold(shelf: &Shelf, named: &[u8]) {
    let named = named.iter().map(|n| name(*n)).collect();
    shelf.hold_to(&named, shelf.clock(), DAYS);
}

fn stamp(path: PathBuf, at: SystemTime) {
    let file = File::options().write(true).open(path).unwrap();
    file.set_modified(at).unwrap();
}

/// A history that was not read whole names too few files, and Baylee Central
/// may not have them any more.
#[test]
fn a_file_that_is_only_not_named_is_set_aside_and_comes_back() {
    let account = Account::new();
    let shelf = account.open(MIB);
    for n in 1..=2 {
        assert!(shelf.put(name(n), &bytes(n, SMALL)));
    }
    let mut begun = shelf.write(name(3), SMALL).unwrap();
    begun.take(&bytes(3, 1_000));
    drop(begun);
    hold(&shelf, &[1]);
    let aside = [
        format!("files-1/{}", name(1)),
        format!("files-1/{}{LEFT}", name(2)),
    ];
    assert_eq!(account.lies(), aside, "a beginning alone is worth nothing");
    for n in 1..=2 {
        assert!(shelf.has(name(n)));
        assert_eq!(shelf.read(name(n), SMALL).unwrap(), bytes(n, SMALL));
    }
    assert!(shelf.write(name(2), SMALL).is_none(), "it is here");
    assert_eq!(shelf.total(), 2 * u64::from(SMALL));
    drop(shelf);

    // The next start reads the whole history.
    let shelf = account.open(MIB);
    assert_eq!(shelf.read(name(2), SMALL).unwrap(), bytes(2, SMALL));
    hold(&shelf, &[1, 2]);
    assert_eq!(
        account.lies(),
        [1, 2].map(|n| format!("files-1/{}", name(n)))
    );
    assert!(shelf.read(name(2), SMALL).is_some());

    // Removed by the player it goes at once, aside or not.
    hold(&shelf, &[1]);
    shelf.forget(name(2));
    shelf.forget(name(1));
    assert!(account.lies().is_empty());
    assert_eq!(shelf.total(), 0);
}

/// The window reads while the start holds the folder against the history.
#[test]
fn a_file_that_gets_its_other_name_meanwhile_is_read() {
    let account = Account::new();
    let shelf = account.open(MIB);
    let (whole, left) = (
        account.path(name(1)),
        account.path(format!("{}{LEFT}", name(1))),
    );
    assert!(shelf.put(name(1), &bytes(1, SMALL)));
    fs::rename(&whole, &left).unwrap();
    assert!(shelf.read(name(1), SMALL).is_some());
    fs::rename(&left, &whole).unwrap();
    hold(&shelf, &[]);
    fs::rename(&left, &whole).unwrap();
    assert!(shelf.read(name(1), SMALL).is_some());
}

#[test]
fn a_file_no_message_names_goes_after_its_days() {
    let account = Account::new();
    let left = account.path(format!("{}{LEFT}", name(1)));
    let damaged = account.0.join("central-x.damaged-0194adcc");
    let start = |days_ago: u64| {
        let waited = Duration::from_hours(days_ago * 24);
        stamp(left.clone(), SystemTime::now() - waited);
        let shelf = account.open(MIB);
        // Looking at it does not make it a named one.
        assert!(shelf.read(name(1), SMALL).is_some());
        hold(&shelf, &[]);
        shelf.has(name(1))
    };
    let shelf = account.open(MIB);
    assert!(shelf.put(name(1), &bytes(1, SMALL)));
    // Its time begins when it is missed, not when it was last looked at.
    stamp(account.path(name(1)), SystemTime::UNIX_EPOCH);
    hold(&shelf, &[]);
    drop(shelf);
    let shelf = account.open(MIB);
    hold(&shelf, &[]);
    assert!(shelf.has(name(1)));
    drop(shelf);

    assert!(start(29));
    // A history that could not be read lies beside it and may name it.
    fs::create_dir(&damaged).unwrap();
    assert!(start(400));
    fs::remove_dir(&damaged).unwrap();
    // A clock that was ahead does not keep it for ever.
    stamp(left.clone(), SystemTime::now() + DAYS * 100);
    let shelf = account.open(MIB);
    hold(&shelf, &[]);
    drop(shelf);
    let looked = fs::metadata(&left).unwrap().modified().unwrap();
    assert!(looked <= SystemTime::now());
    assert!(!start(31));
    assert!(account.lies().is_empty());

    // Without a history nothing waits, whatever lies beside it.
    fs::create_dir(&damaged).unwrap();
    let shelf = account.open(MIB);
    assert!(shelf.put(name(2), &bytes(2, SMALL)));
    hold(&shelf, &[]);
    shelf.hold_to(&BTreeSet::new(), shelf.clock(), Duration::ZERO);
    assert!(account.lies().is_empty());
}

#[test]
fn files_no_message_names_make_room_first() {
    let account = Account::new();
    let shelf = account.open(3 * u64::from(SMALL));
    for n in 1..=3 {
        assert!(shelf.put(name(n), &bytes(n, SMALL)));
    }
    hold(&shelf, &[1, 2]);
    assert!(shelf.put(name(4), &bytes(4, SMALL)));
    assert!(shelf.has(name(1)) && !shelf.has(name(3)));
}

#[test]
fn emptied_it_takes_files_again() {
    let account = Account::new();
    let shelf = account.open(MIB);
    assert!(shelf.put(name(1), &bytes(1, SMALL)));
    let mut writer = shelf.write(name(2), SMALL).unwrap();
    writer.take(&bytes(2, 1000));
    drop(writer);
    let before = shelf.changes();
    shelf.empty();
    assert_eq!(shelf.total(), 0);
    assert!(shelf.changes() > before && account.lies().is_empty());
    assert!(shelf.put(name(1), &bytes(1, SMALL)));
}

#[test]
fn one_client_at_a_time_has_an_accounts_files() {
    let (one, two) = (Account::new(), Account::new());
    let shelf = one.open(MIB);
    let second = Shelf::open(&one.0, MIB, 0, Box::new(|_| None));
    assert_eq!(second.unwrap_err().kind(), io::ErrorKind::WouldBlock);
    // Another account is no matter of theirs.
    let other = two.open(MIB);
    assert!(other.put(name(1), &bytes(1, SMALL)));
    // A write that outlives the session keeps the folder until it is done.
    let writer = shelf.write(name(1), SMALL).unwrap();
    drop(shelf);
    assert!(Shelf::open(&one.0, MIB, 0, Box::new(|_| None)).is_err());
    drop(writer);
    assert!(!one.open(MIB).has(name(1)));
}

#[test]
fn an_account_that_leaves_takes_its_files_along() {
    let account = Account::new();
    let shelf = account.open(MIB);
    assert!(shelf.put(name(1), &bytes(1, SMALL)));
    let mut writer = shelf.write(name(2), SMALL).unwrap();
    writer.take(&bytes(2, SMALL));
    shelf.burn();
    assert!(!writer.finish());
    assert!(!shelf.put(name(3), &bytes(3, SMALL)));
    assert_eq!(shelf.total(), 0);
    assert!(account.lies().is_empty());
}

#[test]
fn what_a_crash_left_goes_at_the_next_start() {
    let config = Account::new();
    let vault = Account(config.0.join(ACCOUNTS));
    let account = |who: &str| {
        let dir = vault.0.join(who);
        fs::create_dir_all(dir.join("files-1")).unwrap();
        fs::write(dir.join("files-1").join(name(1).to_string()), b"x").unwrap();
        let gone = dir.join(format!("files-1.{}.gone", uuid::Uuid::now_v7()));
        fs::create_dir_all(&gone).unwrap();
        fs::write(gone.join(name(2).to_string()), b"x").unwrap();
        dir
    };
    let (stays, left) = (account("stays"), account("left"));
    fs::write(left.join(RETIRED), b"retired\n").unwrap();
    // Another program's, or a later client's.
    fs::create_dir_all(stays.join("files-2")).unwrap();
    fs::write(stays.join("files-2/kept"), b"x").unwrap();
    fs::write(vault.0.join("note"), b"x").unwrap();
    clean(&config.0);
    let file = format!("stays/files-1/{}", name(1));
    let lies = ["left/central-retired", "note", &file, "stays/files-2/kept"];
    assert_eq!(vault.lies(), lies);
    // Opening an account does the same for its own.
    fs::create_dir_all(stays.join("files-1.x.gone")).unwrap();
    drop(Shelf::open(&stays, MIB, 0, Box::new(|_| None)).unwrap());
    assert!(!stays.join("files-1.x.gone").exists());
}

/// A crash between the whole file and its leftover beginning.
#[test]
fn a_leftover_beginning_goes_and_the_whole_file_stays() {
    for (first, end) in [(PART, PART), ("", PART), (LEFT, LEFT), ("", LEFT)] {
        let account = Account::new();
        let shelf = account.open(MIB);
        assert!(shelf.put(name(1), &bytes(1, SMALL)));
        drop(shelf);
        fs::write(account.path(format!("{}{end}", name(1))), b"abc").unwrap();
        let old = File::options()
            .write(true)
            .open(account.path(format!("{}{first}", name(1))))
            .unwrap();
        old.set_modified(SystemTime::UNIX_EPOCH).unwrap();
        let shelf = account.open(MIB);
        assert!(shelf.has(name(1)));
        assert_eq!(shelf.total(), u64::from(SMALL));
        assert_eq!(account.lies(), [format!("files-1/{}", name(1))]);
    }
}

/// Windows lets nobody remove a folder whose file is open.
#[cfg(unix)]
#[test]
fn a_disk_that_fails_ends_the_keeping_only() {
    let account = Account::new();
    let shelf = account.open(MIB);
    let mut writer = shelf.write(name(1), SMALL).unwrap();
    writer.take(&bytes(1, 1000));
    fs::remove_dir_all(account.0.join(FOLDER)).unwrap();
    writer.take(&bytes(1, SMALL)[1000..]);
    assert!(!writer.finish());
    assert!(!shelf.put(name(2), &bytes(2, SMALL)));
    assert!(shelf.read(name(1), SMALL).is_none());
}

#[cfg(unix)]
#[test]
fn the_system_says_how_much_is_free() {
    let account = Account::new();
    assert!(free(&account.0).is_some_and(|bytes| bytes > 0));
    assert!(free(&account.0.join("nowhere")).is_none());
}

/// What the file says is measured by hand: `cargo test … -- --ignored`.
#[test]
#[ignore = "a measurement"]
fn how_long_a_video_takes_from_the_disk() {
    let account = Account::new();
    let shelf = account.open(1 << 30);
    let plain = bytes(1, 60 << 20);
    let (file, sealed) = {
        let about = Description {
            what: Kind::Video,
            width: 1280,
            height: 720,
            ms: 60_000,
            frames: 1800,
            preview: vec![0; 36],
        };
        let sealed = Sealed::new(about, &plain).unwrap();
        let id = [1, 2, 3, 4, 5, 6, 0x70, 0, 0x80, 0, 0, 0, 0, 0, 0, 1];
        (
            sealed.stored(api::Stored { id, expires: 1 }).unwrap(),
            sealed.bytes,
        )
    };
    let name = name(1);
    let len = u32::try_from(sealed.len()).unwrap();
    let mut out = std::io::stderr();
    let mut time = |what: &str, work: &mut dyn FnMut()| {
        let mut all: Vec<_> = (0..7)
            .map(|_| {
                let start = std::time::Instant::now();
                work();
                start.elapsed().as_secs_f64() * 1000.0
            })
            .collect();
        all.sort_by(f64::total_cmp);
        writeln!(
            out,
            "{what}: {:.1} ms ({:.1} to {:.1})",
            all[3], all[0], all[6]
        )
        .unwrap();
    };
    time("write 60 MiB", &mut || {
        shelf.forget(name);
        assert!(shelf.put(name, &sealed));
    });
    time("read 60 MiB", &mut || {
        assert!(shelf.read(name, len).is_some());
    });
    time("open 60 MiB from memory", &mut || {
        assert!(file.open(&*sealed).is_some());
    });
    time("read and open 60 MiB", &mut || {
        assert!(file.open(&*shelf.read(name, len).unwrap()).is_some());
    });
    let (picture, sealed) = picture(&plain[..400_000]);
    let len = u32::try_from(sealed.len()).unwrap();
    assert!(shelf.put(self::name(2), &sealed));
    time("open a 400 kB picture from memory", &mut || {
        assert!(picture.open(&*sealed).is_some());
    });
    time("read and open it", &mut || {
        assert!(
            picture
                .open(&*shelf.read(self::name(2), len).unwrap())
                .is_some()
        );
    });
}
