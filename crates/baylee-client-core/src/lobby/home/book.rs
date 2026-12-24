//! The seals on the player's book as it lies on the table: three of their
//! medals, pressed in wax. What stands in the opened book is
//! `lobby::profilebook`.

use crate::challenges::api::Tier;
use crate::i18n::Phrase;

/// What a seal is given for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Honour {
    /// Daily challenges solved.
    Daily,
    /// Weekly challenges solved.
    Weekly,
    /// Climbs of the Tower.
    Tower,
}

impl Honour {
    /// The word beside its seal.
    #[must_use]
    pub const fn name(self) -> Phrase {
        match self {
            Self::Daily => Phrase::ChallengeDaily,
            Self::Weekly => Phrase::ChallengeWeekly,
            Self::Tower => Phrase::HomeTower,
        }
    }
}

/// A seal of wax with a number on it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Seal {
    /// What for.
    pub of: Honour,
    /// How far that has come: the wax's colour.
    pub tier: Tier,
    /// How many.
    pub count: u64,
}
