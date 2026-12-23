//! `Effect::ReflexiveModal` against made-up cards: "put a charge counter on
//! it or remove one from it. When you remove a counter this way, choose one".

use super::*;
use crate::choice::CastModeKind;
use baylee_cards_dsl::{
    Amount, CostPart, CounterKind, Filter, PlayerRel, ReflexiveWhen, TargetSpec, ThisWay, Trigger,
    modal_triggered, mode,
};

/// "{0}: Put a charge counter on this or remove one from it. When you remove
/// a counter this way, choose one: 4 damage to target creature; or you gain
/// 3 life."
const DYNAMO: u32 = 99_818;
const TOUGH: u32 = 99_819;

static WHEN_REMOVED: AbilityDef = modal_triggered!(
    Trigger::Reflexive,
    &[
        mode!(
            &[Effect::DealDamage {
                amount: Amount::Fixed(4),
                target: TargetSpec::Object(&Filter::CREATURE),
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
        ),
        mode!(&[Effect::GainLife {
            amount: Amount::Fixed(3)
        }]),
    ]
);
static DYNAMOS: &[AbilityDef] = &[free(
    &[
        Effect::PlayerMayPayCostOr {
            player: PlayerRel::You,
            cost: &CostPart::RemoveAnyCounter {
                count: 1,
                kind: Some(CounterKind::Charge),
                filter: &Filter::This,
            },
            effect: &Effect::AddCounter {
                kind: CounterKind::Charge,
                amount: Amount::Fixed(1),
            },
        },
        Effect::ReflexiveModal {
            when: ReflexiveWhen::ThisWay(ThisWay::CountersRemoved(CounterKind::Charge)),
            once: true,
            ability: &WHEN_REMOVED,
        },
    ],
    None,
)];

fn cards() -> Vec<&'static CardDef> {
    let none = KeywordSet::EMPTY;
    vec![
        card(
            DYNAMO,
            face("Dynamo", "{0}", TypeSet::ARTIFACT),
            none,
            DYNAMOS,
        ),
        card(TOUGH, creature_face("Tough", "{0}", 1, 9), none, &[]),
    ]
}

/// The Dynamo has been used once, so it carries one counter.
fn charged(theirs: &[u32]) -> Bench {
    let mut engine = bench(0xD1A, cards(), [Seat::with(&[DYNAMO]), Seat::with(theirs)]);
    to_main(&mut engine, me());
    turn(&mut engine);
    assert!(
        matches!(engine.pending(), Pending::Priority { .. }),
        "with no counter there is nothing to choose: {:?}",
        engine.pending()
    );
    assert_eq!(charges(&engine), 1);
    engine
}

fn dynamo(engine: &Bench) -> ObjectId {
    the(engine, ZoneLocation::Battlefield, DYNAMO)
}

fn charges(engine: &Bench) -> u16 {
    let state = engine.state();
    let dynamo = state.object(dynamo(engine)).unwrap();
    dynamo.counters.get(CounterKind::Charge)
}

/// Uses the Dynamo and lets it resolve up to what it asks.
fn turn(engine: &mut Bench) {
    let source = dynamo(engine);
    activate(engine, me(), source, 0);
    walk_until(engine, |e| {
        e.state().zones.stack_is_empty() || !matches!(e.pending(), Pending::Priority { .. })
    });
}

/// Uses it again and removes the counter.
#[track_caller]
fn discharge(engine: &mut Bench) {
    turn(engine);
    let source = dynamo(engine);
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending()
    else {
        panic!("put or remove was expected: {:?}", engine.pending());
    };
    assert_eq!((*player, *min, *max), (me(), 0, 1));
    assert_eq!(*options, [source]);
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![source],
            },
        )
        .unwrap();
    assert_eq!(charges(engine), 0);
}

fn modes(engine: &Bench) -> Vec<CastModeKind> {
    let Pending::ChooseCastMode { options, .. } = engine.pending() else {
        panic!("the mode was expected: {:?}", engine.pending());
    };
    options.iter().map(|option| option.kind).collect()
}

/// The mode, and then its target, are chosen as the new ability goes on the
/// stack, after the one that removed the counter has left it (CR 603.3c,
/// 603.12); it can be answered there.
#[test]
fn the_mode_is_chosen_as_the_new_ability_is_put_on_the_stack() {
    let mut engine = charged(&[TOUGH]);
    discharge(&mut engine);
    assert_eq!(
        modes(&engine),
        [CastModeKind::Mode(0), CastModeKind::Mode(1)]
    );
    assert!(
        engine.state().zones.stack_is_empty(),
        "the first ability has resolved"
    );
    engine.apply(me(), PlayerAction::ChooseMode(0)).unwrap();
    let tough = the(&engine, ZoneLocation::Battlefield, TOUGH);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![tough],
                players: vec![],
            },
        )
        .unwrap();
    assert_eq!(engine.state().zones.list(ZoneLocation::Stack).len(), 1);
    assert!(matches!(engine.pending(), Pending::Priority { .. }));
    assert_eq!(engine.state().object(tough).unwrap().damage, 0);
    settle(&mut engine, me());
    assert_eq!(engine.state().object(tough).unwrap().damage, 4);
    assert_eq!((charges(&engine), life(&engine, me())), (0, 20));
}

/// A mode with nothing to target is not offered (CR 603.3c, 700.2b).
#[test]
fn a_mode_without_a_target_is_not_offered() {
    let mut engine = charged(&[]);
    discharge(&mut engine);
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        assert_eq!(modes(&engine), [CastModeKind::Mode(1)]);
        engine.apply(me(), PlayerAction::ChooseMode(0)).unwrap();
    }
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 23);
}

/// Who puts a counter on it has removed none, and nothing triggers.
#[test]
fn putting_a_counter_triggers_nothing() {
    let mut engine = charged(&[TOUGH]);
    turn(&mut engine);
    engine
        .apply(me(), PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    assert!(matches!(engine.pending(), Pending::Priority { .. }));
    assert!(engine.state().zones.stack_is_empty());
    assert_eq!((charges(&engine), life(&engine, me())), (2, 20));
}
