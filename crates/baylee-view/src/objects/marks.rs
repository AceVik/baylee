//! The marks a permanent carries.

use serde::{Deserialize, Serialize};

/// A mark the rules put on a permanent that is no characteristic of it, no
/// counter and no status: it lies on the table for everybody to see, says
/// nothing about the card, is not copied, and goes when the permanent leaves
/// the battlefield.
///
/// The number is the mark's bit in [`PermanentMarks`], so a new one goes to
/// the end.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PermanentMark {
    /// Monstrous (CR 701.37b). Monstrosity does nothing to it again.
    Monstrous,
    /// Renowned (CR 702.112b).
    Renowned,
    /// Saddled, until the end of the turn (CR 702.171b).
    Saddled,
    /// Solved, of a Case (CR 720.3b).
    Solved,
    /// Harnessed (CR 701.64b): its ∞ ability works. Harnessing it again does
    /// nothing.
    Harnessed,
}

impl PermanentMark {
    /// Every mark, in the order they are named in.
    pub const ALL: [Self; 5] = [
        Self::Monstrous,
        Self::Renowned,
        Self::Saddled,
        Self::Solved,
        Self::Harnessed,
    ];

    const fn bit(self) -> u16 {
        1 << self as u16
    }
}

/// The marks of one permanent ([`crate::PublicObject::marks`]).
///
/// One number on the wire, so that a mark added later is a new bit in it and
/// no new layout; a bit this build does not know names no mark.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PermanentMarks(u16);

impl PermanentMarks {
    /// No mark.
    pub const NONE: Self = Self(0);

    /// These marks and `mark`.
    #[must_use]
    pub const fn with(self, mark: PermanentMark) -> Self {
        Self(self.0 | mark.bit())
    }

    /// Whether the permanent carries `mark`.
    #[must_use]
    pub const fn has(self, mark: PermanentMark) -> bool {
        self.0 & mark.bit() != 0
    }

    /// The marks it carries, in the order of [`PermanentMark::ALL`].
    pub fn iter(self) -> impl Iterator<Item = PermanentMark> {
        PermanentMark::ALL
            .into_iter()
            .filter(move |mark| self.has(*mark))
    }
}

impl FromIterator<PermanentMark> for PermanentMarks {
    fn from_iter<I: IntoIterator<Item = PermanentMark>>(marks: I) -> Self {
        marks.into_iter().fold(Self::NONE, Self::with)
    }
}
