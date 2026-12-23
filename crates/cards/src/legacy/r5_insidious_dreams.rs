//! Insidious Dreams as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::INSIDIOUS_DREAMS,
    oracle_id = "4badd4e0-e5d7-4516-b220-cea2b02c79aa",
    scryfall_id = "e8a29622-23a6-42c7-8e56-690613572c94",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    faces = &[face!(
        name = "Insidious Dreams",
        mana_cost = mana!("{3}{B}"),
        types = TypeSet::INSTANT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
