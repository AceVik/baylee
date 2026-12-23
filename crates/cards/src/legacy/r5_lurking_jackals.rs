//! Lurking Jackals as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::LURKING_JACKALS,
    oracle_id = "e9e5e17a-95fc-41b7-af4f-aec4802960a0",
    scryfall_id = "97d082d8-f401-47ad-845c-77776ee647ba",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    faces = &[face!(
        name = "Lurking Jackals",
        mana_cost = mana!("{B}"),
        types = TypeSet::ENCHANTMENT,
    ),],
);
