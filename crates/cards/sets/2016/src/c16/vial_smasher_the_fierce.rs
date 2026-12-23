//! Vial Smasher the Fierce — {1}{B}{R} — Legendary Creature — Goblin Berserker
//! Oracle: Whenever you cast your first spell each turn, choose an opponent at random. Vial Smasher deals damage equal to that spell's mana value to that player or a planeswalker that player controls.
//! Oracle: Partner (You can have two commanders if both have partner.)
//! Set: DSC #239 — Duskmourn: House of Horror Commander | Scryfall ID: cc7be939-2202-40fe-8899-a05682d76190 | Oracle ID: 1b355139-4891-436c-9079-0ce17ecc2d65
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static THEIR_PLANESWALKER: Filter = Filter::And(&[
    Filter::PLANESWALKER,
    Filter::ControlledBy(PlayerRel::Chosen),
]);

card!(
    index = index::VIAL_SMASHER_THE_FIERCE,
    oracle_id = "1b355139-4891-436c-9079-0ce17ecc2d65",
    scryfall_id = "cc7be939-2202-40fe-8899-a05682d76190",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red]),
    commander = CommanderRule::Legendary,
    partner = PartnerKind::Partner,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Vial Smasher the Fierce",
        mana_cost = mana!("{1}{B}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::GOBLIN, subtypes::creature::BERSERKER],
        power = Some(2),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::NthSpellCast {
            n: 1,
            filter: &Filter::ControlledByYou
        },
        &[
            Effect::ChoosePlayerAtRandom {
                among: PlayerRel::EachOpponent
            },
            Effect::CaptureAffected {
                first: &[Effect::ChooseCard {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Battlefield,
                    filter: &THEIR_PLANESWALKER,
                    min: 0,
                    max: Amount::Fixed(1),
                    movement: ChooseMove::None,
                    then: &[]
                }],
                then: &[Effect::IfCondition {
                    condition: Condition::AmountAtLeast(Amount::RememberedCount, 1),
                    then: &[Effect::DealDamageEach {
                        amount: Amount::EventManaValue,
                        filter: &Filter::IsRemembered
                    }],
                    otherwise: &[Effect::DealDamage {
                        amount: Amount::EventManaValue,
                        target: TargetSpec::Player(PlayerRel::Chosen)
                    }]
                }]
            },
        ]
    )],
);
