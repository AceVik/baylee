//! Coarse readings for the optional system attachment of a manual report.
//! No timestamps, image names, raw sequence, device IDs or memory addresses.
use serde::{Deserialize, Serialize};

/// A summary frozen before the report UI and the screenshot can affect it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Runtime {
    /// Recent real frame intervals, including deliberate frame caps.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frames: Option<FrameStats>,
    /// Accounted card art only. This is not a GPU memory reading.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_textures: Option<CardTextures>,
    /// Whether content avoids a horizontal or vertical inset on a phone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub safe_margins_xy: Option<[bool; 2]>,
}

/// Recent frame times rounded to whole units.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FrameStats {
    /// Number of sampled frames.
    pub samples: usize,
    /// Frames per second across the whole sample.
    pub fps: u32,
    /// Nearest-rank 95th percentile in milliseconds.
    pub p95_ms: u32,
    /// Frames that took at least 50 ms.
    pub at_least_50_ms: usize,
}

impl FrameStats {
    /// Bound both the native history and the optional report's calculation.
    pub const WINDOW: usize = 240;

    /// Millisecond intervals, oldest to newest. A gap over two seconds
    /// breaks the sample, as after a phone resumes from the background.
    #[must_use]
    pub fn from_millis(intervals: impl Iterator<Item = f64>) -> Option<Self> {
        let mut recent = std::collections::VecDeque::with_capacity(Self::WINDOW);
        for ms in intervals {
            if !ms.is_finite() || !(0.1..=2_000.0).contains(&ms) {
                recent.clear();
                continue;
            }
            if recent.len() == Self::WINDOW {
                recent.pop_front();
            }
            recent.push_back(ms);
        }
        let samples = recent.len();
        if samples < 20 {
            return None;
        }
        let times = recent.make_contiguous();
        times.sort_unstable_by(f64::total_cmp);
        Some(Self {
            samples,
            fps: (samples as f64 * 1_000.0 / times.iter().sum::<f64>()).round() as u32,
            p95_ms: times[(samples * 95).div_ceil(100) - 1].round() as u32,
            at_least_50_ms: times.iter().filter(|&&ms| ms >= 50.0).count(),
        })
    }
}

/// A count and a decoded texture budget. No card keys or URLs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CardTextures {
    /// Number of card texture handles held by the client.
    pub resident: usize,
    /// Accounted decoded textures, rounded up to MiB.
    pub used_mib: usize,
    /// Configured budget, rounded up to MiB.
    pub budget_mib: usize,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::iter::repeat_n;

    #[test]
    fn weighted_frame_rate_tail_and_pauses() {
        let mixed = repeat_n(10.0, 18).chain([50.0, 70.0]);
        assert_eq!(
            FrameStats::from_millis(mixed),
            Some(FrameStats {
                samples: 20,
                fps: 67,
                p95_ms: 50,
                at_least_50_ms: 2,
            })
        );
        let reset = repeat_n(60.0, 240)
            .chain([3_000.0])
            .chain(repeat_n(17.0, 19));
        assert_eq!(FrameStats::from_millis(reset), None);
        let clipped = [f64::NAN, 1_000.0].into_iter().chain(repeat_n(20.0, 240));
        let reading = FrameStats::from_millis(clipped).unwrap();
        assert_eq!(
            (reading.samples, reading.fps, reading.at_least_50_ms),
            (240, 50, 0)
        );
    }
}
