//! The stream the audio device plays, and the word the game steers it with.
#[cfg(not(target_arch = "wasm32"))]
use super::recorded::{Mixer, feed::Feed};
use super::{BLOCK, ScoreRequest};
use std::sync::{
    Arc,
    atomic::{AtomicU32, Ordering},
};

/// Lock-free message from the game to the music.
#[derive(Debug, Default)]
pub struct ScoreControl(AtomicU32);

impl ScoreControl {
    /// Asks for a scene and, by its counter, for a stinger.
    pub fn set(&self, request: ScoreRequest) {
        self.0.store(request.pack(), Ordering::Relaxed);
    }

    /// The latest request.
    #[must_use]
    pub fn get(&self) -> ScoreRequest {
        ScoreRequest::unpack(self.0.load(Ordering::Relaxed))
    }
}

/// Where a [`Tune`]'s frames come from.
enum Source {
    /// Mixed in place, on the caller's thread: tests and offline renders.
    #[cfg(not(target_arch = "wasm32"))]
    Inline(Arc<ScoreControl>, Box<Mixer>),
    /// Mixed by a worker thread into a ring ([`Tune::streaming`]).
    #[cfg(not(target_arch = "wasm32"))]
    Streamed(Feed),
    /// Silence: the browser build, which plays the files without this
    /// stream, or no worker could be started.
    Silent,
}

impl Source {
    fn render(&mut self, out: &mut [[f32; 2]]) {
        match self {
            #[cfg(not(target_arch = "wasm32"))]
            Self::Inline(control, mixer) => mixer.render(control.get(), out),
            #[cfg(not(target_arch = "wasm32"))]
            Self::Streamed(feed) => feed.read(out),
            Self::Silent => out.fill([0.0; 2]),
        }
    }
}

/// The soundtrack as one endless stereo stream, silent where nothing is
/// asked for.
pub struct Tune {
    source: Source,
    ahead: Box<[[f32; 2]; BLOCK]>,
    read: usize,
    right: Option<f32>,
}

impl Default for Tune {
    fn default() -> Self {
        Self::with_control(Arc::new(ScoreControl::default()))
    }
}

impl Tune {
    fn of(source: Source) -> Self {
        Self {
            source,
            ahead: Box::new([[0.0; 2]; BLOCK]),
            read: BLOCK,
            right: None,
        }
    }

    /// The performance mixed where it is pulled: tests and offline renders.
    /// The decoder allocates, so the audio device plays [`Self::streaming`].
    #[must_use]
    #[cfg_attr(
        target_arch = "wasm32",
        allow(unused_variables, clippy::needless_pass_by_value)
    )]
    pub fn with_control(control: Arc<ScoreControl>) -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        return Self::of(Source::Inline(control, Box::default()));
        #[cfg(target_arch = "wasm32")]
        Self::of(Source::Silent)
    }

    /// The performance the audio device plays, decoded on a worker thread of
    /// its own. Pulling it allocates nothing and waits for nothing.
    #[must_use]
    #[cfg_attr(
        target_arch = "wasm32",
        allow(unused_variables, clippy::needless_pass_by_value)
    )]
    pub fn streaming(control: Arc<ScoreControl>) -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        return Self::of(Feed::spawn(control).map_or(Source::Silent, Source::Streamed));
        #[cfg(target_arch = "wasm32")]
        Self::of(Source::Silent)
    }

    /// Frames the audio thread found missing because the worker was late (0
    /// when nothing streams).
    #[must_use]
    pub fn starved(&self) -> usize {
        match &self.source {
            #[cfg(not(target_arch = "wasm32"))]
            Source::Streamed(feed) => feed.starved(),
            _ => 0,
        }
    }

    /// Renders a run of stereo frames into `out` (overwritten).
    pub fn render(&mut self, out: &mut [[f32; 2]]) {
        self.source.render(out);
    }
}

impl Iterator for Tune {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if let Some(right) = self.right.take() {
            return Some(right);
        }
        if self.read == BLOCK {
            self.source.render(&mut self.ahead[..]);
            self.read = 0;
        }
        let [left, right] = self.ahead[self.read];
        self.read += 1;
        self.right = Some(right);
        Some(left)
    }
}
