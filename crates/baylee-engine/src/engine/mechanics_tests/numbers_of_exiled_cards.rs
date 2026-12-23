//! Numbers read off the cards exiled with a permanent: their powers and
//! toughnesses added together, their colors, and one mana of each of these.

use super::*;
use baylee_cards_dsl::{
    Amount, CardsNumber, Filter, ManaDistribution, ManaSource, TargetSpec, ZoneSel, mana_ability,
};
use baylee_core::mana::ManaColor;

const KEEPER: u32 = 99_602;
const RED: u32 = 99_603;
const GREEN: u32 = 99_604;

const fn gains(what: CardsNumber) -> Effect {
    Effect::GainLife {
        amount: Amount::OfCardsInZone {
            what,
            zone: ZoneSel::LinkedExile,
            filter: &Filter::Any,
        },
    }
}

static KEEPS: &[AbilityDef] = &[
    free(
        &[Effect::ExileTargetsWithSource],
        Some(TargetReq::up_to(TargetSpec::Object(&Filter::CREATURE), 3)),
    ),
    free(&[gains(CardsNumber::TotalPower)], None),
    free(&[gains(CardsNumber::TotalToughness)], None),
    free(&[gains(CardsNumber::Colors)], None),
    mana_ability!(&[Effect::AddMana {
        source: ManaSource::ExiledWithSource,
        amount: Amount::Fixed(2),
        distribution: ManaDistribution::EachColor,
        restriction: None,
    }]),
];

fn keeper(seed: u64) -> Bench {
    let mut engine = bench_now(
        seed,
        vec![
            card(
                KEEPER,
                face("Keeper", "{1}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                KEEPS,
            ),
            card(
                RED,
                creature_face("Red", "{R}", 3, 1),
                KeywordSet::EMPTY,
                &[],
            ),
            card(
                GREEN,
                creature_face("Green", "{G}", 2, 4),
                KeywordSet::EMPTY,
                &[],
            ),
        ],
        [Seat::with(&[KEEPER, RED, GREEN, GREEN]), Seat::default()],
    );
    to_main(&mut engine, me());
    engine
}

/// How much life ability `index` gains.
fn gained(engine: &mut Bench, index: u32) -> i32 {
    let source = the(engine, ZoneLocation::Battlefield, KEEPER);
    let before = life(engine, me());
    activate(engine, me(), source, index);
    settle(engine, me());
    life(engine, me()) - before
}

#[test]
fn the_exiled_cards_are_added_up_and_their_colors_counted_once() {
    let mut engine = keeper(810);
    assert_eq!([1, 2, 3].map(|index| gained(&mut engine, index)), [0, 0, 0]);
    let source = the(&engine, ZoneLocation::Battlefield, KEEPER);
    let mut taken = objects(&engine, ZoneLocation::Battlefield, GREEN);
    taken.push(the(&engine, ZoneLocation::Battlefield, RED));
    activate(&mut engine, me(), source, 0);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: taken,
                players: vec![],
            },
        )
        .expect("three creatures");
    settle(&mut engine, me());
    assert_eq!([1, 2, 3].map(|index| gained(&mut engine, index)), [7, 9, 2]);
    // Two mana of each of the two colors, and nobody is asked.
    activate(&mut engine, me(), source, 4);
    assert!(matches!(engine.pending(), Pending::Priority { .. }));
    let pool = &engine.state().players[0].mana_pool;
    let has =
        [ManaColor::Red, ManaColor::Green, ManaColor::Blue].map(|color| pool.available(color));
    assert_eq!(has, [2, 2, 0]);
}
