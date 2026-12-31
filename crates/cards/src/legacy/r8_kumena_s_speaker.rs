//! Kumena's Speaker before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CHECK1: Filter = Filter::Or(&[
    Filter::And(&[
        Filter::HasSubtype(subtypes::land::ISLAND),
        Filter::ControlledByYou,
    ]),
    Filter::And(&[
        Filter::CREATURE,
        Filter::HasSubtype(subtypes::creature::MERFOLK),
        Filter::Another,
        Filter::ControlledByYou,
    ]),
]);

card!(
    index = index::KUMENA_S_SPEAKER,
    oracle_id = "68b26aeb-4952-4ca1-9b4a-82bdca16461b",
    scryfall_id = "52e96ddf-ac9e-4cc5-8c9a-afee421d99a6",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Kumena's Speaker",
        mana_cost = mana!("{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::MERFOLK, subtypes::creature::SHAMAN],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[static_ability!(
        Filter::This,
        Modifier::ModifyPT(1, 1),
        condition = Some(Condition::AmountAtLeast(
            Amount::CountOf {
                filter: &CHECK1,
                zone: ZoneSel::Battlefield
            },
            1
        ))
    ),],
);
