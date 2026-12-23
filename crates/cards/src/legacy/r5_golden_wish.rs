//! Golden Wish as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::GOLDEN_WISH,
    oracle_id = "e5f25cbd-39e4-4806-8dba-9a552356696d",
    scryfall_id = "dc409ded-41f3-4f14-8199-72a9fe98bac0",
    color_identity = ColorSet::from_slice(&[Color::White]),
    faces = &[face!(
        name = "Golden Wish",
        mana_cost = mana!("{3}{W}{W}"),
        types = TypeSet::SORCERY,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
