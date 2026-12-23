//! Death Wish as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::DEATH_WISH,
    oracle_id = "ff0ca1a4-da67-407c-a5c0-998a35eb7d8d",
    scryfall_id = "7bf134c9-a50d-4eff-a5a8-7cfe6a010080",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    faces = &[face!(
        name = "Death Wish",
        mana_cost = mana!("{1}{B}{B}"),
        types = TypeSet::SORCERY,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
