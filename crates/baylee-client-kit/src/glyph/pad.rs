//! A controller's buttons, as letters of our own sign font.
//!
//! Drawn by us (`art/baylee/pad-glyphs`): letters, shapes and places, no
//! maker's mark and no maker's colours (`docs/legal.md`). The codes are the
//! generator's, in the order of its drawing, in a private-use block Font
//! Awesome leaves free ([`crate::fonts::dress_signs`] tells the two apart).

use baylee_client_core::padfamily::PadFamily;
use baylee_client_core::padmap::{PadButton, Way};

const FIRST: u32 = 0xed00;
/// How many there are.
const COUNT: u32 = 39;

/// The code of the `nth` drawing.
const fn nth(nth: u32) -> char {
    match char::from_u32(FIRST + nth) {
        Some(sign) => sign,
        None => char::REPLACEMENT_CHARACTER,
    }
}

/// The whole cross of directions.
pub const CROSS: char = nth(12);
/// The left stick, as something to push.
pub const STICK: char = nth(17);
/// The right stick.
pub const STICK_RIGHT: char = nth(18);

/// Whether `sign` is one of these.
#[must_use]
pub const fn is_one(sign: char) -> bool {
    let code = sign as u32;
    code >= FIRST && code < FIRST + COUNT
}

/// Every sign, for the font's own test.
pub fn all() -> impl Iterator<Item = char> {
    (0..COUNT).map(nth)
}

/// The cross with one arm filled.
#[must_use]
pub const fn way(way: Way) -> char {
    nth(match way {
        Way::Up => 13,
        Way::Down => 14,
        Way::Left => 15,
        Way::Right => 16,
    })
}

/// A button as a controller of `family` wears it.
#[must_use]
pub fn button(button: PadButton, family: PadFamily) -> char {
    use PadFamily::{Letters, LettersRight, Neutral, Shapes};
    // The four under the thumb: by place, by letter, by shape.
    let face = |places: u32, letters: u32, shapes: u32, right: u32| match family {
        Neutral => places,
        Letters => letters,
        Shapes => shapes,
        LettersRight => right,
    };
    nth(match button {
        PadButton::South => face(0, 4, 8, 5),
        PadButton::East => face(1, 5, 9, 4),
        PadButton::West => face(2, 6, 10, 7),
        PadButton::North => face(3, 7, 11, 6),
        PadButton::BumperLeft => face(21, 21, 25, 29),
        PadButton::BumperRight => face(22, 22, 26, 30),
        PadButton::TriggerLeft => face(23, 23, 27, 31),
        PadButton::TriggerRight => face(24, 24, 28, 32),
        PadButton::StickLeft => 19,
        PadButton::StickRight => 20,
        PadButton::View => face(37, 34, 37, 36),
        PadButton::Menu => face(38, 33, 38, 35),
        PadButton::Up => 13,
        PadButton::Down => 14,
        PadButton::Left => 15,
        PadButton::Right => 16,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// On one controller no two buttons look the same, and every one has a
    /// sign the font draws.
    #[test]
    fn no_two_buttons_of_a_controller_look_the_same() {
        for family in PadFamily::ALL {
            let mut signs: Vec<char> = PadButton::ALL
                .into_iter()
                .map(|which| button(which, family))
                .collect();
            assert!(signs.iter().all(|sign| is_one(*sign)), "{family:?}");
            signs.sort_unstable();
            signs.dedup();
            assert_eq!(signs.len(), PadButton::ALL.len(), "{family:?}");
        }
    }

    /// The two lettered families have the same four letters, crosswise.
    #[test]
    fn the_letters_change_places_and_not_their_shape() {
        use PadFamily::{Letters, LettersRight};
        for (here, there) in [
            (PadButton::South, PadButton::East),
            (PadButton::West, PadButton::North),
        ] {
            assert_eq!(button(here, Letters), button(there, LettersRight));
            assert_eq!(button(there, Letters), button(here, LettersRight));
        }
        assert!(!is_one(crate::glyph::AI_MODEL));
    }
}
