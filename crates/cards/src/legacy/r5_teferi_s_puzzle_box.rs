//! Teferi's Puzzle Box as rules revision 5 holds it: a stub. Fixed in revision
//! 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from
//! before the fix, so a record from before it replays with the hashes it holds.
//! Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::TEFERI_S_PUZZLE_BOX,
    oracle_id = "37abcc92-9466-47ea-9e0b-5eda2eb62c8e",
    scryfall_id = "415e81e9-ca65-4bc0-8aab-d905d58fe6cc",
    faces = &[face!(
        name = "Teferi's Puzzle Box",
        mana_cost = mana!("{4}"),
        types = TypeSet::ARTIFACT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
