//! "Exile all … until this leaves the battlefield": every permanent the
//! filter takes is exiled by one ability and comes back with the others
//! (CR 610.3).

use super::*;
use baylee_cards_dsl::{
    Amount, ExileUntil, Filter, TargetSpec, Trigger, ZoneSel, spell, triggered,
};

const NET: u32 = 99_815;
const GIANT: u32 = 99_816;
const SPRITE: u32 = 99_817;
const COUNT: u32 = 99_818;

static GIANTS: Filter = Filter::And(&[Filter::CREATURE, Filter::PowerAtLeast(5)]);

static CATCHES: &[AbilityDef] = &[triggered!(
    Trigger::ETB,
    &[Effect::RepeatEachObject {
        zone: ZoneSel::Battlefield,
        filter: &GIANTS,
        only_found: false,
        then: &[Effect::ExileLinked {
            target: TargetSpec::EventObject,
            until: Some(ExileUntil::SourceLeavesBattlefield),
        }],
    }]
)];
/// "You gain life equal to the total toughness of creatures you control."
static COUNTS: &[AbilityDef] = &[spell!(&[Effect::GainLife {
    amount: Amount::TotalToughnessAmong(&Filter::YOUR_CREATURE),
}])];

fn table() -> Bench {
    let of = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let mut engine = bench_now(
        23,
        vec![
            of(NET, face("Net", "{0}", TypeSet::ARTIFACT), CATCHES),
            of(GIANT, creature_face("Giant", "{5}", 5, 6), &[]),
            of(SPRITE, creature_face("Sprite", "{1}", 1, 2), &[]),
            of(COUNT, face("Count", "{0}", TypeSet::SORCERY), COUNTS),
        ],
        [
            Seat::with(&[GIANT, SPRITE]).holding(&[NET, COUNT]).at(20),
            Seat::with(&[GIANT, GIANT, SPRITE]).at(20),
        ],
    );
    to_main(&mut engine, me());
    engine
}

fn cast(engine: &mut Bench, index: u32) {
    let card = the(engine, ZoneLocation::Hand(me()), index);
    engine
        .apply(me(), PlayerAction::CastSpell { card })
        .unwrap();
}

fn giants(engine: &Bench) -> usize {
    objects(engine, ZoneLocation::Battlefield, GIANT).len()
}

#[test]
fn all_of_them_go_and_all_of_them_come_back() {
    let mut engine = table();
    cast(&mut engine, NET);
    settle(&mut engine, me());
    assert_eq!(giants(&engine), 0);
    assert_eq!(
        objects(&engine, ZoneLocation::Battlefield, SPRITE).len(),
        2,
        "the small ones stay"
    );
    let net = the(&engine, ZoneLocation::Battlefield, NET);
    move_to_graveyard(&mut engine, me(), net);
    settle(&mut engine, me());
    assert_eq!(giants(&engine), 3);
}

/// The net is gone before its ability resolves: nothing moves (CR 610.3b).
#[test]
fn none_goes_once_the_net_is_gone() {
    let mut engine = table();
    cast(&mut engine, NET);
    walk_until(&mut engine, |e| {
        !objects(e, ZoneLocation::Battlefield, NET).is_empty()
    });
    assert!(!engine.state().zones.stack_is_empty(), "it has triggered");
    let net = the(&engine, ZoneLocation::Battlefield, NET);
    move_to_graveyard(&mut engine, me(), net);
    settle(&mut engine, me());
    assert_eq!(giants(&engine), 3);
}

#[test]
fn the_total_toughness_is_that_of_your_creatures() {
    let mut engine = table();
    cast(&mut engine, COUNT);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 28);
}
