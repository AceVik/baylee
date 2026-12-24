//! The marks a permanent carries.

use serde::{Deserialize, Serialize};

/// What the rules say of a permanent that is no characteristic of it, no
/// counter and no status: it lies on the table for everybody to see, says
/// nothing about the card, is not copied, and goes when the permanent leaves
/// the battlefield.
///
/// Each has a bit of its own in [`PermanentMarks`], and a new one goes to the
/// end.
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
    /// Goaded, by whomever (CR 701.15b): it attacks each combat if able, and a
    /// player other than the one who goaded it if able. The one of them that
    /// ends while the permanent stays, with its goader's next turn or with the
    /// permanent that says so.
    Goaded,
    /// The one mark of a card in exile and of no permanent: a delayed ability
    /// still to come returns it to the battlefield under its owner's control
    /// (CR 603.7). Taken anywhere else before that, it does not return.
    Returning,
}

impl PermanentMark {
    /// Every mark, in the order they are named in.
    pub const ALL: [Self; 7] = [
        Self::Monstrous,
        Self::Renowned,
        Self::Saddled,
        Self::Solved,
        Self::Harnessed,
        Self::Goaded,
        Self::Returning,
    ];

    /// Its number on the wire, for good: a later build adds one and moves none.
    const fn bit(self) -> u16 {
        match self {
            Self::Monstrous => 1,
            Self::Renowned => 2,
            Self::Saddled => 4,
            Self::Solved => 8,
            Self::Harnessed => 16,
            Self::Goaded => 32,
            Self::Returning => 64,
        }
    }
}

/// The marks of one permanent ([`crate::PublicObject::marks`]).
///
/// One number on the wire, so that a mark added later is a new bit in it and
/// no new layout. A bit this build does not know names no mark: it neither
/// tells two permanents apart nor keeps them off one pile. It is kept all the
/// same, because a patch is checked against the whole view the sender counted.
#[derive(Clone, Copy, Default, Debug, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PermanentMarks(u16);

/// Whether the field is not written: on the frozen version-113 layout, and
/// where no bit is set, a bit this build does not know included.
#[allow(clippy::trivially_copy_pass_by_ref)] // serde's hook hands a reference
pub(super) fn left_out(marks: &PermanentMarks) -> bool {
    crate::seats::omit_legacy(&marks.0)
}

impl PartialEq for PermanentMarks {
    fn eq(&self, other: &Self) -> bool {
        self.known() == other.known()
    }
}

impl Eq for PermanentMarks {}

impl core::hash::Hash for PermanentMarks {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.known().hash(state);
    }
}

impl PermanentMarks {
    /// No mark.
    pub const NONE: Self = Self(0);

    /// The bits of the marks this build knows.
    const fn known(self) -> u16 {
        let (mut bits, mut at) = (0, 0);
        while at < PermanentMark::ALL.len() {
            bits |= PermanentMark::ALL[at].bit();
            at += 1;
        }
        self.0 & bits
    }

    /// These marks and `mark`.
    #[must_use]
    pub const fn with(self, mark: PermanentMark) -> Self {
        Self(self.0 | mark.bit())
    }

    /// Those of these marks that are among `others`.
    #[must_use]
    pub const fn among(self, others: Self) -> Self {
        Self(self.0 & others.0)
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
