//! Devices that are none: somebody hums into the microphone, and whoever
//! wants to may listen at the loudspeaker. For tests, and for a real call
//! between clients that nobody sits at.

#![expect(clippy::cast_precision_loss, reason = "a second of sound")]

use std::f32::consts::TAU;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use super::{Devices, Heard, Played, Sound, Wish};

const RATE: u32 = 48_000;
const BLOCK: u32 = 480;

type Ear = dyn FnMut(f32) + Send;

/// One pair of them, which a thread moves along.
pub struct Made {
    pitch: f32,
    off: f64,
    ear: Option<Arc<Mutex<Ear>>>,
    over: Option<Arc<AtomicBool>>,
}

impl Made {
    /// A voice with this pitch, a whole number, in devices whose clock is off
    /// by so many millionths, as those of real ones are.
    #[must_use]
    pub fn new(pitch: u16, off: f64) -> Self {
        Self {
            pitch: f32::from(pitch),
            off,
            ear: None,
            over: None,
        }
    }

    /// With somebody at the loudspeaker.
    #[must_use]
    pub fn heard_by(mut self, ear: impl FnMut(f32) + Send + 'static) -> Self {
        self.ear = Some(Arc::new(Mutex::new(ear)));
        self
    }
}

/// The voice at a moment of any second. It has five tones and swells, so that
/// nothing takes it for a noise.
fn voice(pitch: f32, time: f32) -> f32 {
    let swell = 0.5 + 0.5 * (time * 3.0 * TAU).sin();
    (1..6u8)
        .map(|tone| (time * pitch * f32::from(tone) * TAU).sin() / f32::from(tone))
        .sum::<f32>()
        * swell
        * 0.15
}

impl Sound for Made {
    fn open(&mut self, _: &Wish) -> Devices {
        self.close();
        let began = Instant::now();
        let heard = Arc::new(Heard::new(RATE, began));
        let played = Arc::new(Played::new(RATE, began));
        let over = Arc::new(AtomicBool::new(false));
        self.over = Some(over.clone());
        let (to, from, ear) = (heard.clone(), played.clone(), self.ear.clone());
        let pitch = self.pitch;
        let block = f64::from(BLOCK) / f64::from(RATE) * (1.0 + self.off * 1e-6);
        std::thread::spawn(move || {
            // As the system lets a real device's.
            crate::first::go();
            let mut count = 0_u32;
            while !over.load(Ordering::Relaxed) {
                let due = began + Duration::from_secs_f64(f64::from(count) * block);
                std::thread::sleep(due.saturating_duration_since(Instant::now()));
                let begin = count % (RATE / BLOCK) * BLOCK;
                to.take((begin..begin + BLOCK).map(|at| voice(pitch, at as f32 / RATE as f32)));
                let mut ear = ear
                    .as_deref()
                    .map(|ear| ear.lock().unwrap_or_else(PoisonError::into_inner));
                from.give(BLOCK as usize, |sample| {
                    if let Some(ear) = &mut ear {
                        ear(sample);
                    }
                });
                count += 1;
            }
        });
        Devices {
            heard: Some(heard),
            played: Some(played),
        }
    }

    fn stands(&mut self, _: &Wish) -> bool {
        self.over.is_some()
    }

    fn close(&mut self) {
        if let Some(over) = self.over.take() {
            over.store(true, Ordering::Relaxed);
        }
    }
}

impl Drop for Made {
    fn drop(&mut self) {
        self.close();
    }
}
