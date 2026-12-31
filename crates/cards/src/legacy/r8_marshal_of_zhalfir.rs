//! Marshal of Zhalfir before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::MARSHAL_OF_ZHALFIR,
    oracle_id = "9ad01fb2-2ba7-447a-a5ef-e57d46421635",
    scryfall_id = "c2418f5c-a85f-4249-8a53-c94b011b9714",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Marshal of Zhalfir",
        mana_cost = mana!("{W}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::KNIGHT],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::KNIGHT),
                Filter::Another,
                Filter::ControlledByYou
            ]),
            Modifier::ModifyPT(1, 1)
        ),
        activated!(
            cost!("{W}{U}", TapSelf),
            &[Effect::TapTarget],
            target = Some(TargetSpec::Object(&Filter::ANOTHER_CREATURE))
        ),
    ],
);
