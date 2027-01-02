//! A moving picture's frames in their time.

use super::super::Cipher;
use super::apart::{self, Apart, File, Order, Shot};
use baylee_client_core::social::media::Media;
use image::RgbaImage;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

/// Frames that wait for their time. The process that makes them rests while
/// there are that many.
const AHEAD: usize = 2;
/// A film that is further behind than this goes on from where it is.
const LATE: Duration = Duration::from_millis(250);

/// A film that plays. Dropping it ends the process behind it.
pub(crate) struct Reel {
    shots: Mutex<mpsc::Receiver<((u32, u32), Shot)>>,
    /// When the frame on the glass has stood its time.
    due: Option<Duration>,
}

impl Reel {
    /// Plays a received film from its sealed bytes, no side longer than
    /// `side`.
    pub fn received(media: Media, cipher: Cipher, side: u32) -> Option<Self> {
        let order = Order::show(&media.description, side);
        Self::start(order, move || cipher.open(&media))
    }

    /// Plays a file the player chose.
    pub fn chosen(file: Arc<Vec<u8>>) -> Option<Self> {
        Self::start(Order::Open, move || Some(file))
    }

    /// Starts the frames of `order`. `file` is asked for the bytes on a
    /// thread of its own, where they can be deciphered.
    fn start<F: File>(
        order: Order,
        file: impl FnOnce() -> Option<F> + Send + 'static,
    ) -> Option<Self> {
        let (send, shots) = mpsc::sync_channel(AHEAD);
        std::thread::Builder::new()
            .name("chat film".into())
            .spawn(move || {
                let mut apart = Apart::start(order, file()?, || false)?;
                let (size, _) = apart.head(None)?;
                while let Some(shot) = apart.shot(size) {
                    send.send((size, shot)).ok()?;
                }
                Some(())
            })
            .ok()?;
        Some(Self {
            shots: Mutex::new(shots),
            due: None,
        })
    }

    /// The frame that is due at `now`, if it is not the one on the glass.
    pub fn next(&mut self, now: Duration) -> Option<((u32, u32), Vec<u8>)> {
        let shots = self.shots.get_mut().ok()?;
        let mut shown = None;
        while self.due.is_none_or(|due| now >= due) {
            let Ok((size, shot)) = shots.try_recv() else {
                break;
            };
            let from = self
                .due
                .filter(|due| now.saturating_sub(*due) < LATE)
                .unwrap_or(now);
            self.due = Some(from + Duration::from_millis(shot.ms.into()));
            shown = Some((size, shot.rgba));
        }
        shown
    }
}

/// All of a received picture, of a film its first frame.
pub(crate) fn whole(media: &Media, cipher: &Cipher) -> Option<RgbaImage> {
    let order = Order::show(&media.description, u32::MAX);
    Some(apart::first(order, cipher.open(media)?, || false)?.0)
}
