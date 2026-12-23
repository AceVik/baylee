//! Ashiok's Forerunner as rules revision 5 holds it: its "you may" was asked
//! twice, one question inside the other. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SEARCH1: Filter = Filter::Named("Ashiok, Sculptor of Fears");

card!(
    index = index::ASHIOK_S_FORERUNNER,
    oracle_id = "06d2a96c-4f4d-4a4a-ac48-6f0fbc9d0afd",
    scryfall_id = "781bfbae-acd9-4583-88d2-d31978eef565",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Blue]),
    keywords = KeywordSet::FLASH,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Ashiok's Forerunner",
        mana_cost = mana!("{3}{U}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WIZARD],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::MayDo {
            effects: &[Effect::MayDo {
                effects: &[Effect::SearchLibraryOrGraveyard {
                    filter: &SEARCH1,
                    find: &Find::HAND
                }]
            }]
        }]
    ),],
);
