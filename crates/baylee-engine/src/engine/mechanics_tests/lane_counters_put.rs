//! "Put the same number and kind of counters on this creature": what the
//! event put is remembered by kind (`CounterDonor::JustPut`).

use super::*;
use crate::choice::PlayerAction;
use baylee_cards_dsl::{
    Amount, Condition, CounterDonor, CounterKind, Duration, Filter, PlayerRel, TargetSpec, Trigger,
    triggered,
};

const CAPTAIN: u32 = 99_840;
const SHARES: u32 = 99_841;
const DEVICE: u32 = 99_842;
const BEAR: u32 = 99_843;
const OGRE: u32 = 99_844;

static ANOTHER: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Another,
    Filter::Not(&Filter::HasKeyword(KeywordSet::FLYING)),
]);
static FLIES: Filter = Filter::HasKeyword(KeywordSet::FLYING);

/// "... on another creature, if it doesn't have flying, you may put the same
/// number and kind of counters on this creature."
static THE_SAME: &[AbilityDef] = &[triggered!(
    Trigger::CountersPut {
        by: PlayerRel::You,
        filter: &ANOTHER,
    },
    &[Effect::IfCondition {
        condition: Condition::Not(&Condition::ObjectMatches {
            what: &TargetSpec::EventObject,
            filter: &FLIES,
        }),
        then: &[Effect::MayDo {
            effects: &[Effect::PutAllCountersFrom {
                donor: CounterDonor::JustPut { one_of_each: false },
                target: TargetSpec::ThisObject,
            }],
        }],
        otherwise: &[],
    }],
)];

/// "... on this creature, put one of each of those kinds of counters on up
/// to one other target creature."
static ONE_OF_EACH: &[AbilityDef] = &[triggered!(
    Trigger::CountersPut {
        by: PlayerRel::You,
        filter: &Filter::This,
    },
    &[Effect::PutAllCountersFrom {
        donor: CounterDonor::JustPut { one_of_each: true },
        target: TargetSpec::Object(&OTHER),
    }],
    targets = Some(TargetReq::up_to(1, TargetSpec::Object(&OTHER)))
)];
static OTHER: Filter = Filter::And(&[Filter::CREATURE, Filter::Another]);

static ON_A_CREATURE: TargetSpec = TargetSpec::Object(&Filter::CREATURE);
static ABILITIES: &[AbilityDef] = &[
    free(
        &[
            Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(3),
            },
            Effect::AddCounter {
                kind: CounterKind::Charge,
                amount: Amount::Fixed(2),
            },
        ],
        Some(TargetReq::one(ON_A_CREATURE)),
    ),
    free(
        &[Effect::PumpTarget {
            power: Amount::Fixed(0),
            toughness: Amount::Fixed(0),
            keywords: KeywordSet::FLYING,
            duration: Duration::UntilEndOfTurn,
        }],
        Some(TargetReq::one(ON_A_CREATURE)),
    ),
    free(
        &[Effect::Destroy {
            target: ON_A_CREATURE,
            no_regen: false,
        }],
        Some(TargetReq::one(ON_A_CREATURE)),
    ),
];

fn creature(index: u32, abilities: &'static [AbilityDef]) -> &'static CardDef {
    card(
        index,
        creature_face("Test creature", "{0}", 4, 4),
        KeywordSet::EMPTY,
        abilities,
    )
}

fn board(with: u32) -> Bench {
    let mut engine = bench_now(
        99_840,
        vec![
            creature(CAPTAIN, THE_SAME),
            creature(SHARES, ONE_OF_EACH),
            creature(BEAR, &[]),
            creature(OGRE, &[]),
            card(
                DEVICE,
                face("Test device", "{0}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                ABILITIES,
            ),
        ],
        [Seat::with(&[with, DEVICE, BEAR, OGRE]), Seat::default()],
    );
    to_main(&mut engine, me());
    engine
}

fn on(engine: &Bench, index: u32) -> ObjectId {
    the(engine, ZoneLocation::Battlefield, index)
}

/// Uses the device's ability `ability` on `target` and stops with it on the
/// stack.
fn use_on(engine: &mut Bench, ability: u32, target: ObjectId) {
    let device = on(engine, DEVICE);
    activate(engine, me(), device, ability);
    aim(engine, &[target]);
}

fn aim(engine: &mut Bench, targets: &[ObjectId]) {
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: targets.to_vec(),
            },
        )
        .expect("a legal choice of targets");
}

fn counters(engine: &Bench, id: ObjectId) -> (u16, u16) {
    let counters = &engine.state().object(id).unwrap().counters;
    (
        counters.get(CounterKind::P1P1),
        counters.get(CounterKind::Charge),
    )
}

/// Until the ability that heard the counters lies on the stack.
fn until_heard(engine: &mut Bench) {
    walk_until(engine, |e| {
        e.state().zones.stack.iter().any(|&id| {
            e.state()
                .object(id)
                .unwrap()
                .ability
                .is_some_and(|a| a.source == on(e, CAPTAIN))
        }) && matches!(e.pending(), Pending::Priority { player, .. } if *player == me())
    });
}

fn answer(engine: &mut Bench, yes: bool) {
    walk_until(engine, |e| matches!(e.pending(), Pending::YesNo { .. }));
    engine
        .apply(me(), PlayerAction::YesNo(yes))
        .expect("the question is asked");
}

#[test]
fn the_same_number_and_kind_of_counters_are_put_on_this() {
    for yes in [true, false] {
        let mut engine = board(CAPTAIN);
        let (captain, bear) = (on(&engine, CAPTAIN), on(&engine, BEAR));
        use_on(&mut engine, 0, bear);
        answer(&mut engine, yes);
        settle(&mut engine, me());
        assert_eq!(counters(&engine, bear), (3, 2));
        assert_eq!(
            counters(&engine, captain),
            if yes { (3, 2) } else { (0, 0) },
            "once, and not again for the counters it puts itself"
        );
    }
}

#[test]
fn what_was_put_counts_and_not_what_lies_there() {
    let mut engine = board(CAPTAIN);
    let (captain, bear) = (on(&engine, CAPTAIN), on(&engine, BEAR));
    use_on(&mut engine, 0, bear);
    until_heard(&mut engine);
    // Three more in answer, which the second ability is about.
    use_on(&mut engine, 0, bear);
    answer(&mut engine, true);
    assert_eq!(counters(&engine, captain), (0, 0));
    walk_until(&mut engine, |e| counters(e, captain) != (0, 0));
    assert_eq!(counters(&engine, captain), (3, 2), "and not all six");
    answer(&mut engine, true);
    settle(&mut engine, me());
    assert_eq!(counters(&engine, captain), (6, 4));
}

#[test]
fn whether_it_flies_is_asked_again_and_of_a_creature_that_left() {
    // It gained flying in answer: nothing is offered (CR 603.4).
    let mut engine = board(CAPTAIN);
    let (captain, bear) = (on(&engine, CAPTAIN), on(&engine, BEAR));
    use_on(&mut engine, 0, bear);
    until_heard(&mut engine);
    use_on(&mut engine, 1, bear);
    settle(&mut engine, me());
    assert_eq!(counters(&engine, captain), (0, 0));
    // It died in answer: as it last was it didn't fly, and what was put on
    // it is still known.
    let mut engine = board(CAPTAIN);
    let (captain, bear) = (on(&engine, CAPTAIN), on(&engine, BEAR));
    use_on(&mut engine, 0, bear);
    until_heard(&mut engine);
    use_on(&mut engine, 2, bear);
    answer(&mut engine, true);
    settle(&mut engine, me());
    assert!(!engine.state().zones.battlefield.contains(&bear));
    assert_eq!(counters(&engine, captain), (3, 2));
}

#[test]
fn one_of_each_kind_goes_to_the_target() {
    let mut engine = board(SHARES);
    let (shares, ogre) = (on(&engine, SHARES), on(&engine, OGRE));
    use_on(&mut engine, 0, shares);
    walk_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::ChooseObjects { .. } | Pending::ChooseTargets { .. }
        )
    });
    aim(&mut engine, &[ogre]);
    settle(&mut engine, me());
    assert_eq!(counters(&engine, shares), (3, 2));
    assert_eq!(counters(&engine, ogre), (1, 1));
}
