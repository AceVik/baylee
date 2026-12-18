//! Project public events through the camera that drew the table. Preserve
//! the stereo image of the masters: lower only the far ear by at most
//! 2.5 dB. Nothing is collapsed to mono, amplified or delayed.

use super::bank::Clip;
use crate::{Duel, table::Lens};
use baylee_client_core::cue::{Beat, Cue, Origin};
use baylee_client_core::layout::PileKind;
use bevy::audio::{ChannelCount, Decodable, Sample, SampleRate, Source};
use bevy::prelude::*;
use std::time::Duration;

/// Nine positions bound the number of cached playback handles even while
/// the camera moves. Each points into the same embedded recording.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(super) struct Pan(i8);

impl Pan {
    pub(super) fn on_table(beat: Beat, duel: &Duel, lens: Option<&Lens>, text: f32) -> Self {
        let Some(lens) = lens else {
            return Self::default();
        };
        let at = match beat.origin {
            Origin::Impact { x, z } => lens.project_world(Vec3::new(x, crate::table::TABLE_Y, z)),
            Origin::Seat(player) => {
                let Some(slot) = duel.layout.as_ref().and_then(|l| l.shown(player)) else {
                    return Self::default();
                };
                let anchor = if beat.life == 0 {
                    None
                } else {
                    crate::hud::seatbar::attached::life_anchor(duel, player, lens, text)
                };
                anchor.or_else(|| lens.project(slot.center))
            }
            Origin::Centre if beat.cue == Cue::CardDrawn => duel
                .layout
                .as_ref()
                .and_then(|l| l.local())
                .filter(|slot| !slot.parked)
                .and_then(|slot| lens.project(slot.pile_center(PileKind::Library))),
            Origin::Centre => None,
        };
        at.map_or_else(Self::default, |p| Self::at(p.x, lens.window().x))
    }

    pub(super) fn at(x: f32, width: f32) -> Self {
        if width <= 0.0 || !width.is_finite() || !x.is_finite() {
            return Self::default();
        }
        // The rounded value is bounded to -4..=4 even on a camera visit.
        Self(((x / width).clamp(0.0, 1.0) * 8.0 - 4.0).round() as i8)
    }

    fn gains(self) -> [f32; 2] {
        let offset = f32::from(self.0) * (0.25 / 4.0);
        [1.0 - offset.max(0.0), 1.0 + offset.min(0.0)]
    }
}

/// A view into a trusted, embedded 44.1 kHz PCM16 stereo master. The bank
/// tests verify the exact WAV header and payload of every recording.
#[derive(Asset, TypePath, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(crate) struct Recording(pub(super) Clip, pub(super) Pan);

impl Decodable for Recording {
    type Decoder = Frames;

    fn decoder(&self) -> Frames {
        let samples = self.0.wav()[44..].as_chunks::<2>().0;
        Frames {
            samples,
            cursor: 0,
            gain: self.1.gains().map(|g| g / 32768.0),
        }
    }
}

/// No file IO, decoding allocations, copies or locks on the audio thread.
pub(crate) struct Frames {
    samples: &'static [[u8; 2]],
    cursor: usize,
    gain: [f32; 2],
}

impl Iterator for Frames {
    type Item = Sample;

    fn next(&mut self) -> Option<Sample> {
        let value = i16::from_le_bytes(*self.samples.get(self.cursor)?);
        let gain = self.gain[self.cursor & 1];
        self.cursor += 1;
        Some(f32::from(value) * gain)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = self.samples.len() - self.cursor;
        (left, Some(left))
    }
}

impl Source for Frames {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        ChannelCount::new(2).unwrap_or(ChannelCount::MIN)
    }

    fn sample_rate(&self) -> SampleRate {
        SampleRate::new(44_100).unwrap_or(SampleRate::MIN)
    }

    fn total_duration(&self) -> Option<Duration> {
        Some(Duration::from_secs_f64(
            self.samples.len() as f64 / 88_200.0,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::table::{CameraRig, Canvas};
    use baylee_client_core::layout::TableLayout;
    use baylee_core::ids::PlayerId;

    #[test]
    fn a_draw_comes_from_the_library_and_hits_follow_the_camera() {
        let seats = [PlayerId::new(0), PlayerId::new(1)];
        let layout = TableLayout::new(&seats, 16.0 / 9.0, Some(seats[0]));
        let canvas = Canvas::hud(Vec2::new(1920.0, 1080.0));
        let lens = Lens::new(CameraRig::home(&layout, canvas), canvas.window);
        let duel = Duel {
            layout: Some(layout),
            ..default()
        };
        let pan = |beat| Pan::on_table(beat, &duel, Some(&lens), 1.0).0;
        assert!(pan(Beat::once(Cue::CardDrawn)) > 0);
        assert_eq!(pan(Beat::once(Cue::ClockLow)), 0);
        let hit = |x| Beat {
            origin: Origin::Impact { x, z: 0.0 },
            ..Beat::once(Cue::FirstStrike)
        };
        assert!(pan(hit(-4.0)) < 0);
        assert!(pan(hit(4.0)) > 0);
        assert_eq!(Pan::on_table(hit(4.0), &duel, None, 1.0), Pan::default());
        assert_eq!(Pan::at(1.0, 0.0), Pan::default());
        assert_eq!(Pan::at(f32::NAN, 100.0), Pan::default());
    }

    #[test]
    fn balance_cannot_amplify_a_sample_or_change_duration() {
        for &clip in Clip::ALL {
            let centre = Recording(clip, Pan::default()).decoder();
            let left = Recording(clip, Pan::at(-15.0, 100.0)).decoder();
            let right = Recording(clip, Pan::at(145.0, 100.0)).decoder();
            assert_eq!(centre.size_hint(), right.size_hint());
            assert_eq!(centre.total_duration(), left.total_duration());
            for (i, ((c, l), r)) in centre.zip(left).zip(right).enumerate() {
                let (near, far) = if i % 2 == 0 { (l, r) } else { (r, l) };
                assert!((near - c).abs() < 1e-6);
                assert!((far - c * 0.75).abs() < 1e-6);
            }
        }
    }
}
