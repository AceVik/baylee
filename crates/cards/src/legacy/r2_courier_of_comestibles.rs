//! Courier of Comestibles as rules revision 2 holds it: the definition the
//! reader wrote before reader rules this file had not been regenerated through,
//! until the full run of 17.12.2026. Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SEARCH1: Filter = Filter::HasSubtype(subtypes::artifact::FOOD);

card!(
    index = index::COURIER_OF_COMESTIBLES,
    oracle_id = "049d8b06-db90-4b9c-8195-d987b3ef1005",
    scryfall_id = "53f5f704-2265-42bb-bff5-fd9d85bc2bfb",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Courier of Comestibles",
        mana_cost = mana!("{1}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::CITIZEN],
        power = Some(1),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::CaptureAffected {
            first: &[Effect::SearchLibrary {
                filter: &SEARCH1,
                finds: &[Find::HAND],
                optional: true
            }],
            then: &[Effect::IfCondition {
                condition: Condition::AmountCompare {
                    left: &Amount::RememberedCount,
                    op: AmountCmp::Equal,
                    right: &Amount::Fixed(0)
                },
                then: &[Effect::CreateToken {
                    token: &generated_tokens::FOOD
                }],
                otherwise: &[]
            }]
        }]
    ),],
);
