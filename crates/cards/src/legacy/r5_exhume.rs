//! Exhume as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::EXHUME,
    oracle_id = "fbe61f74-1b3c-4e12-8758-7029872c9ff1",
    scryfall_id = "a88b23ce-ce19-47da-b9f2-055a4d6bdc79",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    faces = &[face!(
        name = "Exhume",
        mana_cost = mana!("{1}{B}"),
        types = TypeSet::SORCERY,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
