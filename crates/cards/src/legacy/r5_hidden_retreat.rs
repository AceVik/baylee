//! Hidden Retreat as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::HIDDEN_RETREAT,
    oracle_id = "a116329a-343e-4f10-a122-38bf8b5ac2c8",
    scryfall_id = "5be86f1f-c85a-4396-aa16-a39fbf493c96",
    color_identity = ColorSet::from_slice(&[Color::White]),
    faces = &[face!(
        name = "Hidden Retreat",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::ENCHANTMENT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
