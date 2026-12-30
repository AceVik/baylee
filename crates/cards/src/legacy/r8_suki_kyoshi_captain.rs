//! Suki, Kyoshi Captain before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static PUMP_ALL1: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::WARRIOR),
    Filter::Attacking,
    Filter::ControlledByYou,
]);

card!(
    index = index::SUKI_KYOSHI_CAPTAIN,
    oracle_id = "558513bb-a76d-434a-98fc-3707a5d8886a",
    scryfall_id = "97f713ae-c70a-401c-ad10-323f1d7b8f47",
    color_identity = ColorSet::from_slice(&[Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Suki, Kyoshi Captain",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[
            subtypes::creature::HUMAN,
            subtypes::creature::WARRIOR,
            subtypes::creature::ALLY
        ],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::WARRIOR),
                Filter::Another,
                Filter::ControlledByYou
            ]),
            Modifier::ModifyPT(1, 1)
        ),
        activated!(
            cost!("{3}{W}"),
            &[Effect::PumpFilter {
                filter: &PUMP_ALL1,
                controlled_by: None,
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::DOUBLE_STRIKE,
                duration: Duration::UntilEndOfTurn
            }]
        ),
    ],
);
