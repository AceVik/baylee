//! Gilded Light as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::GILDED_LIGHT,
    oracle_id = "f7e7b2aa-9fd2-41dd-b11e-3a233530dc83",
    scryfall_id = "8ff59aa2-5e97-4e6c-b568-470ac2371bd7",
    color_identity = ColorSet::from_slice(&[Color::White]),
    faces = &[face!(
        name = "Gilded Light",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::INSTANT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
