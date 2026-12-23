//! Experience counters: a player keeps them, they are counted, and
//! proliferating adds to them (CR 122.1, 701.34a). And another counter of
//! each kind on a target (`Effect::AnotherCounterOfEachKind`).

use super::*;
use crate::choice::YesNoPrompt;
use baylee_cards_dsl::{Amount, CounterKind, Filter, PlayerRel, TargetSpec, activated, counters};

const MENTOR: u32 = 99_870;

static MENTORS: &[AbilityDef] = &[
    activated!(
        Cost::FREE,
        &[Effect::PlayerCounters {
            who: PlayerRel::You,
            kind: counters::EXPERIENCE,
            amount: Amount::Fixed(1),
        }]
    ),
    activated!(
        Cost::FREE,
        &[Effect::GainLife {
            amount: Amount::CountersOnYou(counters::EXPERIENCE),
        }]
    ),
    activated!(Cost::FREE, &[Effect::Proliferate]),
    activated!(Cost::FREE, &[Effect::SacrificeSelf]),
    // "For each kind of counter on target permanent or player, give that
    // permanent or player another counter of that kind."
    activated!(
        Cost::FREE,
        &[Effect::AnotherCounterOfEachKind { target: SOMEBODY }],
        target = Some(SOMEBODY)
    ),
    activated!(
        Cost::FREE,
        &[
            put(CounterKind::Charge, 3),
            put(CounterKind::Time, 1),
            Effect::Energy {
                who: PlayerRel::You,
                amount: Amount::Fixed(2),
            },
        ]
    ),
    // "Choose a counter on [it]. Give [it] another counter of that kind."
    activated!(
        Cost::FREE,
        &[Effect::PutCounterChoice {
            target: SOMEBODY,
            choices: &[],
            amount: Amount::Fixed(1),
        }],
        target = Some(SOMEBODY)
    ),
];

const SOMEBODY: TargetSpec = TargetSpec::PlayerOrObject(&Filter::Any);
const EACH_KIND: u32 = 4;
const FILL: u32 = 5;
const ONE_KIND: u32 = 6;

const fn put(kind: CounterKind, n: u32) -> Effect {
    Effect::AddCounterSource {
        kind,
        amount: Amount::Fixed(n),
    }
}

fn table() -> (Bench, ObjectId) {
    let mentor = card(
        MENTOR,
        face("Mentor", "{0}", TypeSet::ARTIFACT),
        KeywordSet::EMPTY,
        MENTORS,
    );
    let mut engine = bench(
        860,
        vec![mentor],
        [Seat::with(&[MENTOR]), Seat::with(&[MENTOR])],
    );
    to_main(&mut engine, me());
    let mine = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .find(|&id| {
            engine
                .state()
                .object(id)
                .is_some_and(|o| o.controller == me())
        })
        .expect("my mentor");
    (engine, mine)
}

fn experience(engine: &Bench) -> [u16; 2] {
    [0, 1].map(|seat| engine.state().players[seat].experience)
}

/// They outlive what gave them, and an ability counts those of its
/// controller alone.
#[test]
fn experience_stays_with_its_player_and_is_counted() {
    let (mut engine, mentor) = table();
    let before = engine.snapshot_hash();
    for ability in [0, 0, 1] {
        activate(&mut engine, me(), mentor, ability);
        settle(&mut engine, me());
    }
    assert_eq!(experience(&engine), [2, 0]);
    assert_eq!((life(&engine, me()), life(&engine, them())), (22, 20));
    assert_ne!(engine.snapshot_hash(), before);
    activate(&mut engine, me(), mentor, 3);
    settle(&mut engine, me());
    assert_eq!(experience(&engine), [2, 0], "the source is gone");
}

/// "Choose any number of permanents and/or players with a counter": a player
/// with experience may be one of them, a player without any may not.
#[test]
fn proliferating_adds_an_experience_counter() {
    let (mut engine, mentor) = table();
    activate(&mut engine, me(), mentor, 0);
    settle(&mut engine, me());
    activate(&mut engine, me(), mentor, 2);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    assert!(
        matches!(
            engine.pending(),
            Pending::YesNo { player, prompt: YesNoPrompt::ProliferatePlayer { player: of }, .. }
                if (*player, *of) == (me(), me())
        ),
        "{:?}",
        engine.pending()
    );
    engine
        .apply(me(), PlayerAction::YesNo(true))
        .expect("an answer");
    settle(&mut engine, me());
    assert_eq!(experience(&engine), [2, 0]);
}

fn on(engine: &mut Bench, mentor: ObjectId, ability: u32, target: Option<ObjectId>) {
    activate(engine, me(), mentor, ability);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: target.into_iter().collect(),
                players: if target.is_none() { vec![me()] } else { vec![] },
            },
        )
        .expect("a legal target");
}

fn counters_of(engine: &Bench, id: ObjectId) -> (u16, u16) {
    let object = engine.state().object(id).expect("on the battlefield");
    (
        object.counters.get(CounterKind::Charge),
        object.counters.get(CounterKind::Time),
    )
}

/// One more of every kind on the target and nothing anywhere else; nobody is
/// asked anything, and without a counter nothing happens.
#[test]
fn every_kind_of_counter_on_the_target_grows_by_one() {
    let (mut engine, mentor) = table();
    for target in [Some(mentor), None] {
        on(&mut engine, mentor, EACH_KIND, target);
        settle(&mut engine, me());
    }
    assert_eq!(counters_of(&engine, mentor), (0, 0));
    assert_eq!(experience(&engine), [0, 0]);
    for ability in [FILL, 0] {
        activate(&mut engine, me(), mentor, ability);
        settle(&mut engine, me());
    }
    on(&mut engine, mentor, EACH_KIND, Some(mentor));
    settle(&mut engine, me());
    let energy = |engine: &Bench| engine.state().players[0].energy;
    assert_eq!(counters_of(&engine, mentor), (4, 2));
    assert_eq!((experience(&engine), energy(&engine)), ([1, 0], 2));
    on(&mut engine, mentor, EACH_KIND, None);
    settle(&mut engine, me());
    assert_eq!(counters_of(&engine, mentor), (4, 2));
    assert_eq!((experience(&engine), energy(&engine)), ([2, 0], 3));
}

/// The kinds offered are those the player has.
#[test]
fn a_counter_of_a_player_is_chosen_and_doubled() {
    let (mut engine, mentor) = table();
    for ability in [FILL, 0] {
        activate(&mut engine, me(), mentor, ability);
        settle(&mut engine, me());
    }
    on(&mut engine, mentor, ONE_KIND, None);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCounterKind { .. })
    });
    let Pending::ChooseCounterKind { choices, .. } = engine.pending() else {
        unreachable!("just waited for it");
    };
    assert_eq!(choices, &[CounterKind::Energy, counters::EXPERIENCE]);
    engine
        .apply(me(), PlayerAction::ChooseCounterKind(CounterKind::Energy))
        .expect("one of them");
    settle(&mut engine, me());
    assert_eq!(engine.state().players[0].energy, 3);
    assert_eq!(experience(&engine), [1, 0]);
}
