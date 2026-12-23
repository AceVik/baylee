//! Chandra's Firemaw as rules revision 5 holds it: its "you may" was asked
//! twice, one question inside the other. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SEARCH1: Filter = Filter::Named("Chandra, Flame's Catalyst");

card!(
    index = index::CHANDRA_S_FIREMAW,
    oracle_id = "53b17c51-a216-484f-80df-3904284df0ea",
    scryfall_id = "76cf0b50-155f-4e65-9e48-88b378ad93a1",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    keywords = KeywordSet::HASTE,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Chandra's Firemaw",
        mana_cost = mana!("{3}{R}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HELLION],
        power = Some(4),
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
