//! Domri's Nodorog as rules revision 5 holds it: its "you may" was asked twice,
//! one question inside the other. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SEARCH1: Filter = Filter::Named("Domri, City Smasher");

card!(
    index = index::DOMRI_S_NODOROG,
    oracle_id = "3992209a-0a28-449d-8ba5-f75e861a79b4",
    scryfall_id = "1abe58d8-67d1-4719-8e84-27747dea3506",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::Red]),
    keywords = KeywordSet::TRAMPLE,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Domri's Nodorog",
        mana_cost = mana!("{3}{R}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::BEAST],
        power = Some(5),
        toughness = Some(2),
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
