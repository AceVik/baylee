//! What reads videos here: a process of its own on a desktop, a thread on a
//! phone and in a test.
use baylee_client_core::social::media::Media;
pub use baylee_video::apart::{Facts, Heard, Picture, Place, Show, Tile};
use std::{
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
};

/// Starts this executable again as the process that reads videos.
pub const VIDEO_FLAG: &str = baylee_video::apart::FLAG;

/// Whether this process was started to read or make one. It has done so then.
#[must_use]
pub fn video_helper_if_asked() -> bool {
    baylee_video::apart::helper_if_asked(crate::portraits::helper::step_aside)
}

/// A phone starts no second process, and a test is another program.
pub(crate) const PLACE: Place = if cfg!(any(test, target_os = "android", target_os = "ios")) {
    Place::Thread
} else {
    Place::Process
};

/// Plays a received video from its sealed bytes.
pub fn received(media: Media, cipher: Arc<Vec<u8>>, room: (u32, u32)) -> Option<Show> {
    Show::received(move || media.open(cipher.as_slice()), room, PLACE)
}

/// What a look into a chosen file finds.
pub enum Found {
    Facts(Facts),
    Tile(Tile),
}

/// Looks into a file the player chose. Dropping it ends that.
pub struct Strip {
    stop: Arc<AtomicBool>,
    found: Mutex<mpsc::Receiver<Found>>,
}

impl Drop for Strip {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
    }
}

impl Strip {
    /// Asks what it is, and for so many pictures of it, so high at most.
    pub fn of(path: PathBuf, tiles: (u32, u32)) -> Option<Self> {
        let stop = Arc::<AtomicBool>::default();
        let (send, found) = mpsc::channel();
        let ended = stop.clone();
        std::thread::Builder::new()
            .name("chat video strip".into())
            .spawn(move || {
                let end = move || ended.load(Ordering::Acquire);
                let facts = |facts| drop(send.send(Found::Facts(facts)));
                let tile = |tile| drop(send.send(Found::Tile(tile)));
                baylee_video::apart::look(path, tiles, end, PLACE, facts, tile)
            })
            .ok()?;
        Some(Self {
            stop,
            found: Mutex::new(found),
        })
    }

    /// The next thing it found; an error once there is nothing more to come.
    pub fn next(&self) -> Result<Option<Found>, ()> {
        match self.found.lock().map_err(drop)?.try_recv() {
            Ok(found) => Ok(Some(found)),
            Err(mpsc::TryRecvError::Empty) => Ok(None),
            Err(mpsc::TryRecvError::Disconnected) => Err(()),
        }
    }
}
