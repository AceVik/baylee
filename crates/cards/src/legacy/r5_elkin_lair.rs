//! Elkin Lair as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::ELKIN_LAIR,
    oracle_id = "b3488947-7142-4e6c-9c92-2728469b3ad9",
    scryfall_id = "bcb625ba-3718-4988-962c-bf2e11eb4c16",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    faces = &[face!(
        name = "Elkin Lair",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::ENCHANTMENT,
        supertypes = SupertypeSet::WORLD,
    ),],
);
