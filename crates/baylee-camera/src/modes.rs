//! Which of a camera's modes a wish gets.

use crate::{Mode, Wish};

/// The most pixels in a line.
const WIDEST: u32 = 3840;

/// A mode this close to the wished pace has it: many cameras say 29.97.
const NEARLY: f32 = 0.95;

/// The modes as places in `modes`, the best for the wish first.
///
/// Thirty small pictures a second look better in a call than ten large ones,
/// so the pace decides before the size. A picture is never made larger than
/// the camera sent it, and never larger than wished if there is a choice.
pub(crate) fn ranked(modes: &[Mode], wish: Wish) -> Vec<usize> {
    let pace = wish.pace.max(1) as f32;
    let fast = |mode: &Mode| (mode.pace / pace).min(1.);
    let fits = |mode: &Mode| mode.wide.min(mode.high) <= wish.side && mode.wide <= WIDEST;
    // Where no mode keeps up, those next to the fastest count as equally fast.
    let top = modes
        .iter()
        .filter(|mode| fits(mode))
        .map(fast)
        .fold(0., f32::max);
    let key = |mode: &Mode| {
        let area = i64::from(mode.wide) * i64::from(mode.high);
        let fits = fits(mode);
        (
            fits,
            fast(mode) >= NEARLY * top,
            // The smallest of those that are all too large.
            if fits { area } else { -area },
            !mode.packed,
            // No more pictures than wished: nobody would look at them.
            -((mode.pace - pace).abs() * 100.) as i64,
        )
    };
    let mut order: Vec<usize> = (0..modes.len()).collect();
    order.sort_by_key(|&at| std::cmp::Reverse(key(&modes[at])));
    order
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mode(wide: u32, high: u32, pace: f32, packed: bool) -> Mode {
        Mode {
            wide,
            high,
            pace,
            packed,
        }
    }

    fn best(modes: &[Mode], side: u32, pace: u32) -> Mode {
        modes[ranked(modes, Wish { side, pace })[0]]
    }

    /// What a usual webcam says: raw only while the cable carries it.
    fn webcam() -> Vec<Mode> {
        vec![
            mode(640, 480, 30., false),
            mode(640, 480, 30., true),
            mode(1280, 720, 10., false),
            mode(1280, 720, 30., true),
            mode(1280, 720, 60., true),
            mode(1920, 1080, 5., false),
            mode(1920, 1080, 29.97, true),
            mode(1920, 1080, 15., true),
        ]
    }

    #[test]
    fn the_pace_comes_first_then_the_size_then_what_needs_no_decoder() {
        assert_eq!(best(&webcam(), 2160, 30), mode(1920, 1080, 29.97, true));
        assert_eq!(best(&webcam(), 1080, 30), mode(1920, 1080, 29.97, true));
        assert_eq!(best(&webcam(), 720, 30), mode(1280, 720, 30., true));
        assert_eq!(best(&webcam(), 719, 30), mode(640, 480, 30., false));
        // Sixty only where sixty is wished.
        assert_eq!(best(&webcam(), 2160, 60), mode(1280, 720, 60., true));
        assert_eq!(best(&webcam(), 2160, 15), mode(1920, 1080, 15., true));
    }

    #[test]
    fn a_slow_camera_gives_its_fastest_and_of_those_the_largest() {
        let slow = [
            mode(2592, 1944, 2., false),
            mode(1280, 720, 15., false),
            mode(640, 480, 15., false),
            mode(320, 240, 15.5, false),
        ];
        assert_eq!(best(&slow, 2160, 30), mode(1280, 720, 15., false));
    }

    #[test]
    fn nothing_is_larger_than_wished_unless_everything_is() {
        let large = [
            mode(7680, 4320, 30., true),
            mode(3840, 2160, 30., true),
            mode(1920, 1080, 30., false),
        ];
        assert_eq!(best(&large, 9999, 30), mode(3840, 2160, 30., true));
        assert_eq!(best(&large, 270, 30), mode(1920, 1080, 30., false));
        // An upright sensor is measured by its short side too.
        let upright = [mode(1080, 1920, 30., false), mode(480, 640, 30., false)];
        assert_eq!(best(&upright, 1080, 30), mode(1080, 1920, 30., false));
        assert!(ranked(&[], Wish::default()).is_empty());
    }
}
