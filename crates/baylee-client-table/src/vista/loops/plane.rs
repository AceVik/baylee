//! The shared reel, decoder policy and scene clock for the slab.
use super::{Film, Loop, Loops, Planes, VistaClock, reel};
use baylee_avif::{Backend, Bounds, Hevc, Sequence};
use bevy::prelude::*;
use std::sync::{Arc, PoisonError, atomic::Ordering};

const LIMITS: Bounds = Bounds {
    max_bytes: 4 * 1024 * 1024,
    max_side: 1280,
    pixel_limit: 1280 * 720,
    max_duration_ms: 10_000,
    max_samples: 300,
    exact_side: None,
};

pub(crate) const WHOLE: bool = reel::WHOLE;

/// Use the same delivery worker on desktop and the page's asynchronous
/// executor where there is no thread to park.
pub(crate) fn load(
    work: impl FnOnce() -> std::pin::Pin<Box<dyn Future<Output = ()>>> + Send + 'static,
) {
    if let Err(error) = reel::background(work) {
        warn!("Cannot start plane loader: {error}");
    }
}

pub(crate) async fn decoder() -> Option<Backend> {
    let choice = reel::rendition().await.ok()?;
    if (choice.small || WHOLE) && choice.backend == Backend::SoftwareAv1 {
        return None;
    }
    Some(choice.backend)
}

pub(crate) struct Movie(Film);

impl Movie {
    pub(crate) fn read(bytes: Vec<u8>, backend: Backend) -> Option<Self> {
        let track = match backend {
            Backend::HardwareHevc => Hevc::read(&bytes, &LIMITS).ok()?.track,
            _ => Sequence::read(&bytes, &LIMITS).ok()?.colour,
        };
        (track.width == 1280
            && track.height == 720
            && !track.samples.is_empty()
            && track.total_ticks > 0)
            .then(|| {
                Self(Film {
                    bytes: bytes.into(),
                    backend,
                    track,
                })
            })
    }
}

impl Loops {
    pub(super) fn table_film(&self) -> Option<Arc<Loop>> {
        self.table
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub(crate) fn project(&self, movie: Option<Movie>) {
        let mut slot = self.table.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(old) = slot.take() {
            old.active.store(false, Ordering::Release);
            old.reel.wake();
        }
        *slot = movie.and_then(|m| Loop::start(false, m.0, super::KEEP));
    }

    pub(crate) fn table_frame(
        &self,
        images: &mut ResMut<Assets<Image>>,
        clock: VistaClock,
        visible: bool,
    ) -> Option<Planes> {
        let lp = self.table_film()?;
        let running = visible
            && clock.energy
            && !lp.failed.load(Ordering::Acquire)
            && !lp.late.load(Ordering::Acquire);
        lp.hold(running, images);
        let was = lp.active.swap(running, Ordering::AcqRel);
        super::advance_playhead(&lp, running, was, clock.nanos);
        if was != running {
            lp.reel.wake();
        }
        if running && lp.showing() {
            lp.planes()
        } else {
            None
        }
    }
}
