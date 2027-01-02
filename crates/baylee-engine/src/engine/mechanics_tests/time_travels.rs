//! Time travel (CR 701.56a), played by cards nobody printed.
//!
//! - It is about each permanent of yours with a time counter on it and each
//!   suspended card you own: nobody else's, nothing without a counter, and
//!   no card in exile that has the counter without suspend.
//! - What was given a counter is not asked about again, so nothing gets both.
//! - A card whose last counter goes this way is cast without paying.
//! - Twice is two time travels, each with its own answers.

use super::*;
use baylee_cards_dsl::{
    Amount, CounterKind, Filter, RemoveCounterCount, RemoveCounterSubject, TargetSpec,
};
use baylee_core::mana::ManaCost;

const LOOP: u32 = 7583;
const TWICE: u32 = 7584;
const RELIC: u32 = 7585;
const IDOL: u32 = 7586;
const LATER: u32 = 7587;
const BEAR: u32 = 7588;
const WINDER: u32 = 99_790;

static LOOP_ABILITIES: &[AbilityDef] = &[free(&[Effect::TimeTravel], None)];
static TWICE_ABILITIES: &[AbilityDef] = &[free(&[Effect::TimeTravel, Effect::TimeTravel], None)];
/// "Target permanent or suspended card": one more counter, two fewer, back to
/// its owner's hand.
static WINDER_ABILITIES: &[AbilityDef] = &[
    free(
        &[Effect::AddCounter {
            kind: CounterKind::Time,
            amount: Amount::Fixed(1),
        }],
        Some(TargetReq::one(EITHER)),
    ),
    free(
        &[Effect::RemoveCounters {
            subject: RemoveCounterSubject::Targets,
            kind: Some(CounterKind::Time),
            count: RemoveCounterCount::Exact(Amount::Fixed(2)),
        }],
        Some(TargetReq::one(EITHER)),
    ),
    free(&[Effect::bounce(EITHER)], Some(TargetReq::one(EITHER))),
];
const EITHER: TargetSpec = TargetSpec::PermanentOrSuspended(&Filter::Any);
static LATER_ABILITIES: &[AbilityDef] = &[AbilityDef::Suspend {
    counters: 1,
    cost: ManaCost::parse("{G}"),
}];

/// A board of mine with these time counters on it, and `exiled` in my exile
/// with one each.
fn table(tool: u32, exiled: &[u32]) -> Bench {
    let thing = |index, name, abilities| {
        card(
            index,
            face(name, "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let mut engine = bench_now(
        7_583,
        vec![
            thing(LOOP, "Loop", LOOP_ABILITIES),
            thing(TWICE, "Twice", TWICE_ABILITIES),
            thing(WINDER, "Winder", WINDER_ABILITIES),
            thing(RELIC, "Relic", &[]),
            thing(IDOL, "Idol", &[]),
            card(
                LATER,
                creature_face("Later", "{4}{G}", 4, 4),
                KeywordSet::EMPTY,
                LATER_ABILITIES,
            ),
            card(
                BEAR,
                creature_face("Bear", "{1}{G}", 2, 2),
                KeywordSet::EMPTY,
                &[],
            ),
        ],
        [
            Seat::with(&[tool, RELIC, IDOL]).holding(exiled).at(20),
            Seat::with(&[RELIC]).at(20),
        ],
    );
    to_main(&mut engine, me());
    for &index in exiled {
        let card = the(&engine, ZoneLocation::Hand(me()), index);
        engine
            .state
            .move_object(
                card,
                ZoneLocation::Exile(me()),
                crate::zone::ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .expect("into exile");
        clock(&mut engine, card, 1);
    }
    engine
}

fn clock(engine: &mut Bench, id: ObjectId, counters: u16) {
    engine
        .state
        .object_mut(id)
        .expect("there")
        .counters
        .set(CounterKind::Time, counters);
}

fn left(engine: &Bench, id: ObjectId) -> u16 {
    engine
        .state()
        .object(id)
        .expect("there")
        .counters
        .get(CounterKind::Time)
}

/// The permanent of `seat`'s that is `index`.
fn of(engine: &Bench, seat: PlayerId, index: u32) -> ObjectId {
    objects(engine, ZoneLocation::Battlefield, index)
        .into_iter()
        .find(|&id| engine.state().object(id).unwrap().controller == seat)
        .expect("theirs")
}

/// Uses my `index` and gives the first question it asks.
fn travel(engine: &mut Bench, index: u32) -> Option<Vec<ObjectId>> {
    let source = of(engine, me(), index);
    activate(engine, me(), source, 0);
    walk_until(engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. }) || e.state().zones.stack_is_empty()
    });
    question(engine)
}

fn question(engine: &Bench) -> Option<Vec<ObjectId>> {
    match engine.pending() {
        Pending::ChooseCards { options, min, .. } => {
            assert_eq!(*min, 0, "you may");
            Some(options.clone())
        }
        _ => None,
    }
}

fn say(engine: &mut Bench, objects: Vec<ObjectId>) {
    engine
        .apply(me(), PlayerAction::ChooseObjects { objects })
        .expect("some of those");
}

#[test]
fn each_of_mine_goes_on_or_back_and_none_does_both() {
    let mut engine = table(LOOP, &[]);
    let (relic, idol) = (of(&engine, me(), RELIC), of(&engine, me(), IDOL));
    let theirs = of(&engine, them(), RELIC);
    clock(&mut engine, relic, 2);
    clock(&mut engine, idol, 2);
    clock(&mut engine, theirs, 2);
    let mut asked = travel(&mut engine, LOOP).expect("two of mine");
    asked.sort();
    let mut mine = vec![relic, idol];
    mine.sort();
    assert_eq!(asked, mine, "not theirs, and not the loop");
    say(&mut engine, vec![relic]);
    assert_eq!(question(&engine), Some(vec![idol]));
    assert_eq!(left(&engine, relic), 2, "nothing moves before the end");
    say(&mut engine, vec![idol]);
    settle(&mut engine, me());
    let after = [relic, idol, theirs].map(|id| left(&engine, id));
    assert_eq!(after, [3, 1, 2]);
}

#[test]
fn it_may_leave_every_clock_alone() {
    let mut engine = table(LOOP, &[]);
    assert_eq!(travel(&mut engine, LOOP), None, "nothing to ask about");
    let relic = of(&engine, me(), RELIC);
    clock(&mut engine, relic, 1);
    travel(&mut engine, LOOP);
    say(&mut engine, vec![]);
    say(&mut engine, vec![]);
    settle(&mut engine, me());
    assert_eq!(left(&engine, relic), 1);
}

#[test]
fn a_suspended_card_is_cast_when_its_last_counter_goes() {
    let mut engine = table(LOOP, &[LATER, BEAR]);
    let later = the(&engine, ZoneLocation::Exile(me()), LATER);
    let bear = the(&engine, ZoneLocation::Exile(me()), BEAR);
    assert_eq!(
        travel(&mut engine, LOOP),
        Some(vec![later]),
        "the other has no suspend"
    );
    say(&mut engine, vec![]);
    say(&mut engine, vec![later]);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. }) || e.state().zones.stack_is_empty()
    });
    if let Pending::YesNo { player, .. } = *engine.pending() {
        engine
            .apply(player, PlayerAction::YesNo(true))
            .expect("cast it");
        settle(&mut engine, me());
    }
    assert_eq!(
        objects(&engine, ZoneLocation::Battlefield, LATER),
        vec![later]
    );
    assert_eq!(left(&engine, bear), 1);
}

#[test]
fn twice_asks_twice() {
    let mut engine = table(TWICE, &[]);
    let relic = of(&engine, me(), RELIC);
    clock(&mut engine, relic, 1);
    travel(&mut engine, TWICE);
    say(&mut engine, vec![relic]);
    assert_eq!(question(&engine), Some(vec![relic]), "the second one");
    assert_eq!(left(&engine, relic), 2);
    say(&mut engine, vec![relic]);
    settle(&mut engine, me());
    assert_eq!(left(&engine, relic), 3);
}

/// Uses the winder's `index` on `target`, which was offered.
#[track_caller]
fn wind(engine: &mut Bench, index: u32, target: ObjectId) -> Vec<ObjectId> {
    let winder = of(engine, me(), WINDER);
    activate(engine, me(), winder, index);
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("a target was expected, got {:?}", engine.pending());
    };
    let action = PlayerAction::ChooseTargets {
        objects: vec![target],
        players: Vec::new(),
    };
    engine.apply(me(), action).expect("offered");
    walk_until(engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. }) || e.state().zones.stack_is_empty()
    });
    options
}

/// CR 702.62b: the card in exile that has the counter without suspend is no
/// target, and the last counter casts the card as its own ability says.
#[test]
fn a_suspended_card_is_a_target_beside_every_permanent() {
    let mut engine = table(WINDER, &[LATER, BEAR]);
    let later = the(&engine, ZoneLocation::Exile(me()), LATER);
    let bear = the(&engine, ZoneLocation::Exile(me()), BEAR);
    let theirs = of(&engine, them(), RELIC);
    let offered = wind(&mut engine, 0, later);
    assert!(offered.contains(&later) && offered.contains(&theirs));
    assert!(!offered.contains(&bear), "the other has no suspend");
    assert_eq!(left(&engine, later), 2);
    wind(&mut engine, 0, theirs);
    wind(&mut engine, 1, theirs);
    assert_eq!(left(&engine, theirs), 0, "no more than it has");
    wind(&mut engine, 1, later);
    if let Pending::YesNo { player, .. } = *engine.pending() {
        engine
            .apply(player, PlayerAction::YesNo(true))
            .expect("cast it");
    }
    settle(&mut engine, me());
    assert_eq!(
        objects(&engine, ZoneLocation::Battlefield, LATER),
        vec![later]
    );
}

#[test]
fn a_suspended_card_goes_back_to_its_owners_hand() {
    let mut engine = table(WINDER, &[LATER]);
    let later = the(&engine, ZoneLocation::Exile(me()), LATER);
    wind(&mut engine, 2, later);
    assert_eq!(the(&engine, ZoneLocation::Hand(me()), LATER), later);
    assert_eq!(left(&engine, later), 0, "it is another object (CR 400.7)");
}
