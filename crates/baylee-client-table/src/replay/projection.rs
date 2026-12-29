//! Where a tape is made: beside the frames, on a thread where there is one
//! and between two frames in a page.
use baylee_client_core::replay::{Header, Perspective, Tape, Verify};
use std::sync::atomic::{AtomicBool, AtomicU8};
use std::sync::{Arc, mpsc::Sender};

// PLATFORM(browser): a page has no thread to give away, so the work shares its one with the frames.
#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(target_arch = "wasm32")]
mod page;
#[cfg(any(
    test,
    all(feature = "embedded-host", not(target_arch = "wasm32")),
    target_os = "android",
    target_os = "ios"
))]
pub use native::here;
#[cfg(not(target_arch = "wasm32"))]
pub use native::{apart, read};
#[cfg(target_arch = "wasm32")]
pub use page::{apart, read};

#[cfg(any(
    test,
    feature = "embedded-host",
    target_arch = "wasm32",
    target_os = "android",
    target_os = "ios"
))]
pub use baylee_engine_local::replay::project;

/// A record to be played again.
pub struct Work {
    /// The record's lines.
    pub record: Arc<Vec<u8>>,
    /// What each seat is called.
    pub names: Vec<String>,
    /// The tape's first line.
    pub header: Header,
    /// Whose tape it is.
    pub perspective: Perspective,
    /// What a failing check does.
    pub verify: Verify,
    /// How far it is, in percent.
    pub progress: Arc<AtomicU8>,
    /// Set when nobody waits for it any more.
    pub cancel: Arc<AtomicBool>,
}

/// Where the tape goes, or why there is none.
pub type Answer = Sender<Result<Tape, String>>;
