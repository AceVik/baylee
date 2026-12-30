//! Regal Imperiosaur before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::REGAL_IMPERIOSAUR,
    oracle_id = "83a76601-ef59-4888-af70-5088dd1f504c",
    scryfall_id = "36f569cc-ed09-4c27-b753-18b22ad7f425",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Regal Imperiosaur",
        mana_cost = mana!("{1}{G}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DINOSAUR],
        power = Some(5),
        toughness = Some(4),
    ),],
    abilities = &[static_ability!(
        Filter::And(&[
            Filter::CREATURE,
            Filter::HasSubtype(subtypes::creature::DINOSAUR),
            Filter::Another,
            Filter::ControlledByYou
        ]),
        Modifier::ModifyPT(1, 1)
    ),],
);
