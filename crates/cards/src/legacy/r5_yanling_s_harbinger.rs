//! Yanling's Harbinger as rules revision 5 holds it: its "you may" was asked
//! twice, one question inside the other. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SEARCH1: Filter = Filter::Named("Mu Yanling, Celestial Wind");

card!(
    index = index::YANLING_S_HARBINGER,
    oracle_id = "c4bf4397-22e5-458d-b9d1-3f3a0a27e9e5",
    scryfall_id = "93aca389-6830-4297-97bc-e3a2a1a1d41a",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Yanling's Harbinger",
        mana_cost = mana!("{3}{U}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::BIRD],
        power = Some(2),
        toughness = Some(4),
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
