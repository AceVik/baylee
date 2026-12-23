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
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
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
    // --- lane "mixed2" ---
    /// "[These planeswalkers] aren't put into their owners' graveyards for
    /// having 0 loyalty" (CR 704.5i).
    StaysWithoutLoyalty,
    /// "If its power is negative, it assigns combat damage as though its power
    /// were positive" (CR 510.1a). Its power itself stays what it is.
    NegativePowerDealsDamage,
    /// "Crews Vehicles using its toughness rather than its power", "stations
    /// Spacecraft as though its power were tripled": what this creature is
    /// worth when it is tapped for its power (CR 702.122c, 702.171c, 702.184c).
    TapsWithPower {
        /// What it has to be tapped for.
        uses: &'static [TapUse],
        /// What it is worth then.
        value: TapPower,
    },
    /// "If a triggered ability of that creature triggers, that ability triggers
    /// an additional time" (CR 603.2d).
    TriggersAgain,
    /// "That creature can't become untapped": no untap step, effect or cost
    /// untaps it (CR 101.2), and a stun counter has nothing to replace.
    CantBecomeUntapped,
    // --- end of lane "mixed2" ---
}

/// A cost or an ability a creature is tapped for its power by.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum TapUse {
    /// Crewing a Vehicle (CR 702.122a).
    CrewVehicle,
    /// Saddling a Mount (CR 702.171a).
    SaddleMount,
    /// Stationing any permanent (CR 702.184a).
    Station,
    /// Stationing a Spacecraft.
    StationSpacecraft,
}

/// What a tapped creature counts for in place of its power.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum TapPower {
    /// Its toughness, whatever was said about its power.
    Toughness,
    /// Its toughness while that is greater than its power.
    ToughnessIfGreater,
    /// Its power and this much more.
    More(i16),
    /// This many times its power.
    Times(u8),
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
            // The lane "mixed2" starts at 32.
            Self::StaysWithoutLoyalty => 32,
            Self::NegativePowerDealsDamage => 33,
            Self::TapsWithPower { .. } => 34,
            Self::TriggersAgain => 35,
            Self::CantBecomeUntapped => 36,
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
            | Self::CantBeBeamedUp
            | Self::StaysWithoutLoyalty
            | Self::NegativePowerDealsDamage
            | Self::TapsWithPower { .. }
            | Self::TriggersAgain
            | Self::CantBecomeUntapped => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{StaticRule, TapPower};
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
            StaticRule::StaysWithoutLoyalty,
            StaticRule::NegativePowerDealsDamage,
            StaticRule::TapsWithPower {
                uses: &[],
                value: TapPower::Toughness,
            },
            StaticRule::TriggersAgain,
            StaticRule::CantBecomeUntapped,
        ];
        let all = rules.iter().fold(0u64, |seen, rule| {
            assert_eq!(seen & rule.bit(), 0, "{rule:?} shares its bit");
            seen | rule.bit()
        });
        assert_eq!(all.count_ones() as usize, rules.len());
    }
}
