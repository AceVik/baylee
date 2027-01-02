//! No account key or HTTP client reaches the window.
use super::pictures::Cut;
use super::{Cipher, Failure, Media, Sealed, Spot, api};
use crate::{filepick, lobby::central::Handle};
use bevy::image::Image;
use image::RgbaImage;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, AtomicU32, Ordering},
    mpsc,
};

pub(super) enum Work {
    Probe,
    Pick(filepick::Answer),
    Drop(std::path::PathBuf),
    Paste,
    /// The chosen file, and what is kept of it.
    Seal(Arc<Vec<u8>>, Cut),
    Voice(Arc<Vec<i16>>),
    /// A part of a video on the disk: where it begins and how long it is, in
    /// milliseconds.
    Film(Arc<std::path::PathBuf>, (u32, u32)),
    Upload(Arc<Sealed>, bool),
    /// A file, and where it may be kept.
    Download(Media, Option<Spot>),
    Delete([u8; 16]),
    Report(Media, String, Option<Cipher>),
    Copy(Arc<RgbaImage>),
    Save(Arc<RgbaImage>, std::path::PathBuf),
    /// A film or a video as it came, from its sealed bytes.
    Keep(Media, Cipher, std::path::PathBuf),
}

pub(super) enum Done {
    Offered,
    /// The chosen file, its first frame and what is drawn of that, and
    /// whether there are more.
    Prepared(Arc<Vec<u8>>, RgbaImage, Image, bool),
    /// The chosen file is a video, and here it is.
    Film(std::path::PathBuf),
    Sealed(Arc<Sealed>),
    Stored(api::Stored),
    /// The sealed file and the line's small picture.
    Opened(Cipher, Image),
    Heard(Cipher, Vec<i16>),
    Deleted,
    Reported,
    Exported,
    Nothing,
}

type Result = std::result::Result<Done, Failure>;

#[derive(Default)]
struct State {
    stop: AtomicBool,
    sent: AtomicU32,
    total: AtomicU32,
}

/// One piece of work on its way. Dropping it ends that.
pub(super) struct Flight {
    state: Arc<State>,
    receive: Mutex<mpsc::Receiver<Result>>,
}

impl Drop for Flight {
    fn drop(&mut self) {
        self.state.stop.store(true, Ordering::Release);
    }
}

impl Flight {
    pub fn poll(&self) -> Option<Result> {
        match self.receive.lock().ok()?.try_recv() {
            Ok(answer) => Some(answer),
            Err(mpsc::TryRecvError::Disconnected) => Some(Err(Failure::Broken)),
            Err(mpsc::TryRecvError::Empty) => None,
        }
    }

    pub fn progress(&self) -> (u32, u32) {
        (
            self.state.sent.load(Ordering::Relaxed),
            self.state.total.load(Ordering::Relaxed),
        )
    }
}

// PLATFORM(browser): Central offers binary routes to installed clients only.
#[cfg_attr(target_arch = "wasm32", path = "worker/page.rs")]
mod native;
#[cfg(feature = "dev-control")]
pub(super) use native::apart;
pub(super) use native::{Reel, video as reader, whole};

pub use native::{
    helper_if_asked,
    video::{VIDEO_FLAG, video_helper_if_asked},
};

/// Starts this executable again as the process that reads picture files.
pub const FLAG: &str = "--chat-picture";
