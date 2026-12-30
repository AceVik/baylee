//! The shared reel, decoder policy and scene clock for the slab.
use super::{Film, Loop, Loops, Planes, VistaClock, reel};
use baylee_avif::{Backend, Hevc, Sequence};
use baylee_media::Rendition;
use bevy::prelude::*;
use std::sync::{Arc, PoisonError, atomic::Ordering};

pub(crate) fn small() -> bool {
    reel::small()
}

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

pub(crate) async fn decoder(small: bool) -> Option<Backend> {
    let slot = if small {
        Rendition::SmallAv1
    } else {
        Rendition::Av1
    };
    reel::plane_decoder(slot.dimensions()).await.ok()?
}

pub(crate) struct Movie(Film);

impl Movie {
    pub(crate) fn read(bytes: Vec<u8>, backend: Backend, slot: Rendition) -> Option<Self> {
        let limits = crate::media::bounds(slot);
        let track = match backend {
            Backend::HardwareHevc => Hevc::read(&bytes, &limits).ok()?.track,
            _ => Sequence::opaque(&bytes, &limits).ok()?,
        };
        let ticks = track.timescale.get();
        ((track.width, track.height) == slot.dimensions()
            && track.samples.len() == 144
            && Some(track.total_ticks) == ticks.checked_mul(6)
            && track
                .samples
                .iter()
                .all(|sample| sample.duration_ticks.checked_mul(24) == Some(ticks)))
        .then(|| {
            Self(Film {
                hardware_only: small() || WHOLE,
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
