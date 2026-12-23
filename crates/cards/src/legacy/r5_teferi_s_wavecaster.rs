//! Teferi's Wavecaster as rules revision 5 holds it: its "you may" was asked
//! twice, one question inside the other. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SEARCH1: Filter = Filter::Named("Teferi, Timeless Voyager");

card!(
    index = index::TEFERI_S_WAVECASTER,
    oracle_id = "b3f6e68e-9490-4719-8d2e-d1ec22a96132",
    scryfall_id = "d67e4c42-a44f-456b-87e7-21ca56dc4630",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    keywords = KeywordSet::FLASH,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Teferi's Wavecaster",
        mana_cost = mana!("{3}{U}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::MERFOLK, subtypes::creature::WIZARD],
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
