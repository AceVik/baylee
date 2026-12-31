//! Deepway Navigator before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static UNTAP_ALL1: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::MERFOLK),
    Filter::Another,
    Filter::ControlledByYou,
]);

static COUNT2: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::MERFOLK),
]);

card!(
    index = index::DEEPWAY_NAVIGATOR,
    oracle_id = "812df594-75af-494f-be09-5f9633aca46a",
    scryfall_id = "d988e28b-fa60-4b60-8229-7a15932c784b",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::White]),
    keywords = KeywordSet::FLASH,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Deepway Navigator",
        mana_cost = mana!("{W}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::MERFOLK, subtypes::creature::WIZARD],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::UntapAll {
                filter: &UNTAP_ALL1
            }]
        ),
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::MERFOLK),
                Filter::ControlledByYou
            ]),
            Modifier::ModifyPT(1, 0),
            condition = Some(Condition::AmountAtLeast(
                Amount::CreaturesAttackedThisTurn {
                    filter: &COUNT2,
                    controller: PlayerRel::You
                },
                3
            ))
        ),
    ],
);
