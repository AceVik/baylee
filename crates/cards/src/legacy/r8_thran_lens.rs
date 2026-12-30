//! Thran Lens as rules revision 8 holds it: The color change also reached
//! spells on the stack. Fixed in revision 9 (`COMPAT(rules_revision 9)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::THRAN_LENS,
    oracle_id = "0ac723bf-ce86-4028-a693-0ef498e4c82d",
    scryfall_id = "200c3666-5ba0-4f0a-adbe-a97af0aa28d1",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Thran Lens",
        mana_cost = mana!("{2}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[static_ability!(
        Filter::Any,
        Modifier::SetColor(ColorSet::EMPTY),
    )],
);
