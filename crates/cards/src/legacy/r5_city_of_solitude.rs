//! City of Solitude as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::CITY_OF_SOLITUDE,
    oracle_id = "671458ac-7441-4332-9e59-a42ec8b62f31",
    scryfall_id = "be499b81-bb2d-4f1d-9deb-c8bfcdca8e13",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    faces = &[face!(
        name = "City of Solitude",
        mana_cost = mana!("{2}{G}"),
        types = TypeSet::ENCHANTMENT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
