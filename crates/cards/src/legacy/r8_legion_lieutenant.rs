//! Legion Lieutenant before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::LEGION_LIEUTENANT,
    oracle_id = "5fa1b2f0-3ba4-49db-9cb5-b6130e4c255e",
    scryfall_id = "85c6bd7d-537a-42fe-9c68-742bdf2e7025",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Legion Lieutenant",
        mana_cost = mana!("{W}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::VAMPIRE, subtypes::creature::KNIGHT],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[static_ability!(
        Filter::And(&[
            Filter::CREATURE,
            Filter::HasSubtype(subtypes::creature::VAMPIRE),
            Filter::Another,
            Filter::ControlledByYou
        ]),
        Modifier::ModifyPT(1, 1)
    ),],
);
