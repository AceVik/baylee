//! Planar Void as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::PLANAR_VOID,
    oracle_id = "994e27e1-0bff-47c9-a1e6-b9e3ae4ffb1e",
    scryfall_id = "b035c718-ac11-4c97-a9bb-0cd88dc71904",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    faces = &[face!(
        name = "Planar Void",
        mana_cost = mana!("{B}"),
        types = TypeSet::ENCHANTMENT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
