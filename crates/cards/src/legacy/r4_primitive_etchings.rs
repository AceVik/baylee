//! Primitive Etchings as rules revision 4 holds it: a stub that plays nothing,
//! until the reader read "reveal the first card you draw each turn" on
//! 19.12.2026. Fixed in revision 5 (`COMPAT(rules_revision 5)`). A verbatim
//! copy of the definition from before the fix, so a record from before it
//! replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::PRIMITIVE_ETCHINGS,
    oracle_id = "dddda9a2-dc59-446d-bfc4-3240d12a3654",
    scryfall_id = "eae26b8d-c3af-42d1-94f4-56950ceac1c7",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    faces = &[face!(
        name = "Primitive Etchings",
        mana_cost = mana!("{2}{G}{G}"),
        types = TypeSet::ENCHANTMENT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
