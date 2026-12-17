//! Only the two offline gallery fixtures sample uploads. A probe observes
//! bytes written to the render queue, never a tick or a decoded-but-late frame.

use super::super::Library;
use bevy::prelude::*;
use sha2::{Digest, Sha256};
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

const STOPPED: u64 = 0;
const WAITING: u64 = 1;

fn sample(pixels: &[u8]) -> u64 {
    let mut hash = Sha256::new();
    for block in pixels.chunks(4096) {
        hash.update(&block[..block.len().min(16)]);
    }
    let bytes: [u8; 32] = hash.finalize().into();
    u64::from_le_bytes(bytes.as_chunks::<8>().0[0]).max(2)
}

#[derive(Clone, Default)]
pub(super) struct Probe(Arc<AtomicU64>);

impl Probe {
    pub(super) fn start(&self) -> Self {
        self.0.store(WAITING, Ordering::Relaxed);
        self.clone()
    }

    pub(super) fn stop(&self) {
        self.0.store(STOPPED, Ordering::Relaxed);
    }

    pub(super) fn record(&self, pixels: &[u8]) {
        let hash = sample(pixels);
        // A previous render may complete after the main world has stopped.
        let _ = self
            .0
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |old| {
                (old != STOPPED).then_some(hash)
            });
    }
}

impl Library {
    pub(in crate::lobby::advent) fn probe_uploads(&mut self, id: AssetId<Image>) {
        if let Some(clip) = self.clips.0.iter_mut().find(|c| c.id == id) {
            clip.probe = Some(Probe::default());
        }
    }

    pub(in crate::lobby::advent) fn local_frame(&self, id: AssetId<Image>, poster: &[u8]) -> u64 {
        let hash = self
            .clips
            .0
            .iter()
            .find(|c| c.id == id)
            .and_then(|clip| clip.probe.as_ref())
            .map_or(STOPPED, |probe| probe.0.load(Ordering::Relaxed));
        if hash <= WAITING {
            sample(poster)
        } else {
            hash
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_live_queue_write_reports_motion() {
        let probe = Probe::default();
        let active = probe.start();
        assert_eq!(probe.0.load(Ordering::Relaxed), WAITING);
        active.record(&[4; 48]);
        assert_eq!(probe.0.load(Ordering::Relaxed), sample(&[4; 48]));
        active.stop();
        active.record(&[5; 48]);
        assert_eq!(probe.0.load(Ordering::Relaxed), STOPPED);
    }
}
