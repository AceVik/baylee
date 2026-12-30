//! Frenetic Raptor before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::FRENETIC_RAPTOR,
    oracle_id = "4b875669-f5c4-4f52-95be-ac52b0e33ce1",
    scryfall_id = "8f6bc3c0-2d6e-4a09-84c4-b26a352186bb",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Frenetic Raptor",
        mana_cost = mana!("{5}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DINOSAUR, subtypes::creature::BEAST],
        power = Some(6),
        toughness = Some(6),
    ),],
    abilities = &[static_ability!(
        Filter::And(&[
            Filter::CREATURE,
            Filter::HasSubtype(subtypes::creature::BEAST)
        ]),
        Modifier::AddKeyword(KeywordSet::CANT_BLOCK)
    ),],
);
