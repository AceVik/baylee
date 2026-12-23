//! Serra Avatar as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SERRA_AVATAR,
    oracle_id = "c363725f-15cf-4955-aaf1-536b1f8daaed",
    scryfall_id = "288b0976-78e8-4fbe-8607-2e55d8761d3e",
    color_identity = ColorSet::from_slice(&[Color::White]),
    faces = &[face!(
        name = "Serra Avatar",
        mana_cost = mana!("{4}{W}{W}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::AVATAR],
        power = Some(0),
        toughness = Some(0),
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
