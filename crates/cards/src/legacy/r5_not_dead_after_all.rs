//! Not Dead After All as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::NOT_DEAD_AFTER_ALL,
    oracle_id = "380c367f-73ea-485f-a37b-5af0ba160893",
    scryfall_id = "d01a2b68-efe6-4027-846d-db7b19d9eef6",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    faces = &[face!(
        name = "Not Dead After All",
        mana_cost = mana!("{B}"),
        types = TypeSet::INSTANT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
