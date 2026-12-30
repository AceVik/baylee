//! Goblin King before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::GOBLIN_KING,
    oracle_id = "d236b3fc-0d3f-4d99-875d-e32a33fe5767",
    scryfall_id = "4b266935-25ea-49c5-a1da-57c22a4362fd",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Goblin King",
        mana_cost = mana!("{1}{R}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::GOBLIN],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::GOBLIN),
                Filter::Another
            ]),
            Modifier::ModifyPT(1, 1)
        ),
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::GOBLIN),
                Filter::Another
            ]),
            Modifier::AddKeyword(KeywordSet::MOUNTAINWALK)
        ),
    ],
);
