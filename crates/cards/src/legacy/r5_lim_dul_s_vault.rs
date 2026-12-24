//! Lim-Dûl's Vault as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::LIM_DUL_S_VAULT,
    oracle_id = "3f8e7a45-4c6e-4ee6-93d0-b7de9715ec97",
    scryfall_id = "cec89c38-0b72-44b0-ac6c-7eb9503e1256",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Blue]),
    faces = &[face!(
        name = "Lim-Dûl's Vault",
        mana_cost = mana!("{U}{B}"),
        types = TypeSet::INSTANT,
    ),],
);
