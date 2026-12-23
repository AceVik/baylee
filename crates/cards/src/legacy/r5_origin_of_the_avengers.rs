//! Origin of the Avengers as rules revision 5 holds it: it takes in objects
//! with the type that are no creatures, or creatures of a teammate. Fixed in
//! revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the definition
//! from before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static PUT_FROM_HAND1: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::HERO),
    Filter::CmcAtMost(3),
]);

card!(
    index = index::ORIGIN_OF_THE_AVENGERS,
    oracle_id = "d7f3178d-7b7c-4346-af50-a7b0206bee22",
    scryfall_id = "9b0701e8-e365-425a-b897-92f4df9edcb8",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Origin of the Avengers",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::SAGA],
    ),],
    abilities = &[
        chapter!(1, &[Effect::scry(2)]),
        chapter!(
            2,
            &[Effect::CaptureAffected {
                first: &[Effect::PutFromHandOntoBattlefield {
                    tapped: false,
                    filter: &PUT_FROM_HAND1,
                    mana_value: None,
                    optional: true
                }],
                then: &[Effect::IfCondition {
                    condition: Condition::AmountCompare {
                        left: &Amount::RememberedCount,
                        op: AmountCmp::Equal,
                        right: &Amount::Fixed(0)
                    },
                    then: &[Effect::draw(1)],
                    otherwise: &[]
                }]
            }]
        ),
        chapter!(
            3,
            &[Effect::AddCounterFilter {
                filter: &Filter::YOUR_CREATURE,
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1)
            }]
        ),
    ],
);
