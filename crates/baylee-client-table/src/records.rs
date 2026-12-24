//! The records of games this client hosted itself, kept on disk (#315).
//!
//! The local engine sends the renderer each step of a game against the house.
//! The client keeps the last few games itself, gzipped, in
//! `records/` beside its settings, bounded by
//! `bugreport::retention` (count and weight). They stay on this machine:
//! a record leaves it only with a report the player ticked it for, and
//! the form reads the one in memory, never these files. In a browser
//! there is no such folder (`settings::store::folder`), and nothing is kept.
//!
//! **Written as the game is played, not when it ends.** The record used to
//! reach the disk at the game's end or when the table was left, from
//! `LocalHost`'s `Drop` — which a release build never runs on a panic
//! (`panic = "abort"`), so the one game a crash report most needed was the
//! one that was lost. Now each step's lines are appended as one gzip member
//! (`LiveRecord::append`), the way the engine sends a hosted game's record
//! in pieces: members one after another are one gzip stream, so a file a
//! crash left behind reads as the record up to the step it died in. At the
//! end the file is rewritten as one member ([`LiveRecord::finish`]), which
//! deflates the whole game against itself again. The writer holds an
//! advisory lock on its file while the game is on.
//!
//! [`recover`] runs once at start: a file cut short in the middle of an
//! append (the only thing a crash can leave besides a whole one) is cut back
//! to its whole lines, and one with nothing past its header is removed. A
//! file another running client holds its lock on is left alone.

use baylee_client_core::bugreport::RecordFile;

/// The folder the records live in, beside the settings.
const FOLDER: &str = "records";
/// The archived ones, under it: out of the retention's reach (it trims the
/// folder's own files only), there to be brought back.
pub const ARCHIVE: &str = "archive";

pub mod file;

/// The record of the game being played, on disk as it is played.
pub struct LiveRecord {
    /// Its file; `None` in a page, and in a process that has not opened the
    /// settings store (a test): both write nothing.
    path: Option<std::path::PathBuf>,
    /// The file, open for appending and locked, from the first step on.
    file: Option<std::fs::File>,
    /// How many bytes of the record are on disk.
    written: usize,
    /// Whether the file holds the whole record, compacted: nothing more
    /// will be written.
    finished: bool,
}

impl LiveRecord {
    /// The kept record `name` (`bugreport::record_file_name`), in the
    /// settings store's records folder.
    pub fn new(name: &str) -> Self {
        Self::in_folder(crate::settings::store::folder(FOLDER), name)
    }

    /// The kept record `name` in `folder`; nothing is written without one.
    pub fn in_folder(folder: Option<std::path::PathBuf>, name: &str) -> Self {
        let path = folder
            .filter(|_| baylee_client_core::bugreport::is_record_file_name(name))
            .map(|folder| folder.join(name));
        Self {
            path,
            file: None,
            written: 0,
            finished: false,
        }
    }

    /// The kept record `name`, of which the first `written` bytes are on
    /// disk already: a game picked up again after a restart
    /// (`host::LocalHost::resume`) goes on in the file it was kept in.
    pub fn continuing(name: &str, written: usize) -> Self {
        Self::continuing_in(crate::settings::store::folder(FOLDER), name, written)
    }

    /// [`LiveRecord::continuing`] in `folder`.
    pub fn continuing_in(folder: Option<std::path::PathBuf>, name: &str, written: usize) -> Self {
        Self {
            written,
            ..Self::in_folder(folder, name)
        }
    }

    /// Appends what `record` gained since the last write, as one gzip
    /// member. Nothing until it is past its header: a game nobody played a
    /// step of is not worth a file.
    ///
    /// No `fsync` per step: a process that dies keeps what its `write`
    /// handed the system, and only a machine that loses power loses the
    /// last steps, which `finish` syncs.
    pub fn write(&mut self, record: &[u8]) {
        if self.finished || self.written >= record.len() || !past_header(record) {
            return;
        }
        self.append(&record[self.written..]);
    }

    /// Appends one verified piece received from the desktop worker.
    pub fn append(&mut self, bytes: &[u8]) -> bool {
        use std::io::Write as _;
        if self.finished || bytes.is_empty() {
            return false;
        }
        if self.file.is_none() {
            self.file = self.open();
        }
        let Some(file) = self.file.as_mut() else {
            return false;
        };
        if file
            .write_all(&baylee_client_core::bugreport::gzip(bytes))
            .is_err()
        {
            return false;
        }
        self.written += bytes.len();
        true
    }

    /// Compacts a successfully appended game on the supervisor thread.
    pub fn compact_kept(&mut self) {
        if self.file.take().is_none() {
            return;
        }
        let Some(record) = self
            .path
            .as_deref()
            .and_then(|p| file::read(p).ok())
            .and_then(|bytes| baylee_client_core::bugreport::inflate(&bytes))
        else {
            return;
        };
        if record.len() == self.written && record.ends_with(b"\n") {
            self.finish(&record);
        }
    }

    /// Writes the whole record as one member over the steps appended so far
    /// (atomically: a temporary renamed over it), and keeps nothing more.
    /// Called at the game's end and when the table is left.
    pub fn finish(&mut self, record: &[u8]) {
        if self.finished || !past_header(record) {
            return;
        }
        self.finished = true;
        // Unlocked and closed before the rename, which Windows refuses over
        // an open file.
        self.file = None;
        let Some(path) = self.path.as_ref() else {
            return;
        };
        crate::settings::store::write_at(path, baylee_client_core::bugreport::gzip(record));
        if let Some(folder) = path.parent() {
            retain(folder);
        }
    }

    /// The file, created for appending (its owner's alone, as every file
    /// the store writes), locked, and the folder trimmed to its bounds.
    fn open(&self) -> Option<std::fs::File> {
        let path = self.path.as_ref()?;
        let folder = path.parent()?;
        let _ = std::fs::create_dir_all(folder);
        let mut options = std::fs::OpenOptions::new();
        // Read as well: Windows locks only through a handle with read or
        // write access, and an append-only one has neither (no
        // `FILE_WRITE_DATA`), so `try_lock` failed there in silence and
        // another client's `recover` cut this game's record back while it
        // was being played (`what_a_crash_left_is_repaired_at_start`).
        options.read(true).append(true).create(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let file = options.open(path).ok()?;
        // Advisory, and only for `recover` in another client started while
        // this game is on: a file that cannot be locked is still written.
        let _ = file.try_lock();
        retain(folder);
        Some(file)
    }
}

/// Whether `record` holds a line past its header.
fn past_header(record: &[u8]) -> bool {
    record
        .iter()
        .position(|b| *b == b'\n')
        .is_some_and(|end| end + 1 < record.len())
}

/// Deletes the oldest records in `folder` past the bounds.
fn retain(folder: &std::path::Path) {
    for doomed in baylee_client_core::bugreport::retention(&records_in(folder)) {
        let _ = std::fs::remove_file(folder.join(doomed));
    }
}

/// Every file in `folder`, with its size and when it was last written.
fn records_in(folder: &std::path::Path) -> Vec<RecordFile> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter_map(|entry| {
            let about = entry.metadata().ok()?;
            let since = about.modified().ok();
            Some(RecordFile {
                name: entry.file_name().into_string().ok()?,
                bytes: about.len(),
                since_ms: since.map_or(0, epoch_ms),
            })
        })
        .collect()
}

/// `at` in milliseconds since the Unix epoch.
fn epoch_ms(at: std::time::SystemTime) -> u64 {
    at.duration_since(std::time::UNIX_EPOCH).map_or(0, |since| {
        u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
    })
}

/// Moves the record `name` from the folder into its `archive`, or back.
/// Back, it counts from now: [`retain`] would otherwise delete it, the oldest
/// of them all, at the end of the next game.
///
/// # Errors
/// The file system's own.
pub fn put_away(folder: &std::path::Path, name: &str, away: bool) -> std::io::Result<()> {
    let kept = folder.join(name);
    let archive = folder.join(ARCHIVE);
    let archived = archive.join(name);
    if away {
        std::fs::create_dir_all(&archive)?;
        return std::fs::rename(kept, archived);
    }
    // Before the move, so that the file never stands in the folder as old as
    // its game.
    std::fs::File::options()
        .append(true)
        .open(&archived)?
        .set_modified(std::time::SystemTime::now())?;
    std::fs::rename(archived, kept)
}

/// The kept record `name` as the record it holds, every whole line of it;
/// `None` for a name that is not a record's, or a file that is not there.
pub fn read_kept(name: &str) -> Option<Vec<u8>> {
    read_kept_in(crate::settings::store::folder(FOLDER)?.as_path(), name)
}

/// [`read_kept`] in `folder`.
pub fn read_kept_in(folder: &std::path::Path, name: &str) -> Option<Vec<u8>> {
    if !baylee_client_core::bugreport::is_record_file_name(name) {
        return None;
    }
    let bytes = file::read(&folder.join(name)).ok()?;
    baylee_client_core::bugreport::inflate(&bytes)
}

/// Repairs what a crash left of the kept records, once, at start.
pub fn recover() {
    if let Some(folder) = crate::settings::store::folder(FOLDER) {
        recover_in(&folder);
    }
}

/// [`recover`] in `folder`: each record cut short is cut back to its whole
/// lines, and one with nothing past its header removed. A whole file, and
/// one another client holds the lock on, is left as it is.
pub fn recover_in(folder: &std::path::Path) {
    use baylee_client_core::bugreport::{ReadBack, gzip, is_record_file_name, read_back};
    for RecordFile { name, .. } in records_in(folder) {
        if !is_record_file_name(&name) {
            continue;
        }
        let path = folder.join(&name);
        // Closed, and its lock given back, before anything is done to it.
        let bytes = {
            let Ok(mut file) = std::fs::File::open(&path) else {
                continue;
            };
            if let Err(std::fs::TryLockError::WouldBlock) = file.try_lock() {
                continue;
            }
            let Ok(bytes) = self::file::read_open(&mut file) else {
                continue;
            };
            bytes
        };
        match read_back(&bytes) {
            ReadBack::Whole | ReadBack::TooLarge => {}
            ReadBack::Torn(lines) => crate::settings::store::write_at(&path, gzip(&lines)),
            ReadBack::Empty => {
                let _ = std::fs::remove_file(&path);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::bugreport::{ReadBack, gzip, read_back, record_file_name};

    const HEADER: &[u8] = b"{\"kind\":\"header\",\"record\":1}\n";

    fn input(n: u32) -> String {
        format!("{{\"kind\":\"input\",\"n\":{n},\"action\":\"Pass\"}}\n")
    }

    /// A folder of this test's own, gone when it is dropped.
    struct Scratch(std::path::PathBuf);

    impl Scratch {
        fn new(tag: &str) -> Self {
            let dir =
                std::env::temp_dir().join(format!("baylee-records-{tag}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).expect("a scratch folder");
            Self(dir)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// The Replays list brings an old game back, and the next games against
    /// the house end: the game is still there to be watched.
    #[test]
    fn a_record_brought_back_outlives_the_next_games() {
        use baylee_client_core::bugreport::KEEP_RECORDS;
        let folder = Scratch::new("brought-back");
        let started = epoch_ms(std::time::SystemTime::now()) - 1_000_000;
        let game = |n: u64| {
            let name = record_file_name(started + n, n);
            std::fs::write(folder.0.join(&name), gzip(HEADER)).expect("written");
            retain(&folder.0);
            name
        };
        let old = game(0);
        put_away(&folder.0, &old, true).expect("archived");
        for n in 1..=KEEP_RECORDS as u64 {
            game(n);
        }
        assert!(folder.0.join(ARCHIVE).join(&old).exists(), "out of reach");
        // Its file is as old as its game, as one archived long ago is.
        std::fs::File::options()
            .append(true)
            .open(folder.0.join(ARCHIVE).join(&old))
            .and_then(|file| file.set_modified(std::time::UNIX_EPOCH))
            .expect("aged");
        put_away(&folder.0, &old, false).expect("brought back");
        let next = game(100);
        assert!(folder.0.join(&next).exists(), "the game just played");
        assert!(folder.0.join(&old).exists(), "the one asked for");
        assert_eq!(
            records_in(&folder.0)
                .iter()
                .filter(|file| file.name.starts_with("game-"))
                .count(),
            KEEP_RECORDS
        );
    }

    fn unzip(bytes: &[u8]) -> String {
        use std::io::Read as _;
        let mut text = String::new();
        flate2::read::MultiGzDecoder::new(bytes)
            .read_to_string(&mut text)
            .expect("one gzip stream");
        text
    }

    #[test]
    fn oversized_local_record_is_refused_without_recovery_rewriting_or_deleting_it() {
        use std::io::Read as _;
        let scratch = Scratch::new("oversized");
        let name = record_file_name(1_759_000_000_001, 8);
        let path = scratch.0.join(&name);
        std::fs::write(&path, b"keep original").unwrap();
        let size = file::MAX_FILE_BYTES as u64 + 1;
        std::fs::OpenOptions::new()
            .write(true)
            .open(&path)
            .unwrap()
            .set_len(size)
            .unwrap();
        // Metadata rejects the oversized fixture before allocating/reading it.
        assert!(file::read(&path).is_err());
        assert!(read_kept_in(&scratch.0, &name).is_none());
        assert!(crate::replay::local::open_file(&path).is_err());
        recover_in(&scratch.0);
        let mut kept = std::fs::File::open(&path).unwrap();
        assert_eq!(kept.metadata().unwrap().len(), size);
        let mut prefix = [0; 13];
        kept.read_exact(&mut prefix).unwrap();
        assert_eq!(&prefix, b"keep original");
    }

    /// The file is on disk from the first step and holds every step as it
    /// goes, so a client killed mid-game leaves the game so far; the end
    /// rewrites it as one member of the same lines.
    #[test]
    fn a_record_is_on_disk_from_the_first_step_on() {
        let scratch = Scratch::new("live");
        let name = record_file_name(1_759_000_000_000, 7);
        let path = scratch.0.join(&name);
        let mut live = LiveRecord::in_folder(Some(scratch.0.clone()), &name);

        let mut record = HEADER.to_vec();
        live.write(&record);
        assert!(!path.exists(), "a header alone is not worth a file");

        // Read through the writer's own handle while it holds the file:
        // Windows' locks are mandatory, and refuse any other handle a read.
        let on_disk = |live: &mut LiveRecord| {
            use std::io::{Read as _, Seek as _};
            let file = live.file.as_mut().expect("open");
            file.seek(std::io::SeekFrom::Start(0)).expect("seek");
            let mut bytes = Vec::new();
            file.read_to_end(&mut bytes).expect("written as it goes");
            bytes
        };
        let mut members = 0;
        for n in 0..5 {
            record.extend(input(n).as_bytes());
            live.write(&record);
            members += 1;
            let on_disk = on_disk(&mut live);
            assert_eq!(read_back(&on_disk), ReadBack::Whole);
            assert_eq!(unzip(&on_disk).as_bytes(), &record[..], "after step {n}");
        }
        let appended = on_disk(&mut live).len();

        live.finish(&record);
        let finished = std::fs::read(&path).expect("the file");
        assert_eq!(unzip(&finished).as_bytes(), &record[..]);
        assert_eq!(finished, gzip(&record), "one member at the end");
        assert!(
            finished.len() < appended,
            "{members} members ({appended} bytes) compact to {}",
            finished.len()
        );
        live.write(&[record.clone(), input(9).into_bytes()].concat());
        assert_eq!(
            std::fs::read(&path).expect("the file"),
            finished,
            "finished"
        );
    }

    /// A crash in the middle of an append is cut back to the whole lines
    /// before it; a file with nothing past its header goes; a whole file and
    /// one another client is writing are left alone.
    #[test]
    fn what_a_crash_left_is_repaired_at_start() {
        let scratch = Scratch::new("recover");
        let mut record = HEADER.to_vec();
        record.extend(input(0).as_bytes());
        let one = gzip(&record);
        let mut torn = one.clone();
        torn.extend(gzip(input(1).as_bytes()));
        torn.truncate(one.len() + 5);

        let at = |i: u64| scratch.0.join(record_file_name(1_000 + i, i));
        std::fs::write(at(0), &torn).expect("written");
        std::fs::write(at(1), &gzip(HEADER)[..10]).expect("written");
        std::fs::write(at(2), &one).expect("written");
        std::fs::write(scratch.0.join("notes.txt"), b"not a record").expect("written");

        // The live one: locked by a writer of its own, and torn on purpose
        // so that a repair would be seen.
        // The tear goes through the writer's own handle, as a crash in the
        // middle of its append would leave it: Windows' locks are mandatory,
        // so no other handle may write or read the file while it is held,
        // which is also why it is read back only once the writer is gone.
        let live_name = record_file_name(2_000, 9);
        let mut live = LiveRecord::in_folder(Some(scratch.0.clone()), &live_name);
        live.write(&record);
        let live_path = scratch.0.join(&live_name);
        let tail = gzip(input(1).as_bytes())[..4].to_vec();
        {
            use std::io::Write as _;
            live.file
                .as_mut()
                .expect("open")
                .write_all(&tail)
                .expect("append");
        }
        let mut live_before = gzip(&record);
        live_before.extend(&tail);

        recover_in(&scratch.0);

        assert_eq!(
            unzip(&std::fs::read(at(0)).expect("repaired")).as_bytes(),
            &record[..],
            "cut back to its whole lines"
        );
        assert!(!at(1).exists(), "nothing past the header: removed");
        assert_eq!(std::fs::read(at(2)).expect("whole"), one, "left alone");
        assert!(scratch.0.join("notes.txt").exists(), "not a record");
        drop(live);
        assert_eq!(
            std::fs::read(&live_path).expect("live"),
            live_before,
            "a game another client is playing is not touched"
        );
    }
}
