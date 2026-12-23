//! Tifa, Martial Artist — {1}{R}{G}{W} — Legendary Creature — Human Monk
//! Oracle: Melee (Whenever this creature attacks, it gets +1/+1 until end of turn for each opponent you attacked this combat.)
//! Oracle: Whenever one or more creatures you control with power 7 or greater deal combat damage to a player, untap all creatures you control. If it's the first combat phase of your turn, there is an additional combat phase after this phase.
//! Set: FIC #6 — Final Fantasy Commander | Scryfall ID: 31513afc-329c-4913-8fcd-945c39ec82b2 | Oracle ID: 0836c8d1-c453-4a3a-a52a-eb66839b8542
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static STRONG_CREATURE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::ControlledByYou,
    Filter::PowerAtLeast(7),
]);

card!(
    index = index::TIFA_MARTIAL_ARTIST,
    oracle_id = "0836c8d1-c453-4a3a-a52a-eb66839b8542",
    scryfall_id = "31513afc-329c-4913-8fcd-945c39ec82b2",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Red, Color::Green]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::MELEE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Tifa, Martial Artist",
        mana_cost = mana!("{1}{R}{G}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::MONK],
        power = Some(4),
        toughness = Some(4)
    )],
    abilities = &[triggered!(
        Trigger::OneOrMoreDealCombatDamageToPlayer(&STRONG_CREATURE),
        &[
            Effect::UntapAll {
                filter: &Filter::YOUR_CREATURE
            },
            Effect::IfCondition {
                condition: Condition::All(&[
                    Condition::YourTurn,
                    Condition::FirstCombatPhaseOfTurn
                ]),
                then: &[Effect::AdditionalCombatPhase {
                    followed_by_main_phase: false
                }],
                otherwise: &[]
            }
        ]
    )],
);
