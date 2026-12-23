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

mod groups;
pub use groups::{CombatRule, CostBan, DamageRule};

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
    /// "You may pay [this cost] rather than pay the [equip] cost of the first
    /// [equip] ability you activate each turn" (CR 118.9). With
    /// [`crate::Filter::Any`] around it, it is said of every such ability its
    /// controller activates; with another filter, of those of the permanents the
    /// filter names.
    AlternativeActivationCost {
        /// The keyword whose cost it stands in for.
        kind: crate::ActivatedAbilityKind,
        /// The whole cost paid instead, a cycled card's own discard included.
        cost: &'static crate::Cost,
        /// Only while its controller has activated no such ability this turn.
        first_each_turn: bool,
    },
    /// "Each power-up ability of [these permanents] can be activated an
    /// additional time." Two of them add up.
    PowerUpOnceMore,
    /// "No more than [n] creatures can attack this planeswalker each combat"
    /// (CR 508.1c): said of the permanents that are attacked.
    AttackedByAtMost(u8),
    /// "No more than [n] creatures can attack you each combat". What attacks a
    /// planeswalker or a battle of that player does not count.
    YouAreAttackedByAtMost(u8),
    /// "If you cast it any time a sorcery couldn't have been cast, the
    /// controller of the permanent it becomes sacrifices it at the beginning of
    /// the next cleanup step." Said by a spell of itself.
    SacrificedAfterFlash,
    /// "You may activate the loyalty abilities of [these permanents] twice each
    /// turn rather than only once" (CR 606.3). A second one adds nothing.
    LoyaltyTwice,
    /// "This spell can't be copied." Said by a spell of itself.
    CantBeCopied,
    /// "You may activate equip abilities any time you could cast an instant":
    /// said of its controller, with [`crate::Filter::Any`] around it.
    EquipsAsAnInstant,
    /// "[Players] can't play lands", all of them or those the filter names,
    /// which may name the zone they are in (CR 101.2, 305.2).
    CantPlayLands {
        /// Who can't.
        who: crate::PlayerRel,
        /// The cards it is said of.
        cards: &'static crate::Filter,
    },
    /// "Players can't activate planeswalkers' loyalty abilities", "activated
    /// abilities of sources with the chosen name can't be activated"
    /// (CR 602.5). Unlike [`crate::Modifier::CantActivate`] it reaches the
    /// abilities of a card in any zone, unless the filter names one.
    CantActivate {
        /// Who can't.
        who: crate::PlayerRel,
        /// The objects whose abilities it is said of.
        sources: &'static crate::Filter,
        /// Which of their abilities.
        which: Activations,
    },
    /// "… can't crew Vehicles": it is not tapped for a crew cost
    /// (CR 702.122a). A Mount is saddled all the same.
    CantCrew,
    /// Compleated (CR 702.150a): a planeswalker that would enter with loyalty
    /// counters enters with two fewer for each Phyrexian mana symbol of its cost
    /// that was paid with life. Said by a card of itself.
    Compleated,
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
    /// [`crate::Modifier::CrewSaddlePowerBonus`] is the older word for a bonus said
    /// of crewing and saddling both.
    TapsWithPower {
        /// What it has to be tapped for.
        uses: &'static [TapUse],
        /// What it is worth then.
        value: TapPower,
    },
    /// "If a triggered ability of that creature triggers, that ability triggers
    /// an additional time" (CR 603.2d).
    TriggersAgain,
    // --- end of lane "mixed2" ---
    // --- build package d2-6 ---
    /// "Can't attack [these players or planeswalkers]" (CR 508.1c), asked of
    /// each defender as attackers are declared.
    CantAttackDefender(crate::DefenderIs),
    /// "Can attack [these players] as though it didn't have defender"
    /// (CR 702.3b, 609.4).
    AttacksDespiteDefenderAgainst(crate::DefenderIs),
    /// "Can attack [these players] as though it had haste" (CR 702.10b,
    /// 609.4).
    AttacksAsThoughHasteAgainst(crate::DefenderIs),
    /// "Prevent all damage that would be dealt to [the affected permanent] by
    /// [these sources]" (CR 615.1a), the filter read with that permanent as the
    /// source: "if they share a color" compares the two.
    PreventDamageAsSeenByIt(&'static crate::Filter),
    /// "If damage dealt to [this planeswalker] would result in all loyalty
    /// counters on it being removed, instead all but one of those counters are
    /// removed" (CR 120.3c, 120.4c).
    DamageLeavesOneLoyalty,
    /// What combat does otherwise with the affected creatures.
    InCombat(CombatRule),
    /// What damage does otherwise.
    Damage(DamageRule),
    /// "Players can't pay life or sacrifice [these] to cast spells or activate
    /// abilities." Every player is meant.
    CantPayWith(CostBan),
    /// "Can be the target of spells and abilities controlled by [the effect's
    /// controller] as though it didn't have shroud" (CR 702.18a, 609.4).
    TargetableDespiteShroud,
    /// "Attacks [this permanent] if able", the permanent the effect comes from
    /// (CR 508.1d). `version` tells that very permanent from one that comes
    /// back later (CR 400.7); a card writes 0 and the resolution fills it in.
    AttacksItsSource {
        /// The source's version as the effect was made.
        version: u32,
    },
    // --- end of build package d2-6 ---
}

/// A cost or an ability a creature is tapped for its power by.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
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
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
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
            Self::AlternativeActivationCost { .. } => 8,
            Self::PowerUpOnceMore => 9,
            Self::AttackedByAtMost(_) => 10,
            Self::YouAreAttackedByAtMost(_) => 11,
            Self::SacrificedAfterFlash => 12,
            Self::LoyaltyTwice => 14,
            Self::CantBeCopied => 15,
            Self::EquipsAsAnInstant => 16,
            Self::CantPlayLands { .. } => 17,
            Self::CantActivate { .. } => 18,
            Self::CantCrew => 19,
            Self::Compleated => 20,
            // The lane "mixed2" starts at 32.
            Self::StaysWithoutLoyalty => 32,
            Self::NegativePowerDealsDamage => 33,
            Self::TapsWithPower { .. } => 34,
            Self::TriggersAgain => 35,
            // The build package d2-6 starts at 48.
            Self::CantAttackDefender(_) => 48,
            Self::AttacksDespiteDefenderAgainst(_) => 49,
            Self::AttacksAsThoughHasteAgainst(_) => 50,
            Self::PreventDamageAsSeenByIt(_) => 51,
            Self::DamageLeavesOneLoyalty => 52,
            Self::InCombat(_) => 53,
            Self::Damage(_) => 54,
            Self::CantPayWith(_) => 55,
            Self::TargetableDespiteShroud => 56,
            Self::AttacksItsSource { .. } => 57,
        }
    }

    /// The filter this rule carries beside the static ability's own, for the
    /// readers that ask a card which facts its filters need.
    #[must_use]
    pub const fn filter(&self) -> Option<&'static crate::Filter> {
        match self {
            Self::BlocksAsThoughWithReach(filter)
            | Self::CantBeAttachedTo(filter)
            | Self::CantPlayLands { cards: filter, .. }
            | Self::CantActivate {
                sources: filter, ..
            }
            | Self::PreventDamageAsSeenByIt(filter)
            | Self::InCombat(CombatRule::BlockedByOneOf(filter)) => Some(filter),
            Self::CantPayWith(ban) => ban.sacrifice,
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
            | Self::AlternativeActivationCost { .. }
            | Self::PowerUpOnceMore
            | Self::AttackedByAtMost(_)
            | Self::YouAreAttackedByAtMost(_)
            | Self::SacrificedAfterFlash
            | Self::LoyaltyTwice
            | Self::CantBeCopied
            | Self::EquipsAsAnInstant
            | Self::CantCrew
            | Self::Compleated
            | Self::CantAttackDefender(_)
            | Self::AttacksDespiteDefenderAgainst(_)
            | Self::AttacksAsThoughHasteAgainst(_)
            | Self::DamageLeavesOneLoyalty
            | Self::TargetableDespiteShroud
            | Self::AttacksItsSource { .. }
            | Self::InCombat(_)
            | Self::Damage(_) => None,
        }
    }
}

impl StaticRule {
    /// The players the rule names itself, for an effect that has to know them
    /// when it resolves ("target player can't play lands this turn").
    #[must_use]
    pub const fn players(&self) -> Option<crate::PlayerRel> {
        match self {
            Self::ExtraLandPlays { who, .. }
            | Self::CantSearchLibraries { who }
            | Self::CantPlayLands { who, .. }
            | Self::CantActivate { who, .. } => Some(*who),
            _ => None,
        }
    }
}

/// Which activated abilities [`StaticRule::CantActivate`] is said of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Activations {
    /// Every one, a mana ability too (CR 605.1a).
    Every,
    /// "… unless they're mana abilities".
    NotMana,
    /// "… that aren't mana abilities or loyalty abilities".
    NeitherManaNorLoyalty,
    /// Loyalty abilities (CR 606).
    Loyalty,
    /// "… with {T} in their costs" (CR 107.5).
    WithTapSymbol,
    /// Those of one keyword: cycling, power-up.
    Of(crate::ActivatedAbilityKind),
}

impl Activations {
    /// Whether `ability` is one of them. `None` is the mana ability a basic
    /// land type gives (CR 305.6), and `mana` says whether it is a mana ability.
    #[must_use]
    pub fn names(self, ability: Option<&crate::AbilityDef>, mana: bool) -> bool {
        let loyalty = matches!(ability, Some(crate::AbilityDef::Loyalty { .. }));
        match self {
            Self::Every => true,
            Self::NotMana => !mana,
            Self::NeitherManaNorLoyalty => !mana && !loyalty,
            Self::Loyalty => loyalty,
            Self::WithTapSymbol => match ability {
                None => true,
                Some(
                    crate::AbilityDef::Activated { cost, .. }
                    | crate::AbilityDef::ActivatedConditional { cost, .. }
                    | crate::AbilityDef::ModalActivated { cost, .. },
                ) => cost.parts.contains(&crate::CostPart::TapSelf),
                Some(_) => false,
            },
            Self::Of(kind) => ability.is_some_and(|ability| kind.names(ability)),
        }
    }
}

/// The cost a card prints for casting it by harmonize (CR 702.180a), which the
/// words of that way to cast it name.
#[must_use]
pub fn harmonize_cost(abilities: &[crate::AbilityDef]) -> Option<baylee_core::mana::ManaCost> {
    abilities.iter().find_map(|ability| match ability {
        crate::AbilityDef::Static(s) => match s.modifier {
            crate::Modifier::Harmonize(cost) => Some(cost),
            _ => None,
        },
        _ => None,
    })
}

/// The two costs a player is choosing between when an activation asks for one
/// and `ability` prints no such choice itself: the cost some static ability lets
/// them pay instead ([`StaticRule::AlternativeActivationCost`]), and the printed
/// one.
///
/// The question names the ability and not the permanent that made the offer.
/// That permanent is the ability's own source where the source says so of itself
/// (Heart of Kiran); every other card that says it lets its controller pay {0}.
#[must_use]
pub fn cost_or_instead(
    source: &'static [crate::AbilityDef],
    ability: &'static crate::AbilityDef,
) -> Option<(&'static crate::Cost, &'static crate::Cost)> {
    use crate::{AbilityDef, ActivatedAbilityKind as Kind, Cost, Modifier};
    let (AbilityDef::Activated { cost: printed, .. }
    | AbilityDef::ActivatedConditional { cost: printed, .. }) = ability
    else {
        return None;
    };
    let kind = [Kind::Equip, Kind::Crew, Kind::Cycling, Kind::PowerUp]
        .into_iter()
        .find(|kind| kind.names(ability))?;
    let own =
        source.iter().find_map(|ability| match ability {
            AbilityDef::Static(said) => match said.modifier {
                Modifier::Rule(StaticRule::AlternativeActivationCost {
                    kind: of, cost, ..
                }) if of == kind => Some(cost),
                _ => None,
            },
            _ => None,
        });
    Some((own.unwrap_or(&Cost::FREE), printed))
}

#[cfg(test)]
mod tests {
    use super::{CombatRule, CostBan, DamageRule, StaticRule, TapPower};
    use crate::{ActivatedAbilityKind, Cost, Filter, PlayerRel};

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
            StaticRule::AlternativeActivationCost {
                kind: ActivatedAbilityKind::Equip,
                cost: &Cost::FREE,
                first_each_turn: true,
            },
            StaticRule::StaysWithoutLoyalty,
            StaticRule::NegativePowerDealsDamage,
            StaticRule::TapsWithPower {
                uses: &[],
                value: TapPower::Toughness,
            },
            StaticRule::TriggersAgain,
            StaticRule::CantAttackDefender(crate::DefenderIs::Monarch),
            StaticRule::AttacksDespiteDefenderAgainst(crate::DefenderIs::Monarch),
            StaticRule::AttacksAsThoughHasteAgainst(crate::DefenderIs::Monarch),
            StaticRule::PreventDamageAsSeenByIt(&Filter::Any),
            StaticRule::DamageLeavesOneLoyalty,
            StaticRule::InCombat(CombatRule::BlocksWhileTapped),
            StaticRule::Damage(DamageRule::LethalByPower),
            StaticRule::CantPayWith(CostBan {
                life: true,
                life_for_mana: true,
                sacrifice: None,
            }),
            StaticRule::TargetableDespiteShroud,
            StaticRule::AttacksItsSource { version: 0 },
        ];
        let all = rules.iter().fold(0u64, |seen, rule| {
            assert_eq!(seen & rule.bit(), 0, "{rule:?} shares its bit");
            seen | rule.bit()
        });
        assert_eq!(all.count_ones() as usize, rules.len());
    }

    /// The words of the question come from the ability asked about: {0} where
    /// another card made the offer, the source's own cost where it did.
    #[test]
    fn an_activation_names_both_of_its_costs() {
        use crate::prelude::{crew, equip, static_ability};
        use crate::{AbilityDef, CostPart, ManaCost, Modifier, cost_or_instead};
        static LIFE: Cost = Cost {
            mana: ManaCost::ZERO,
            parts: &[CostPart::PayLife(3)],
        };
        static BLADE: &[AbilityDef] = &[equip!(LIFE)];
        static HEART: &[AbilityDef] = &[
            crew!(3),
            static_ability!(
                Filter::This,
                Modifier::Rule(StaticRule::AlternativeActivationCost {
                    kind: ActivatedAbilityKind::Crew,
                    cost: &LIFE,
                    first_each_turn: false,
                })
            ),
        ];
        assert_eq!(
            cost_or_instead(BLADE, &BLADE[0]),
            Some((&Cost::FREE, &LIFE))
        );
        let (own, printed) = cost_or_instead(HEART, &HEART[0]).expect("a crew ability");
        assert_eq!((own, printed.parts), (&LIFE, &[CostPart::Crew(3)][..]));
        assert_eq!(cost_or_instead(HEART, &HEART[1]), None);
    }
}

/// Whether a spell with these abilities can't be copied
/// ([`StaticRule::CantBeCopied`]).
#[must_use]
pub fn cant_be_copied(abilities: &[crate::AbilityDef]) -> bool {
    abilities.iter().any(|ability| {
        matches!(ability, crate::AbilityDef::Static(s)
            if matches!(s.modifier, crate::Modifier::Rule(StaticRule::CantBeCopied)))
    })
}

/// Whether a card sacrifices what it becomes when it was cast while no sorcery
/// could have been ([`StaticRule::SacrificedAfterFlash`]).
#[must_use]
pub fn sacrificed_after_flash(abilities: &[crate::AbilityDef]) -> bool {
    abilities.iter().any(|ability| {
        matches!(ability, crate::AbilityDef::Static(s)
            if matches!(s.modifier, crate::Modifier::Rule(StaticRule::SacrificedAfterFlash)))
    })
}

/// Whether a card is compleated ([`StaticRule::Compleated`]).
#[must_use]
pub fn is_compleated(abilities: &[crate::AbilityDef]) -> bool {
    abilities.iter().any(|ability| {
        matches!(ability, crate::AbilityDef::Static(s)
            if matches!(s.modifier, crate::Modifier::Rule(StaticRule::Compleated)))
    })
}
