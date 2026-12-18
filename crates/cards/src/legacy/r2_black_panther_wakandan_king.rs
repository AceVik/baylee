//! Black Panther, Wakandan King as rules revision 2 holds it: the definition
//! the reader wrote before reader rules this file had not been regenerated
//! through, until the full run of 17.12.2026. Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::Or(&[
    Filter::This,
    Filter::And(&[Filter::CREATURE, Filter::ControlledByYou, Filter::Another]),
]);

card!(
    index = index::BLACK_PANTHER_WAKANDAN_KING,
    oracle_id = "48deff27-b421-430b-a484-55b4a593010a",
    scryfall_id = "a1b11ef2-2285-40eb-b11c-223c159e3d1f",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::White]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FIRST_STRIKE,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Black Panther, Wakandan King",
        mana_cost = mana!("{G}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[
            subtypes::creature::HUMAN,
            subtypes::creature::NOBLE,
            subtypes::creature::HERO
        ],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        triggered!(
            Trigger::EntersBattlefield(&TRIGGER1),
            &[Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_LAND)))
        ),
        activated!(
            cost!("{3}"),
            &[
                Effect::PumpTarget {
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::EMPTY,
                    duration: Duration::UntilEndOfTurn
                },
                Effect::MoveCounters {
                    from: MoveCounterSource::Slot(TargetSlot::First),
                    to: MoveCounterDest::Slot(TargetSlot::Second),
                    kind: Some(CounterKind::P1P1),
                    count: MoveCounterCount::All
                },
                Effect::IfCondition {
                    condition: Condition::AmountAtLeast(Amount::ThisWay(ThisWay::CountersMoved), 1),
                    then: &[Effect::GainLife {
                        amount: Amount::ThisWay(ThisWay::CountersMoved)
                    }],
                    otherwise: &[]
                },
                Effect::IfCondition {
                    condition: Condition::AmountAtLeast(Amount::ThisWay(ThisWay::CountersMoved), 1),
                    then: &[Effect::draw(1)],
                    otherwise: &[]
                }
            ],
            target = Some(TargetSpec::Object(&Filter::YOUR_LAND)),
            second_targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
        ),
    ],
);
