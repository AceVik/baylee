//! Rules of the game a static ability changes (CR 113.12, 604.1, 613.11).
//!
//! "The legend rule doesn't apply to creatures you control", "this creature can
//! block creatures with shadow as though it had shadow": such an ability changes
//! no characteristic, so it has no place in the layer order. It says that one
//! step of the game reads one permanent, or one player, by another rule.
//!
//! [`crate::Modifier::Rule`] carries one of these. Which permanents it is about
//! is the filter of the static ability around it; a rule about players names
//! them itself and stands with [`crate::Filter::Any`]. The place in the engine
//! that applies the ordinary rule asks for its exception, once, and pays nothing
//! in a game that has none ([`StaticRule::bit`]).
//!
//! A new rule is a variant at the end here, its question in the engine's
//! `static_rules`, and the sentence in the card reader. The tables over
//! [`crate::Modifier`] stay as they are.

/// One rule of the game that a static ability changes.
///
/// Appended only: a definition hash and a recorded game hold the position.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum StaticRule {
    // --- lane "statics" ---
    /// "The legend rule doesn't apply to [these permanents]" (CR 704.5j).
    NoLegendRule,
    /// "Can block creatures with shadow as though [it] had shadow", and "as
    /// though they didn't have shadow" (CR 702.28b): the pair is no longer
    /// refused for the attacker's shadow. That a blocker which has shadow itself
    /// gains nothing by the second wording is a `CantBlock` of its own.
    BlocksDespiteShadow,
    /// "Can block [these creatures] as though [it] had reach" (CR 702.9b).
    BlocksAsThoughWithReach(&'static crate::Filter),
    /// The affected attachments can't be attached to what the filter names
    /// (CR 301.5c, 704.5n): "can be attached only to a legendary creature" is
    /// said of the Equipment about every other creature, "can't be equipped" of
    /// every Equipment about the creature. The equip ability may still target
    /// such a creature; the Equipment then stays where it is.
    CantBeAttachedTo(&'static crate::Filter),
    /// "[These] players may play [n] additional land[s] on each of their turns"
    /// (CR 305.2).
    ExtraLandPlays {
        /// The players it is said of.
        who: crate::PlayerRel,
        /// How many more than one.
        count: u8,
    },
    /// "[These] players can't search libraries" (CR 701.23).
    CantSearchLibraries {
        /// The players it is said of.
        who: crate::PlayerRel,
    },
    /// "You may activate abilities of [these creatures] as though those
    /// creatures had haste": a cost with {T} or {Q} in it is not refused for a
    /// creature that came this turn (CR 302.6). It attacks no sooner.
    ActivatesAsThoughWithHaste,
    /// "Can't be beamed up": this permanent can't be returned to a hand to pay
    /// a beam me up cost.
    CantBeBeamedUp,
    // --- end of lane "statics" ---
}

impl StaticRule {
    /// The bit of this rule in the engine's record of the kinds of rule any
    /// static ability has changed in a game. The payload is no part of it.
    #[must_use]
    pub const fn bit(&self) -> u64 {
        1 << match self {
            Self::NoLegendRule => 0,
            Self::BlocksDespiteShadow => 1,
            Self::BlocksAsThoughWithReach(_) => 2,
            Self::CantBeAttachedTo(_) => 3,
            Self::ExtraLandPlays { .. } => 4,
            Self::CantSearchLibraries { .. } => 5,
            Self::ActivatesAsThoughWithHaste => 6,
            Self::CantBeBeamedUp => 7,
        }
    }

    /// The filter this rule carries beside the static ability's own, for the
    /// readers that ask a card which facts its filters need.
    #[must_use]
    pub const fn filter(&self) -> Option<&'static crate::Filter> {
        match self {
            Self::BlocksAsThoughWithReach(filter) | Self::CantBeAttachedTo(filter) => Some(filter),
            Self::NoLegendRule
            | Self::BlocksDespiteShadow
            | Self::ExtraLandPlays { .. }
            | Self::CantSearchLibraries { .. }
            | Self::ActivatesAsThoughWithHaste
            | Self::CantBeBeamedUp => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::StaticRule;
    use crate::{Filter, PlayerRel};

    /// Two rules on one bit would let one card's ability turn on the search
    /// for another's.
    #[test]
    fn every_rule_has_a_bit_of_its_own() {
        let rules = [
            StaticRule::NoLegendRule,
            StaticRule::BlocksDespiteShadow,
            StaticRule::BlocksAsThoughWithReach(&Filter::Any),
            StaticRule::CantBeAttachedTo(&Filter::Any),
            StaticRule::ExtraLandPlays {
                who: PlayerRel::You,
                count: 1,
            },
            StaticRule::CantSearchLibraries {
                who: PlayerRel::You,
            },
            StaticRule::ActivatesAsThoughWithHaste,
            StaticRule::CantBeBeamedUp,
        ];
        let all = rules.iter().fold(0u64, |seen, rule| {
            assert_eq!(seen & rule.bit(), 0, "{rule:?} shares its bit");
            seen | rule.bit()
        });
        assert_eq!(all.count_ones() as usize, rules.len());
    }
}
