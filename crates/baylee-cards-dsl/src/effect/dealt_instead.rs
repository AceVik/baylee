//! Damage a resolved effect sends to somebody else (CR 614.9).

use super::TargetSpec;
use crate::Filter;

/// "All [combat] damage that would be dealt to [`Self::from`] this turn by
/// [`Self::by`] is dealt to [`Self::to`] instead", or the next of it. Who is
/// meant is settled as the effect resolves, except where a field says
/// otherwise; whatever has left by then neither gives damage away nor takes
/// any (CR 614.9).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub struct DealtInstead {
    /// To whom the damage would be dealt.
    pub from: DealtTo,
    /// What would deal it.
    pub by: DealtBy,
    /// Only combat damage.
    pub combat_only: bool,
    /// "The next time … would be dealt": all that is dealt at that one moment,
    /// by however many sources, and none after it.
    pub next: bool,
    /// Who is dealt the damage instead.
    pub to: DealtInsteadTo,
}

/// To whom damage would be dealt, for [`DealtInstead::from`].
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum DealtTo {
    /// Whomever.
    Anything,
    /// This one permanent.
    Permanent(TargetSpec),
    /// "You".
    You,
    /// "This creature and/or you".
    YouAnd(TargetSpec),
    /// "You and creatures you control": the permanents that match as the
    /// damage would be dealt, and not a set fixed before (CR 611.2c).
    YouAndYours(&'static Filter),
    /// "An opponent".
    AnOpponent,
}

/// What would deal the damage, for [`DealtInstead::by`].
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum DealtBy {
    /// Whatever source.
    Anything,
    /// This one object.
    Object(TargetSpec),
    /// "An instant or sorcery spell": read as the damage would be dealt.
    Matching(&'static Filter),
}

/// Who is dealt the damage, for [`DealtInstead::to`].
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum DealtInsteadTo {
    /// The permanent or player this names.
    Target(TargetSpec),
    /// "You".
    You,
    /// "Its controller": of the source, as the damage would be dealt.
    ItsController,
}
