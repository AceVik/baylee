//! Rising Waters as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::RISING_WATERS,
    oracle_id = "d4cbf380-1a05-48ea-9187-de931b00866d",
    scryfall_id = "ec9c84db-cf45-43e1-b38f-8bbf53cf088b",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    faces = &[face!(
        name = "Rising Waters",
        mana_cost = mana!("{3}{U}"),
        types = TypeSet::ENCHANTMENT,
    ),],
);
