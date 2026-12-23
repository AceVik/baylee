//! Rules of the game that belong together: what combat, damage and costs do
//! otherwise while a static ability says so.
//!
//! Each group is the payload of one [`super::StaticRule`] variant and has one
//! bit between its members. The bit is only a hint, so a game with one of them
//! searches for another in vain; what decides is that the rule is the same.
//!
//! Appended only: a definition hash and a recorded game hold the position.

use crate::Filter;

/// What combat does otherwise with the affected creature.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CombatRule {
    /// "Must be blocked by a [creature of a kind] if able" (CR 509.1c): one
    /// requirement, which any one such blocker obeys.
    BlockedByOneOf(&'static Filter),
    /// "Assigns its combat damage as though it weren't blocked", said and not
    /// offered (CR 510.1b, 609.4).
    AssignsAsThoughUnblocked,
    /// Trample over planeswalkers (CR 702.19c, 702.19e).
    TramplesOverPlaneswalkers,
    /// "Can block as though [it] were untapped" (CR 509.1a, 609.4).
    BlocksWhileTapped,
    /// "Can block creatures with landwalk abilities as though they didn't have
    /// those abilities" (CR 702.14c, 609.4).
    BlocksDespiteLandwalk,
    /// "Can't block creatures with power equal to or greater than [its]
    /// toughness" (CR 509.1b), both read as the block is declared.
    CantBlockPowerFromItsToughness,
    /// "Can't be blocked unless all creatures defending player controls block
    /// it" (CR 509.1b).
    BlockedByAllOrNone,
}

/// What damage does otherwise.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum DamageRule {
    /// "All damage is dealt as though its source had wither" (CR 702.80a).
    EveryDamageAsThoughWither,
    /// "All damage is dealt to you as though its source had infect"
    /// (CR 702.90b).
    ToYouAsThoughInfect,
    /// "Lethal damage dealt to [the affected creatures] is determined by their
    /// power rather than their toughness" (CR 120.6, 704.5g). One with no power
    /// left dies of any damage, and of none it does not.
    LethalByPower,
}

/// What nobody can pay the costs of spells and of activated abilities with
/// (CR 118.3). What an effect offers as it resolves is paid all the same, and
/// nothing is a payment nobody can be kept from (CR 119.4b).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CostBan {
    /// Life, for a spell or an ability that isn't a mana ability.
    pub life: bool,
    /// Life, for a mana ability.
    pub life_for_mana: bool,
    /// The sacrifice of permanents this filter names, whatever it pays for.
    pub sacrifice: Option<&'static Filter>,
}
