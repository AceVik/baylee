//! White Plume Adventurer as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::WHITE_PLUME_ADVENTURER,
    oracle_id = "51f091a7-9b0b-4362-8e9c-c174752f369b",
    scryfall_id = "b256ddc8-8b12-434c-a610-1a872e948f2f",
    color_identity = ColorSet::from_slice(&[Color::White]),
    faces = &[face!(
        name = "White Plume Adventurer",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ORC, subtypes::creature::CLERIC],
        power = Some(3),
        toughness = Some(3),
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
