//! The microphone and the loudspeaker, as the call sees them.

mod booth;
mod clock;
pub mod device;
pub mod made;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::{Duration, Instant};

use crate::tape::Tape;
pub(crate) use booth::Booth;
pub use booth::Level;
use clock::Stamp;

/// Seconds of sound a tape holds. What waits longer is no longer wanted.
const HOLDS: f64 = 0.5;
/// A loudspeaker that gets nothing fades within this many samples rather
/// than to stop with a crack.
const FADE: f32 = 0.985;

/// Which devices a call uses. None is what the system prefers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Wish {
    /// The microphone.
    pub heard: Option<String>,
    /// The loudspeaker.
    pub played: Option<String>,
}

/// What a microphone gives: one channel, at its own rate.
pub struct Heard {
    tape: Tape,
    stamp: Stamp,
    began: Instant,
    pub(crate) rate: u32,
}

impl Heard {
    /// Of a device with this rate.
    #[must_use]
    pub fn new(rate: u32, began: Instant) -> Self {
        Self {
            tape: Tape::new((f64::from(rate) * HOLDS) as usize),
            stamp: Stamp::default(),
            began,
            rate,
        }
    }

    /// The device's side: it heard this.
    pub fn take(&self, sound: impl IntoIterator<Item = f32>) {
        self.take_at(sound, self.began.elapsed());
    }

    fn take_at(&self, sound: impl IntoIterator<Item = f32>, at: Duration) {
        self.stamp.add(self.tape.push(sound), at);
    }
}

/// What a loudspeaker plays, and what it did play.
pub struct Played {
    tape: Tape,
    echo: Tape,
    stamp: Stamp,
    began: Instant,
    pub(crate) rate: u32,
    /// The most samples it asked for at once.
    block: AtomicU32,
    /// The fewest that were left over since somebody looked.
    left: AtomicU32,
    /// How many it asked for since then and did not get.
    short: AtomicU32,
    /// The last sample, for the fade.
    last: AtomicU32,
}

impl Played {
    /// On a device with this rate.
    #[must_use]
    pub fn new(rate: u32, began: Instant) -> Self {
        Self {
            tape: Tape::new((f64::from(rate) * HOLDS) as usize),
            echo: Tape::new((f64::from(rate) * HOLDS) as usize),
            stamp: Stamp::default(),
            began,
            rate,
            block: AtomicU32::new(0),
            left: AtomicU32::new(u32::MAX),
            short: AtomicU32::new(0),
            last: AtomicU32::new(0),
        }
    }

    /// The device's side: it plays so many samples now.
    pub fn give(&self, samples: usize, put: impl FnMut(f32)) {
        self.give_at(samples, put, self.began.elapsed());
    }

    fn give_at(&self, samples: usize, mut put: impl FnMut(f32), at: Duration) {
        let mut last = f32::from_bits(self.last.load(Ordering::Relaxed));
        let mut told = 0;
        let found = self.tape.pull(samples, |sample| {
            last = sample;
            told += self.echo.push([sample]);
            put(sample);
        });
        for _ in found..samples {
            last *= FADE;
            told += self.echo.push([last]);
            put(last);
        }
        self.last.store(last.to_bits(), Ordering::Relaxed);
        self.block.fetch_max(samples as u32, Ordering::Relaxed);
        self.left
            .fetch_min(self.tape.len() as u32, Ordering::Relaxed);
        self.short
            .fetch_add((samples - found) as u32, Ordering::Relaxed);
        self.stamp.add(told, at);
    }
}

/// The devices of a call while it runs. What could not be had is missing.
#[derive(Clone, Default)]
pub struct Devices {
    /// The microphone.
    pub heard: Option<Arc<Heard>>,
    /// The loudspeaker.
    pub played: Option<Arc<Played>>,
}

/// What brings the devices. All of it is asked on one thread of its own,
/// since a device may take its time.
pub trait Sound {
    /// Switches the devices on. Dropping [`Sound`] or [`Sound::close`]
    /// switches them off.
    fn open(&mut self, wish: &Wish) -> Devices;

    /// Whether the devices are still those that [`Sound::open`] would bring.
    fn stands(&mut self, wish: &Wish) -> bool;

    /// Switches them off.
    fn close(&mut self);
}

impl Sound for Box<dyn Sound> {
    fn open(&mut self, wish: &Wish) -> Devices {
        (**self).open(wish)
    }

    fn stands(&mut self, wish: &Wish) -> bool {
        (**self).stands(wish)
    }

    fn close(&mut self) {
        (**self).close();
    }
}

/// A flag a device's thread sets when the device is gone.
pub(crate) type Gone = Arc<AtomicBool>;
