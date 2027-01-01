//! No account key or HTTP client reaches the window.
use super::{Failure, Media, Sealed, api, picture};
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
    Seal(Arc<RgbaImage>, super::edit::Edit),
    Voice(Arc<Vec<i16>>),
    Upload(Arc<Sealed>, bool),
    Download(Media),
    Delete([u8; 16]),
    Report(Media, String, Option<Arc<Vec<u8>>>),
    Copy(Arc<RgbaImage>),
    Save(Arc<RgbaImage>, std::path::PathBuf),
}

pub(super) enum Done {
    Offered,
    /// The picture and what is drawn of it.
    Prepared(RgbaImage, Image),
    Sealed(Arc<Sealed>),
    Stored(api::Stored),
    /// The sealed file, the whole picture and the line's small one.
    Opened(Arc<Vec<u8>>, RgbaImage, Image),
    Heard(Arc<Vec<u8>>, Vec<i16>),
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
#[cfg(target_arch = "wasm32")]
mod native {
    impl super::Flight {
        pub(in crate::social::media) fn start(_: &super::Handle, _: super::Work) -> Option<Self> {
            None
        }
    }
}
#[cfg(not(target_arch = "wasm32"))]
mod native;

fn prepare(answer: filepick::Answer) -> Result {
    match answer {
        filepick::Answer::Nothing => Ok(Done::Nothing),
        filepick::Answer::Chosen(bytes) => picture::pick(&bytes)
            .map(|pixels| {
                let drawn = super::sized(&pixels);
                Done::Prepared(pixels, drawn)
            })
            .ok_or(Failure::Broken),
        _ => Err(Failure::Broken),
    }
}
