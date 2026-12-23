//! Sun-Blessed Mount as rules revision 5 holds it: its "you may" was asked
//! twice, one question inside the other. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SEARCH1: Filter = Filter::Named("Huatli, Dinosaur Knight");

card!(
    index = index::SUN_BLESSED_MOUNT,
    oracle_id = "139b0fd5-8aa7-4b36-ab5d-cbf398381c6d",
    scryfall_id = "6f06ac1f-0bae-4aaa-9ff4-28c806828c40",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Sun-Blessed Mount",
        mana_cost = mana!("{3}{R}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DINOSAUR],
        power = Some(4),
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
