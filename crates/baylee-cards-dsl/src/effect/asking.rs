//! What instructions name that ask several questions and act once: whose
//! things are chosen, by whom, and what then falls on them together.
//!
//! Package d2-3.

use super::{Amount, PlayerRel};
use crate::Filter;

/// "Each player chooses six lands they control. Destroy all other
/// permanents.": the choices of [`super::Effect::ChooseThenAllAtOnce`] and
/// what they lead to.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GroupChoice {
    /// Whose permanents are chosen from, one player after another.
    pub players: PlayerRel,
    /// You choose for each of them, instead of each for themselves.
    pub you_choose: bool,
    /// "Starting with you": the turn order begins with you and not with the
    /// active player (CR 101.4).
    pub from_you: bool,
    /// What each of them has chosen, in the order it is asked.
    pub picks: &'static [GroupPick],
    /// What the choice decides about.
    pub falls_on: FallsOn,
    /// What happens to those, all at once.
    pub fate: Fate,
}

/// One choice of a [`GroupChoice`].
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GroupPick {
    /// Among which of the player's permanents.
    pub filter: &'static Filter,
    /// How many; fewer only when there are no more.
    pub count: Amount,
    /// "Up to" that many.
    pub up_to: bool,
    /// "And/or cards from their hand".
    pub or_hand: bool,
}

impl GroupPick {
    /// One permanent the filter matches.
    #[must_use]
    pub const fn one(filter: &'static Filter) -> Self {
        Self {
            filter,
            count: Amount::Fixed(1),
            up_to: false,
            or_hand: false,
        }
    }
}

/// What a [`GroupChoice`] decides about.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FallsOn {
    /// The chosen ones. Each is chosen for one of the picks only, and as
    /// many are chosen as can be: whoever controls an artifact creature and
    /// a creature sacrifices both to "an artifact and a creature".
    Chosen,
    /// Every permanent of those players the filter matches and nobody chose.
    /// One permanent may be chosen for several picks.
    TheRest(&'static Filter),
}

/// What happens to all of them at once.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Fate {
    /// Destroyed.
    Destroy,
    /// Exiled.
    Exile,
    /// Sacrificed, each by its controller.
    Sacrifice,
    /// They phase out.
    PhaseOut,
}

/// Which permanents [`super::Effect::PutCountersByOwnNumber`] is about.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CountersOn {
    /// Every permanent the filter matches.
    Each(&'static Filter),
    /// The chosen targets.
    Targets,
}

/// A number each of those permanents says for itself.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum OwnNumber {
    /// "Equal to that creature's toughness."
    Toughness,
    /// The difference between its power and its base power (CR 208.4b).
    PowerAboveBase,
    /// "The number of colors it is."
    Colors,
}
