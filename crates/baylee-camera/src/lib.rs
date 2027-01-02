//! The cameras of this machine: which there are, and the newest picture of
//! one of them, for a call.
//!
//! | What | Where |
//! | --- | --- |
//! | The cameras and what they can do | [`list`], [`Watch`] |
//! | Whether this program may use them | [`permission`] |
//! | A camera that runs | [`open`], [`Stream`] |
//! | One picture, as an encoder takes it | [`Picture`] |
//!
//! ```no_run
//! let camera = baylee_camera::list().remove(0);
//! let stream = baylee_camera::open(&camera.id, baylee_camera::Wish::default())?;
//! while stream.ended().is_none() {
//!     if let Some(picture) = stream.newest() {
//!         println!("{} x {}", picture.wide, picture.high);
//!     }
//! }
//! # Ok::<(), baylee_camera::Refused>(())
//! ```
//!
//! A camera has a thread of its own, which opens it, waits for its pictures
//! and switches it off. Only the newest picture is kept: in a call an old one
//! is worth nothing, and a queue would only make everything later. What the
//! driver delivers is made NV12 and nothing else: the picture keeps its size
//! and the numbers keep their meaning, which [`Colours`] tells.
//!
//! | System | By | What it delivers |
//! | --- | --- | --- |
//! | Linux | V4L2 | NV12, YU12, YUYV, UYVY, MJPEG |
//! | macOS | `AVFoundation` | NV12, which it makes of everything itself |
//! | Windows | Media Foundation | NV12, I420, YUY2, UYVY, MJPG |
//!
//! [`list`] and [`open`] ask the system and may take a while, [`open`] as
//! long as somebody thinks about the system's question. Neither belongs on
//! the thread that draws.

// PLATFORM(browser): a page asks its browser for a camera, which hands the
// pictures to its own encoder.
#![cfg(not(target_arch = "wasm32"))]
#![deny(unsafe_code)]
// Sizes and paces of pictures, far below where an `f32` rounds.
#![allow(clippy::cast_precision_loss)]
// PLATFORM(mobile): nothing opens a camera there, so the way from a
// driver to a picture is only tested. macOS lays NV12 down itself.
#![cfg_attr(not(any(target_os = "linux", target_os = "windows")), allow(dead_code))]

#[cfg(target_os = "macos")]
mod apple;
mod desk;
mod jpeg;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "windows")]
mod microsoft;
mod modes;
mod picture;
mod pixels;
mod shelf;
#[cfg(test)]
mod speed;
// PLATFORM-TODO(android): Camera2, by the NDK or by the activity, which also
// has to ask for the permission.
// PLATFORM-TODO(ios): AVFoundation as on macOS, and which way the phone is held.
#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
#[path = "none.rs"]
mod system;
mod worker;

use std::{sync::Arc, time::Duration};

pub use picture::{Colours, Matrix, Picture, Plane, Turned};

#[cfg(target_os = "macos")]
use apple as system;
#[cfg(target_os = "linux")]
use linux as system;
#[cfg(target_os = "windows")]
use microsoft as system;
use shelf::Shelf;

/// A camera of this machine.
#[derive(Clone, Debug, PartialEq)]
pub struct Camera {
    /// Its name for [`open`]: the same after a restart, as long as it stays at
    /// its socket, and for some cameras at another one too.
    pub id: String,
    /// What the system calls it.
    pub name: String,
    /// Where it looks.
    pub facing: Facing,
    /// What it can do, the largest first. Empty if the system does not say
    /// before this program may use it.
    pub modes: Vec<Mode>,
}

/// Where a camera looks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Facing {
    /// At whoever looks at the screen.
    Front,
    /// Away from them.
    Back,
    /// The system does not say, as with every camera on a cable.
    #[default]
    Unknown,
}

/// One thing a camera can do.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mode {
    /// Pixels in a line.
    pub wide: u32,
    /// Lines.
    pub high: u32,
    /// Pictures in a second.
    pub pace: f32,
    /// Its pictures come as JPEGs, which cost a little quality and time.
    pub packed: bool,
}

/// What a picture should be. The camera's best mode within it is taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wish {
    /// The most pixels of the shorter side: 1080 for 1920 by 1080. Nothing
    /// is larger than 3840 by 2160.
    pub side: u32,
    /// Pictures in a second.
    pub pace: u32,
}

impl Default for Wish {
    /// As large as it gets, thirty times a second.
    fn default() -> Self {
        Self {
            side: 2160,
            pace: 30,
        }
    }
}

/// Why there is no picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Refused {
    /// There is no camera with this name.
    #[error("there is no such camera")]
    Missing,
    /// Another program uses it.
    #[error("another program uses the camera")]
    Busy,
    /// The person or the system said no.
    #[error("this program may not use the camera")]
    Denied,
    /// It was there and is not any more.
    #[error("the camera is gone")]
    Lost,
    /// Something the camera or its driver does not do.
    #[error("the camera does not work: {what} ({code})")]
    Failed {
        /// What was asked of it.
        what: &'static str,
        /// The system's number for what went wrong, or 0.
        code: i32,
    },
}

impl Refused {
    pub(crate) const fn failed(what: &'static str, code: i32) -> Self {
        Self::Failed { what, code }
    }
}

/// Whether this program may use cameras.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Permission {
    /// It may, or nobody has to be asked.
    Given,
    /// Nobody was asked yet. [`open`] does.
    Unasked,
    /// It may not, and only the system's settings change that.
    Denied,
}

/// What became of a camera's pictures.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Count {
    /// All the camera sent.
    pub came: u64,
    /// Those nobody took before the next one came.
    pub skipped: u64,
    /// Those that came broken.
    pub spoilt: u64,
}

/// The cameras there are now. Switches none of them on.
pub fn list() -> Vec<Camera> {
    system::list()
}

/// Whether this program may use cameras, without asking anybody.
pub fn permission() -> Permission {
    system::permission()
}

/// Opens the camera of this name and waits until it runs. The system may ask
/// the person first, and this waits for the answer.
///
/// # Errors
///
/// Why there will be no pictures. Windows may say so only when the first one
/// should have come: [`Stream::ended`] has it then.
pub fn open(id: &str, wish: Wish) -> Result<Stream, Refused> {
    Stream::start::<system::Source>(id, wish)
}

/// Waits until every camera whose [`Stream`] was dropped is off, and says
/// whether they are. Only for whoever ends the program or wants to be sure.
pub fn closed(most: Duration) -> bool {
    worker::closed(most)
}

/// A camera that runs. Dropping it switches the camera and its light off.
pub struct Stream {
    // First, so that it is told to stop before anything else goes.
    worker: worker::Worker,
    shelf: Arc<Shelf>,
}

impl Stream {
    fn start<S: worker::Source>(id: &str, wish: Wish) -> Result<Self, Refused> {
        let shelf = Shelf::new();
        let worker = worker::Worker::start::<S>(id, wish, &shelf)?;
        Ok(Self { worker, shelf })
    }

    /// The newest picture, if there is one nobody took yet. Never waits.
    pub fn newest(&self) -> Option<Picture> {
        self.shelf.take()
    }

    /// The same, but waits up to `most` for a picture to come. For a thread
    /// that has nothing else to do, as an encoder's.
    pub fn next(&self, most: Duration) -> Option<Picture> {
        self.shelf.wait(most)
    }

    /// Asks for other pictures from now on. Where the best mode stays the
    /// same the camera runs on. Otherwise it has to start anew, for which
    /// most need some tenths of a second: keep showing the last picture.
    pub fn wish(&self, wish: Wish) {
        self.worker.wish(wish);
    }

    /// What the camera does at the moment.
    pub fn mode(&self) -> Mode {
        self.shelf.mode()
    }

    /// What became of the pictures so far.
    pub fn count(&self) -> Count {
        self.shelf.count()
    }

    /// Why no more pictures come, if it is so.
    pub fn ended(&self) -> Option<Refused> {
        self.shelf.ended()
    }
}

/// Tells when cameras come and go.
pub struct Watch(system::Watch);

impl Watch {
    /// From now on.
    #[must_use]
    pub fn new() -> Self {
        Self(system::Watch::new())
    }

    /// Whether [`list`] may say something else than when this was last asked.
    /// Costs next to nothing, so it may be asked for every frame.
    pub fn changed(&mut self) -> bool {
        self.0.changed()
    }
}

impl Default for Watch {
    fn default() -> Self {
        Self::new()
    }
}
