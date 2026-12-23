//! Old Thrush as rules revision 5 holds it: it searches without asking whether
//! to, and a search declined still counts as one. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SEARCH1: Filter = Filter::And(&[Filter::LAND, Filter::HasSupertype(SupertypeSet::BASIC)]);

card!(
    index = index::OLD_THRUSH,
    oracle_id = "c8259b0e-131f-44f0-86d4-7c4d711b328d",
    scryfall_id = "3ad02b56-13ec-46ef-92bd-ae078b8bb517",
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Old Thrush",
        mana_cost = mana!("{2}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::BIRD],
        power = Some(1),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[
            Effect::gain_life(2),
            Effect::SearchLibrary {
                filter: &SEARCH1,
                finds: &[Find::TOP_OF_LIBRARY],
                optional: true
            }
        ]
    ),],
);
