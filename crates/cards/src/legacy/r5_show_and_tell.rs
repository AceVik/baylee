//! Show and Tell as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::SHOW_AND_TELL,
    oracle_id = "b83a3ba0-249e-4c39-bbf0-cb005413f7d2",
    scryfall_id = "4b851c17-55ed-4671-b471-dc7b34944432",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    faces = &[face!(
        name = "Show and Tell",
        mana_cost = mana!("{2}{U}"),
        types = TypeSet::SORCERY,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
