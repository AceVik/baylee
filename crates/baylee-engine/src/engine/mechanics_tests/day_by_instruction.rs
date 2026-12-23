//! It becomes day or night because a spell or ability says so (CR 732.1),
//! played by a card nobody printed: what it already is, it does not become,
//! and what watches for the change sees only a change.

use super::*;
use crate::turn::DayNight;
use baylee_cards_dsl::DayOrNight;

const DIAL: u32 = 7599;

static DIAL_ABILITIES: &[AbilityDef] = &[
    free(&[Effect::BecomeDayOrNight(DayOrNight::Day)], None),
    free(&[Effect::BecomeDayOrNight(DayOrNight::Night)], None),
    free(&[Effect::BecomeDayOrNight(DayOrNight::TheOther)], None),
];

fn turn(engine: &mut Bench, ability: u32) -> (Option<DayNight>, usize) {
    let dial = the(engine, ZoneLocation::Battlefield, DIAL);
    activate(engine, me(), dial, ability);
    settle(engine, me());
    let changes = engine
        .state()
        .journal
        .entries()
        .iter()
        .filter(|entry| matches!(entry.event, crate::event::GameEvent::DayNightChanged { .. }))
        .count();
    (engine.state().day_night, changes)
}

#[test]
fn it_becomes_what_the_instruction_says_once() {
    let mut engine = bench_now(
        7_599,
        vec![card(
            DIAL,
            face("Dial", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            DIAL_ABILITIES,
        )],
        [Seat::with(&[DIAL]).at(20), Seat::with(&[]).at(20)],
    );
    to_main(&mut engine, me());
    assert_eq!(engine.state().day_night, None);
    // Neither yet, so "otherwise" is night.
    assert_eq!(turn(&mut engine, 2), (Some(DayNight::Night), 1));
    assert_eq!(turn(&mut engine, 1), (Some(DayNight::Night), 1));
    assert_eq!(turn(&mut engine, 2), (Some(DayNight::Day), 2));
    assert_eq!(turn(&mut engine, 0), (Some(DayNight::Day), 2));
    assert_eq!(turn(&mut engine, 1), (Some(DayNight::Night), 3));
}
