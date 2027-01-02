//! "Each land with an everything counter on it is every land type in addition
//! to its other types" (`Modifier::AllLandTypes`, CR 205.3i, 305.6, 613.1d).

use super::*;
use baylee_cards_dsl::counters::EVERYTHING;
use baylee_cards_dsl::prelude::static_ability;
use baylee_cards_dsl::{Amount, Filter, Modifier, TargetSpec};
use baylee_core::generated::subtypes::land;
use baylee_core::mana::ManaColor;
use baylee_core::types::SubtypeSet;

const QUEEN: u32 = 99_700;
const WASTE: u32 = 99_701;

static QUEENS: &[AbilityDef] = &[
    static_ability!(
        Filter::And(&[Filter::LAND, Filter::HasCounter(EVERYTHING)]),
        Modifier::AllLandTypes
    ),
    free(
        &[Effect::AddCounter {
            kind: EVERYTHING,
            amount: Amount::Fixed(1),
        }],
        Some(TargetReq::one(TargetSpec::Object(&Filter::LAND))),
    ),
    free(&[Effect::SacrificeSelf], None),
];

fn table() -> Bench {
    let mut engine = bench_now(
        99_700,
        vec![
            card(
                QUEEN,
                face("Queen", "{0}", TypeSet::ENCHANTMENT),
                KeywordSet::EMPTY,
                QUEENS,
            ),
            card(
                WASTE,
                face("Waste", "", TypeSet::LAND),
                KeywordSet::EMPTY,
                &[],
            ),
        ],
        [Seat::with(&[QUEEN, WASTE]), Seat::with(&[WASTE])],
    );
    to_main(&mut engine, me());
    engine
}

fn types_of(engine: &Bench, land: ObjectId) -> SubtypeSet {
    engine
        .state()
        .object(land)
        .expect("a land")
        .characteristics()
        .subtypes
}

/// The counter of any player's land counts, a land without one is left alone,
/// and the types bring the mana abilities of the basic ones with them.
#[test]
fn a_land_has_every_land_type_and_taps_for_any_color() {
    let mut engine = table();
    let queen = the(&engine, ZoneLocation::Battlefield, QUEEN);
    let wastes = objects(&engine, ZoneLocation::Battlefield, WASTE);
    assert!(
        offer(&engine).1.mana_abilities.is_empty(),
        "a land without a type has no mana"
    );
    for land in &wastes {
        activate(&mut engine, me(), queen, 1);
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![*land],
                    players: vec![],
                },
            )
            .expect("any land is a target");
        settle(&mut engine, me());
        for other in &wastes {
            let marked = other <= land;
            let expected = if marked {
                SubtypeSet::EVERY_LAND_TYPE
            } else {
                SubtypeSet::EMPTY
            };
            assert_eq!(types_of(&engine, *other), expected);
        }
    }
    let mine = wastes
        .iter()
        .copied()
        .find(|land| engine.state().object(*land).expect("land").controller == me())
        .expect("my land");
    assert!(types_of(&engine, mine).contains(land::DESERT));
    assert_eq!(offer(&engine).1.mana_abilities, [mine]);
    engine
        .apply(me(), PlayerAction::ActivateManaAbility { source: mine })
        .expect("the land taps");
    let Pending::ChooseColor { options, .. } = engine.pending().clone() else {
        panic!("five colors to choose from: {:?}", engine.pending())
    };
    assert_eq!(options.len(), 5);
    engine
        .apply(me(), PlayerAction::ChooseColor(ManaColor::Red))
        .expect("red of the Mountain");
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Red),
        1
    );
}

/// With the ability gone the counter stays and says nothing.
#[test]
fn the_counter_alone_is_no_type() {
    let mut engine = table();
    let queen = the(&engine, ZoneLocation::Battlefield, QUEEN);
    let waste = objects(&engine, ZoneLocation::Battlefield, WASTE)[0];
    activate(&mut engine, me(), queen, 1);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![waste],
                players: vec![],
            },
        )
        .expect("the land is a target");
    settle(&mut engine, me());
    assert_eq!(types_of(&engine, waste), SubtypeSet::EVERY_LAND_TYPE);
    activate(&mut engine, me(), queen, 2);
    settle(&mut engine, me());
    assert_eq!(types_of(&engine, waste), SubtypeSet::EMPTY);
    let counters = &engine.state().object(waste).expect("land").counters;
    assert_eq!(counters.get(EVERYTHING), 1);
}
