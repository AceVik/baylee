//! Necromancy as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::NECROMANCY,
    oracle_id = "699b192c-f3f2-4ac5-9ca9-e35bcf08ad8a",
    scryfall_id = "3dd34a1a-e76b-46ee-be8d-5f7f4a092648",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    faces = &[face!(
        name = "Necromancy",
        mana_cost = mana!("{2}{B}"),
        types = TypeSet::ENCHANTMENT,
    ),],
);
