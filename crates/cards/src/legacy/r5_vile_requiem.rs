//! Vile Requiem as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::VILE_REQUIEM,
    oracle_id = "a72213e7-16f0-4fbe-91d3-750ca51a4336",
    scryfall_id = "2be44b37-2383-4bf4-ba30-d8d4e2cb8939",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    faces = &[face!(
        name = "Vile Requiem",
        mana_cost = mana!("{2}{B}{B}"),
        types = TypeSet::ENCHANTMENT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
