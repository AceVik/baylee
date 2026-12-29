//! The records of games this client hosted itself, kept by it (#315).
//!
//! The local engine sends the renderer each step of a game against the house.
//! The client keeps the last few games itself, gzipped, in
//! `records/` beside its settings, bounded by
//! `bugreport::retention` (count and weight). They stay on this machine:
//! a record leaves it only with a report the player ticked it for, and
//! the form reads the one in memory, never these files. A page keeps them in
//! its browser's store (`page.rs`, `crate::files`).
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

/// The folder the records live in, beside the settings.
pub(crate) const FOLDER: &str = "records";
/// The archived ones, under it: out of the retention's reach (it trims the
/// folder's own files only), there to be brought back
/// ([`crate::files::Shelf::hand_over`]). Back, one counts from now: the
/// retention would otherwise delete it, the oldest of them all, at the end of
/// the next game.
pub const ARCHIVE: &str = "archive";

pub mod file;
// PLATFORM(browser): a page writes through its browser, which answers later. Both halves offer the
// same calls, so whoever plays a game does not ask which it is.
#[cfg(not(target_arch = "wasm32"))]
mod live;
#[cfg(any(test, target_arch = "wasm32"))]
mod page;
#[cfg(not(target_arch = "wasm32"))]
pub use live::{LiveRecord, recover, recover_in};
#[cfg(target_arch = "wasm32")]
pub use page::LiveRecord;

/// Whether `record` holds a line past its header.
fn past_header(record: &[u8]) -> bool {
    record
        .iter()
        .position(|b| *b == b'\n')
        .is_some_and(|end| end + 1 < record.len())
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

#[cfg(test)]
mod tests {
    use super::live::retain;
    use super::*;
    use crate::files::Shelf;
    use baylee_client_core::bugreport::{ReadBack, gzip, read_back, record_file_name};
    use bevy::tasks::block_on;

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
        let shelf = Shelf::at(folder.0.clone());
        let away = shelf.inner(ARCHIVE);
        let started = 1_759_000_000_000;
        let game = |n: u64| {
            let name = record_file_name(started + n, n);
            std::fs::write(folder.0.join(&name), gzip(HEADER)).expect("written");
            retain(&folder.0);
            name
        };
        let old = game(0);
        block_on(shelf.hand_over(&old, &away)).expect("archived");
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
        block_on(away.hand_over(&old, &shelf)).expect("brought back");
        let next = game(100);
        assert!(folder.0.join(&next).exists(), "the game just played");
        assert!(folder.0.join(&old).exists(), "the one asked for");
        assert_eq!(
            block_on(shelf.list())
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
