//! Whole files the client keeps by itself: the records of its own games and
//! the films newer than the program.
//!
//! On a computer they lie in folders of the client's. In a page they lie in
//! the origin's private file system: only pages of this origin read it, no
//! other program sees it as files, and it goes when the player clears the
//! site's data. A browser that gives the page none (a private window in
//! Firefox, blocked site data) keeps nothing, and nothing fails for it.
//!
//! Every call is asynchronous, because a page's one thread cannot wait for
//! its browser. Run it on bevy's `IoTaskPool`, which is a thread's work on a
//! computer and the browser's between two frames in a page.

use std::path::{Path, PathBuf};

pub use baylee_client_core::bugreport::RecordFile as Kept;

use crate::settings::Refused;

// PLATFORM(browser): a page has no folders, and its browser's store answers later.
#[cfg(not(target_arch = "wasm32"))]
mod disk;
#[cfg(target_arch = "wasm32")]
mod page;
#[cfg(not(target_arch = "wasm32"))]
use disk as back;
#[cfg(target_arch = "wasm32")]
use page as back;

/// A folder of whole files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shelf(PathBuf);

impl Shelf {
    /// The folder `name` beside the client's settings; `None` in a process
    /// that has not opened them, which keeps nothing.
    #[must_use]
    pub fn beside_settings(name: &str) -> Option<Self> {
        back::beside_settings(name).map(Self)
    }

    /// The folder of the settings themselves.
    #[must_use]
    pub fn of_settings() -> Option<Self> {
        Self::beside_settings("")
    }

    /// The folder at `path`.
    #[must_use]
    pub const fn at(path: PathBuf) -> Self {
        Self(path)
    }

    /// Where it is.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.0
    }

    /// The folder `name` in this one.
    #[must_use]
    pub fn inner(&self, name: &str) -> Self {
        Self(self.0.join(name))
    }

    /// Every file in it, with its size and when it was last written.
    pub async fn list(&self) -> Vec<Kept> {
        back::list(&self.0).await
    }

    /// Whether `name` is in it: what [`read`](Self::read) cannot say of a
    /// file it did not get.
    pub async fn holds(&self, name: &str) -> bool {
        self.list().await.iter().any(|file| file.name == name)
    }

    /// The file `name`, whole. `None`: no such file, or one of more than
    /// `most` bytes, which is not read.
    pub async fn read(&self, name: &str, most: usize) -> Option<Vec<u8>> {
        back::read(&self.0, name, most).await
    }

    /// Writes the file `name`, all of it or nothing: whoever reads it
    /// meanwhile, or after a crash, finds what stood there before.
    ///
    /// # Errors
    /// Why nothing was kept.
    pub async fn write(&self, name: &str, bytes: &[u8]) -> Result<(), Refused> {
        back::write(&self.0, name, bytes).await
    }

    /// Writes `bytes` behind what the file `name` holds.
    ///
    /// # Errors
    /// Why nothing was added.
    pub async fn append(&self, name: &str, bytes: &[u8]) -> Result<(), Refused> {
        back::append(&self.0, name, bytes).await
    }

    /// Removes the file `name`, if it is there.
    pub async fn remove(&self, name: &str) {
        back::remove(&self.0, name).await;
    }

    /// Moves the file `name` into the folder `to`, where it counts as
    /// written now.
    ///
    /// # Errors
    /// Why it still lies where it did.
    pub async fn hand_over(&self, name: &str, to: &Self) -> Result<(), Refused> {
        back::hand_over(&self.0, name, &to.0).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::tasks::block_on;

    /// A folder of this test's own, gone when it is dropped.
    struct Scratch(Shelf);

    impl Scratch {
        fn new() -> Self {
            let name = format!("baylee-files-{}", uuid::Uuid::now_v7());
            Self(Shelf::at(std::env::temp_dir().join(name)))
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(self.0.path());
        }
    }

    #[test]
    fn a_file_is_written_read_added_to_moved_and_removed() {
        let scratch = Scratch::new();
        let shelf = &scratch.0;
        block_on(async {
            assert_eq!(shelf.list().await, []);
            assert_eq!(shelf.read("one", 10).await, None);
            shelf.write("one", b"abc").await.unwrap();
            shelf.append("one", b"def").await.unwrap();
            shelf.append("two", b"new").await.unwrap();
            assert_eq!(shelf.read("one", 6).await.unwrap(), b"abcdef");
            assert_eq!(shelf.read("one", 5).await, None, "too large");
            let away = shelf.inner("away");
            shelf.hand_over("one", &away).await.unwrap();
            assert_eq!(shelf.read("one", 10).await, None);
            assert_eq!(away.read("one", 10).await.unwrap(), b"abcdef");
            assert!(shelf.hand_over("one", &away).await.is_err());
            assert_eq!(away.read("one", 10).await.unwrap(), b"abcdef");
            let listed = shelf.list().await;
            assert_eq!(listed.len(), 1, "a folder is no file: {listed:?}");
            assert_eq!((listed[0].name.as_str(), listed[0].bytes), ("two", 3));
            assert!(listed[0].since_ms > 1_700_000_000_000);
            shelf.remove("two").await;
            shelf.remove("two").await;
            assert_eq!(shelf.list().await, []);
        });
    }

    #[test]
    fn a_process_that_never_opened_the_settings_has_no_folder() {
        assert_eq!(Shelf::beside_settings("records"), None);
    }
}
