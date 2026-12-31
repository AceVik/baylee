//! Huatli, Dinosaur Knight before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::DINOSAUR),
    Filter::ControlledByYou,
]);

static TARGET2: Filter = Filter::And(&[Filter::CREATURE, Filter::Not(&Filter::ControlledByYou)]);

static PUMP_ALL3: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::DINOSAUR),
    Filter::ControlledByYou,
]);

card!(
    index = index::HUATLI_DINOSAUR_KNIGHT,
    oracle_id = "04aa210a-235f-4e07-87d1-0d28cdf6888b",
    scryfall_id = "6a5a6f7b-149d-46d3-9814-d38a302db17c",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Huatli, Dinosaur Knight",
        mana_cost = mana!("{4}{R}{W}"),
        types = TypeSet::PLANESWALKER,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::planeswalker::HUATLI],
        loyalty = Some(4),
    ),],
    abilities = &[
        loyalty!(
            2,
            &[Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(2)
            }],
            targets = Some(TargetReq::up_to_one(TargetSpec::Object(&TARGET1)))
        ),
        loyalty!(
            -3,
            &[Effect::DamageEqualToPower {
                dealer: TargetSlot::First,
                to: TargetSlot::Second
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1))),
            second_targets = Some(TargetReq::one(TargetSpec::Object(&TARGET2)))
        ),
        loyalty!(
            -7,
            &[Effect::PumpFilter {
                filter: &PUMP_ALL3,
                controlled_by: None,
                power: Amount::Fixed(4),
                toughness: Amount::Fixed(4),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            }]
        ),
    ],
);
