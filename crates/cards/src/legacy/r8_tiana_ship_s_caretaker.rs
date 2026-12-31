//! Tiana, Ship's Caretaker before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::Or(&[
    Filter::And(&[
        Filter::HasSubtype(subtypes::artifact::EQUIPMENT),
        Filter::ControlledByYou,
    ]),
    Filter::And(&[
        Filter::HasSubtype(subtypes::enchantment::AURA),
        Filter::ControlledByYou,
    ]),
]);

card!(
    index = index::TIANA_SHIP_S_CARETAKER,
    oracle_id = "80f8fb4c-cc6d-4b41-abb3-471dc96d4b2a",
    scryfall_id = "8030dc33-bead-4b1a-9270-fe19809044b9",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::White]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLYING.union(KeywordSet::FIRST_STRIKE),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Tiana, Ship's Caretaker",
        mana_cost = mana!("{3}{R}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::ANGEL, subtypes::creature::ARTIFICER],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::Dies(&TRIGGER1),
        &[Effect::MayDo {
            effects: &[Effect::RegisterDelayedTrigger {
                when: DelayedTriggerWhen::AtStep {
                    step: DelayedStep::EndStep,
                    whose: None,
                    this_turn_only: false,
                    recurring: false
                },
                condition: None,
                targets: None,
                remember: TriggerRemember::EventObject,
                effects: &[Effect::GraveyardToHand {
                    target: TargetSpec::EventObject
                }]
            }]
        }]
    ),],
);
