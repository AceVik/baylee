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
///
/// A size counts by what a call shows of it, 16 by 9 and lying: some
/// laptops have square and standing modes of more pixels than their 1920 by
/// 1080, which lose them again on every screen.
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
        let shown = i64::from(mode.wide.min(mode.high * 16 / 9))
            * i64::from(mode.high.min(mode.wide * 9 / 16));
        let fits = fits(mode);
        (
            fits,
            fast(mode) >= NEARLY * top,
            // The smallest of those that are all too large.
            if fits { shown } else { -area },
            // Of those that show the same, the one with the least around it.
            -area,
            !mode.packed,
            // No more pictures than wished: nobody would look at them.
            -((mode.pace - pace).abs() * 100.) as i64,
        )
    };
    let mut order: Vec<usize> = (0..modes.len()).collect();
    order.sort_by_key(|&at| std::cmp::Reverse(key(&modes[at])));
    order
}

/// For a list somebody reads: the largest first, then the fastest, and each
/// only once.
pub(crate) fn sort(modes: &mut Vec<Mode>) {
    modes.sort_by(|a, b| {
        let area = |mode: &Mode| u64::from(mode.wide) * u64::from(mode.high);
        area(b)
            .cmp(&area(a))
            .then(b.wide.cmp(&a.wide))
            .then(b.pace.total_cmp(&a.pace))
            .then(a.packed.cmp(&b.packed))
    });
    modes.dedup();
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
    fn a_list_has_the_largest_first_and_nothing_twice() {
        let mut modes = [webcam(), webcam()].concat();
        sort(&mut modes);
        assert_eq!(modes.len(), webcam().len());
        assert_eq!(modes[0], mode(1920, 1080, 29.97, true));
        assert_eq!(modes[3], mode(1280, 720, 60., true));
        assert_eq!(
            modes[6..],
            [mode(640, 480, 30., false), mode(640, 480, 30., true)]
        );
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

    /// What the camera of a laptop of 2021 says.
    #[test]
    fn a_lying_picture_is_taken_before_a_square_one() {
        let laptop = [
            (1552, 1552),
            (1760, 1328),
            (1328, 1760),
            (1080, 1920),
            (1920, 1080),
            (1280, 720),
            (640, 480),
        ]
        .map(|(wide, high)| mode(wide, high, 30., false));
        for (side, size) in [(2160, 1080), (1080, 1080), (1079, 720), (700, 480)] {
            assert_eq!(best(&laptop, side, 30).high, size);
        }
        // Four by three only where it shows more.
        let old = [mode(1280, 960, 30., false), mode(1280, 720, 30., true)];
        assert_eq!(best(&old, 1080, 30), old[1]);
        assert_eq!(best(&old[..1], 1080, 30), old[0]);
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
