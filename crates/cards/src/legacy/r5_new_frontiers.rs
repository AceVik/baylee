//! New Frontiers as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::NEW_FRONTIERS,
    oracle_id = "71362163-2ac3-4f8b-86b9-34fe083e2095",
    scryfall_id = "fd1f6cfa-9576-4bb8-83db-33c2b147206d",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    faces = &[face!(
        name = "New Frontiers",
        mana_cost = mana!("{X}{G}"),
        types = TypeSet::SORCERY,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
