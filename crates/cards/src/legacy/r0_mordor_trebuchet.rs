//! Mordor Trebuchet as rules revision 0 plays it.
//! The token it makes is sacrificed at the delayed time by whoever controls
//! it then (fixed in revision 1: only by the ability's controller, while
//! they control it, CR 701.21a). A verbatim copy of the definition from
//! before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::Or(&[
    Filter::And(&[
        Filter::HasSubtype(subtypes::creature::GOBLIN),
        Filter::ControlledByYou,
    ]),
    Filter::And(&[
        Filter::HasSubtype(subtypes::creature::ORC),
        Filter::ControlledByYou,
    ]),
]);

card!(
    index = index::MORDOR_TREBUCHET,
    oracle_id = "8a8e0d0a-1101-45b6-8f70-1de2c07bc369",
    scryfall_id = "648bc8ae-1798-4c2f-a372-0487a90ba4d3",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    keywords = KeywordSet::DEFENDER,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Mordor Trebuchet",
        mana_cost = mana!("{2}{B}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::WALL],
        power = Some(1),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::OneOrMoreAttack(&TRIGGER1),
        &[
            Effect::CreateTokenAttacking {
                token: &generated_tokens::BALLISTIC_BOULDER_ARTIFACT_2_1_FLYING,
                amount: Amount::Fixed(1),
                sacrifice_at_next_end_step: false
            },
            Effect::RegisterDelayedTrigger {
                when: DelayedTriggerWhen::AtStep {
                    step: DelayedStep::CombatEnd,
                    whose: None,
                    this_turn_only: true,
                    recurring: false
                },
                condition: None,
                targets: None,
                remember: TriggerRemember::EachCreatedToken,
                effects: &[Effect::SacrificeEvent]
            }
        ]
    ),],
);
