//! Raiyuu, Storm's Edge — {2}{R}{W} — Legendary Creature — Human Samurai
//! Oracle: First strike
//! Oracle: Whenever a Samurai or Warrior you control attacks alone, untap it. If it's the first combat phase of the turn, there is an additional combat phase after this phase.
//! Set: NEO #232 — Kamigawa: Neon Dynasty | Scryfall ID: 37748b74-0eda-4b20-a08f-faa418adb9ff | Oracle ID: 9028f726-50c7-49f3-8386-e584415dcba2
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static FIGHTER: Filter = Filter::And(&[
    Filter::Or(&[
        Filter::HasSubtype(subtypes::creature::SAMURAI),
        Filter::HasSubtype(subtypes::creature::WARRIOR),
    ]),
    Filter::ControlledByYou,
]);

card!(
    index = index::RAIYUU_STORM_S_EDGE,
    oracle_id = "9028f726-50c7-49f3-8386-e584415dcba2",
    scryfall_id = "37748b74-0eda-4b20-a08f-faa418adb9ff",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::White]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FIRST_STRIKE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Raiyuu, Storm's Edge",
        mana_cost = mana!("{2}{R}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SAMURAI],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::AttacksAlone(&FIGHTER),
        &[
            Effect::UntapAll {
                filter: &Filter::Reference
            },
            Effect::IfCondition {
                condition: Condition::FirstCombatPhaseOfTurn,
                then: &[Effect::AdditionalCombatPhase {
                    followed_by_main_phase: false
                }],
                otherwise: &[]
            }
        ]
    ),],
);
