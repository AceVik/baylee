//! The record of the game being played, in a page.
//!
//! The browser answers later, and the game goes on meanwhile. So one write is
//! under way at a time, and the steps played while it runs go into the next
//! one, together. The file is a stream of gzip members as on a disk
//! (`super::live`), and the browser puts each write in its place whole or not
//! at all: a page that is thrown away loses the steps of the last moment and
//! no more, and leaves nothing torn for `super::recover`.
//!
//! A write the store refuses is not lost: what it held waits in front of the
//! steps that follow, and goes with one of them once some time has passed. The
//! player may have made room meanwhile, or an older game may have gone.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))] // there only for its tests

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use bevy::platform::time::Instant;

use baylee_client_core::bugreport::{gzip, is_record_file_name, retention};

use super::{FOLDER, past_header};
use crate::files::Shelf;
use crate::settings::Refused;

/// How long a store that refused a write is left alone.
const AGAIN: Duration = Duration::from_millis(if cfg!(test) { 50 } else { 20_000 });

/// The record of the game being played, kept as it is played.
pub struct LiveRecord {
    /// `None` in a process that has not opened the settings store: nothing is
    /// written.
    file: Option<Arc<File>>,
    /// How many bytes of the record are on their way or there.
    written: usize,
    /// Whether the whole record is, compacted: nothing more will be written.
    finished: bool,
}

struct File {
    shelf: Shelf,
    name: String,
    waiting: Mutex<Waiting>,
}

/// What is not written yet.
#[derive(Default)]
struct Waiting {
    /// The steps played since the last write began.
    steps: Vec<u8>,
    /// The whole record, packed, which takes the place of all of them.
    whole: Option<Vec<u8>>,
    /// Whether a write is under way: it asks for more when it is through.
    writing: bool,
    /// When the store refused the last write. A gap in the middle would make
    /// the rest worthless, so what it held is among `steps` again.
    refused: Option<Instant>,
}

impl Waiting {
    /// Whether there is something to write now. The whole record does not wait
    /// for its time: no step comes after it that would ask again.
    fn is_due(&self) -> bool {
        let rested = self.refused.is_none_or(|since| since.elapsed() >= AGAIN);
        self.whole.is_some() || rested && !self.steps.is_empty()
    }
}

impl LiveRecord {
    /// The kept record `name` (`bugreport::record_file_name`), in the
    /// settings store's records folder.
    #[must_use]
    pub fn new(name: &str) -> Self {
        Self::on(Shelf::beside_settings(FOLDER), name)
    }

    /// The kept record `name` on `shelf`; nothing is written without one.
    #[must_use]
    pub fn on(shelf: Option<Shelf>, name: &str) -> Self {
        let file = shelf
            .filter(|_| is_record_file_name(name))
            .map(|shelf| File {
                shelf,
                name: name.to_owned(),
                waiting: Mutex::default(),
            });
        Self {
            file: file.map(Arc::new),
            written: 0,
            finished: false,
        }
    }

    /// The kept record `name`, of which the first `written` bytes are there
    /// already.
    #[must_use]
    pub fn continuing(name: &str, written: usize) -> Self {
        Self {
            written,
            ..Self::new(name)
        }
    }

    /// Adds what `record` gained since the last write. Nothing until it is
    /// past its header: a game nobody played a step of is not worth a file.
    pub fn write(&mut self, record: &[u8]) {
        if self.finished || self.written >= record.len() || !past_header(record) {
            return;
        }
        self.append(&record[self.written..]);
    }

    /// Adds one verified piece, received from whoever plays the game.
    pub fn append(&mut self, bytes: &[u8]) -> bool {
        if self.finished || bytes.is_empty() {
            return false;
        }
        let Some(file) = &self.file else {
            return false;
        };
        file.take_in(|waiting| waiting.steps.extend_from_slice(bytes));
        self.written += bytes.len();
        true
    }

    /// Packs a game as one member that was handed over in pieces.
    ///
    /// They stay as they are: whoever plays the game elsewhere has the record,
    /// and reading it back for a smaller file is not worth a page's time.
    pub const fn compact_kept(&mut self) {
        self.finished = true;
    }

    /// Writes the whole record as one member in the place of the steps, and
    /// keeps nothing more. Called at the game's end and when the table is left.
    pub fn finish(&mut self, record: &[u8]) {
        if self.finished || !past_header(record) {
            return;
        }
        self.finished = true;
        if let Some(file) = &self.file {
            let whole = gzip(record);
            file.take_in(|waiting| waiting.whole = Some(whole));
        }
    }
}

impl File {
    /// Changes what waits, and starts writing unless somebody is at it.
    fn take_in(self: &Arc<Self>, change: impl FnOnce(&mut Waiting)) {
        let mut waiting = self.waiting.lock().unwrap_or_else(PoisonError::into_inner);
        change(&mut waiting);
        if !waiting.writing && waiting.is_due() {
            waiting.writing = true;
            let file = Arc::clone(self);
            bevy::tasks::IoTaskPool::get_or_init(bevy::tasks::TaskPool::new)
                .spawn(async move { file.write_out().await })
                .detach();
        }
    }

    /// Writes until nothing waits.
    async fn write_out(&self) {
        let mut began = false;
        while let Some(next) = self.next() {
            match next {
                Next::Steps(steps) => {
                    let written = self.shelf.append(&self.name, &gzip(&steps)).await;
                    self.heard(&written, steps);
                    // Refused, too: the games past the bounds stand in the way.
                    if written.is_err() || !std::mem::replace(&mut began, true) {
                        self.retain().await;
                    }
                }
                Next::Whole(record) => {
                    let written = self.shelf.write(&self.name, &record).await;
                    self.heard(&written, Vec::new());
                    self.retain().await;
                    // The games that have just gone may have made the room.
                    if written.is_err() {
                        let written = self.shelf.write(&self.name, &record).await;
                        self.heard(&written, Vec::new());
                    }
                }
            }
        }
    }

    /// What the store said to a write. The steps it did not take go back to
    /// the front of those that wait.
    fn heard(&self, written: &Result<(), Refused>, mut steps: Vec<u8>) {
        let mut waiting = self.waiting.lock().unwrap_or_else(PoisonError::into_inner);
        let Err(refused) = written else {
            waiting.refused = None;
            return;
        };
        if waiting.refused.is_none() {
            bevy::log::warn!("The record of this game is not kept for now: {refused:?}");
        }
        waiting.refused = Some(Instant::now());
        steps.append(&mut waiting.steps);
        waiting.steps = steps;
    }

    fn next(&self) -> Option<Next> {
        let mut waiting = self.waiting.lock().unwrap_or_else(PoisonError::into_inner);
        waiting.writing = waiting.is_due();
        if !waiting.writing {
            return None;
        }
        let steps = std::mem::take(&mut waiting.steps);
        let whole = waiting.whole.take();
        Some(whole.map_or(Next::Steps(steps), Next::Whole))
    }

    /// Deletes the oldest records past the bounds.
    async fn retain(&self) {
        for doomed in retention(&self.shelf.list().await) {
            self.shelf.remove(&doomed).await;
        }
    }
}

enum Next {
    Whole(Vec<u8>),
    Steps(Vec<u8>),
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::bugreport::{KEEP_RECORDS, inflate, record_file_name};
    use std::time::{Duration, Instant};

    const HEADER: &[u8] = b"{\"kind\":\"header\",\"record\":1}\n";

    struct Scratch(Shelf);

    impl Scratch {
        fn new() -> Self {
            let name = format!("baylee-page-records-{}", uuid::Uuid::now_v7());
            Self(Shelf::at(std::env::temp_dir().join(name)))
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(self.0.path());
        }
    }

    /// What the file `name` holds once nobody writes to it.
    fn settled(live: &LiveRecord, shelf: &Shelf, name: &str) -> Option<Vec<u8>> {
        let until = Instant::now() + Duration::from_secs(10);
        while live.file.as_ref().unwrap().waiting.lock().unwrap().writing {
            assert!(Instant::now() < until, "the writer does not end");
            std::thread::sleep(Duration::from_millis(1));
        }
        let bytes = bevy::tasks::block_on(shelf.read(name, usize::MAX))?;
        Some(inflate(&bytes).expect("one gzip stream"))
    }

    #[test]
    fn steps_played_during_a_write_follow_it_in_order_and_the_end_replaces_them() {
        let scratch = Scratch::new();
        let name = record_file_name(1_759_000_000_001, 8);
        let mut live = LiveRecord::on(Some(scratch.0.clone()), &name);
        let mut record = HEADER.to_vec();
        live.write(&record);
        assert_eq!(settled(&live, &scratch.0, &name), None, "only its header");
        for step in 0..200 {
            record.extend_from_slice(format!("{{\"kind\":\"input\",\"n\":{step}}}\n").as_bytes());
            live.write(&record);
        }
        assert_eq!(settled(&live, &scratch.0, &name).unwrap(), record);
        record.extend_from_slice(b"{\"kind\":\"end\"}\n");
        live.finish(&record);
        live.write(b"nothing more is taken\nafter the end\n");
        assert!(!live.append(b"nor this\n"));
        assert_eq!(settled(&live, &scratch.0, &name).unwrap(), record);
        let bytes = bevy::tasks::block_on(scratch.0.read(&name, usize::MAX)).unwrap();
        assert_eq!(bytes, gzip(&record), "one member");
    }

    #[test]
    fn only_the_last_games_are_kept_and_the_archive_is_left_alone() {
        let scratch = Scratch::new();
        let away = scratch.0.inner(super::super::ARCHIVE);
        let old = record_file_name(1, 1);
        bevy::tasks::block_on(away.write(&old, b"archived")).unwrap();
        for n in 0..KEEP_RECORDS as u64 {
            bevy::tasks::block_on(scratch.0.write(&record_file_name(10 + n, n), b"kept")).unwrap();
        }
        let name = record_file_name(1_759_000_000_001, 8);
        let mut live = LiveRecord::on(Some(scratch.0.clone()), &name);
        live.finish(b"header\nstep\n");
        assert_eq!(
            settled(&live, &scratch.0, &name).unwrap(),
            b"header\nstep\n"
        );
        let kept = bevy::tasks::block_on(scratch.0.list());
        assert_eq!(kept.len(), KEEP_RECORDS);
        assert!(kept.iter().any(|file| file.name == name));
        assert_eq!(bevy::tasks::block_on(away.list()).len(), 1);
    }

    /// A file where the folder should be: every write is refused.
    fn refusing(shelf: &Shelf) -> LiveRecord {
        std::fs::write(shelf.path(), b"in the way").unwrap();
        LiveRecord::on(Some(shelf.clone()), &record_file_name(1_759_000_000_001, 8))
    }

    #[test]
    fn what_a_store_refused_goes_with_a_later_step_once_it_has_room() {
        let scratch = Scratch::new();
        let name = record_file_name(1_759_000_000_001, 8);
        let mut live = refusing(&scratch.0);
        live.write(b"header\none\n");
        assert_eq!(settled(&live, &scratch.0, &name), None);
        assert!(live.append(b"two\n"));
        assert_eq!(settled(&live, &scratch.0, &name), None);

        std::fs::remove_file(scratch.0.path()).unwrap();
        std::thread::sleep(2 * AGAIN);
        live.write(b"header\none\ntwo\nthree\n");
        let kept = settled(&live, &scratch.0, &name).unwrap();
        assert_eq!(kept, b"header\none\ntwo\nthree\n", "no gap");
        assert!(live.append(b"four\n"));
        assert!(
            settled(&live, &scratch.0, &name)
                .unwrap()
                .ends_with(b"three\nfour\n")
        );
    }

    #[test]
    fn a_store_that_takes_nothing_does_not_stop_the_game() {
        let scratch = Scratch::new();
        let name = record_file_name(1_759_000_000_001, 8);
        let mut live = refusing(&scratch.0);
        live.write(b"header\nstep\n");
        assert_eq!(settled(&live, &scratch.0, &name), None);
        live.finish(b"header\nstep\nmore\n");
        assert_eq!(settled(&live, &scratch.0, &name), None);
        std::fs::remove_file(scratch.0.path()).unwrap();

        // The end does not wait for its time.
        let mut live = refusing(&scratch.0);
        live.write(b"header\nstep\n");
        assert_eq!(settled(&live, &scratch.0, &name), None);
        std::fs::remove_file(scratch.0.path()).unwrap();
        live.finish(b"header\nstep\nmore\n");
        let kept = settled(&live, &scratch.0, &name).unwrap();
        assert_eq!(kept, b"header\nstep\nmore\n");
    }
}
