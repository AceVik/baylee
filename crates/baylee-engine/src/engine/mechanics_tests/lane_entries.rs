//! Triggers on what enters from a certain zone, on each source that deals
//! damage to a permanent, on counters a player gets, on creatures blocked by
//! so many others and on exhaust abilities.

use super::*;
use crate::zone::ZonePosition;
use baylee_cards_dsl::{
    ActivationLimit, Amount, CounterKind, Filter, KeywordAction, PlayerRel, ReplacementRule,
    TargetSpec, Trigger, TriggerEventKind, ZoneRef, activated, triggered,
};
use baylee_core::ids::Defender;

const WATCH: u32 = 99_820;
const DEVICE: u32 = 99_821;
const BEAR: u32 = 99_822;
const WALL: u32 = 99_823;
const RING: u32 = 99_824;

/// The table: a watcher, a device, a 2/2, a 4/4 with these abilities and an
/// artifact.
fn table<const N: usize>(
    watch: &'static [AbilityDef],
    device: &'static [AbilityDef],
    wall: &'static [AbilityDef],
    seats: [Seat; N],
) -> Bench {
    let thing = |index, types, abilities| {
        card(
            index,
            face("Test thing", "{0}", types),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let body = |index, power, abilities| {
        card(
            index,
            creature_face("Test body", "{0}", power, power),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let mut engine = bench_now(
        99_820,
        vec![
            thing(WATCH, TypeSet::ENCHANTMENT, watch),
            thing(DEVICE, TypeSet::ARTIFACT, device),
            body(BEAR, 2, &[]),
            body(WALL, 4, wall),
            thing(RING, TypeSet::ARTIFACT, &[]),
        ],
        seats,
    );
    to_main(&mut engine, me());
    engine
}

/// Free of charge.
const fn free(effects: &'static [Effect]) -> AbilityDef {
    activated!(baylee_cards_dsl::Cost::FREE, effects)
}

fn heard(engine: &Bench) -> usize {
    triggered(engine, the(engine, ZoneLocation::Battlefield, WATCH))
}

fn moves(engine: &mut Bench, object: ObjectId, to: ZoneLocation) {
    engine
        .state
        .move_object(object, to, ZonePosition::Top, crate::event::Cause::Effect)
        .expect("it moves");
}

fn use_device(engine: &mut Bench, index: u32) {
    let device = the(engine, ZoneLocation::Battlefield, DEVICE);
    activate(engine, me(), device, index);
    settle(engine, me());
}

// ------------------------------------------------------- enters from a zone

static FROM_MY_GRAVEYARD: &[AbilityDef] = &[triggered!(
    Trigger::EntersFrom {
        from: ZoneRef::Graveyard,
        filter: &Filter::And(&[Filter::CREATURE, Filter::OwnedByYou]),
    },
    &[Effect::GainLife {
        amount: Amount::EventPower,
    }]
)];
static REANIMATES: &[AbilityDef] = &[free(&[Effect::AllGraveyardCreaturesToBattlefield])];

#[test]
fn what_enters_from_my_graveyard_is_heard_and_nothing_else() {
    let mut engine = table(
        FROM_MY_GRAVEYARD,
        REANIMATES,
        &[],
        [
            Seat::with(&[WATCH, DEVICE, BEAR, WALL]),
            Seat::with(&[BEAR]),
        ],
    );
    let mine = objects(&engine, ZoneLocation::Battlefield, BEAR);
    for bear in mine {
        let owner = engine.state().object(bear).unwrap().owner;
        moves(&mut engine, bear, ZoneLocation::Graveyard(owner));
    }
    let wall = the(&engine, ZoneLocation::Battlefield, WALL);
    moves(&mut engine, wall, ZoneLocation::Exile(me()));
    moves(&mut engine, wall, ZoneLocation::Battlefield);
    use_device(&mut engine, 0);
    assert_eq!(objects(&engine, ZoneLocation::Battlefield, BEAR).len(), 2);
    assert_eq!(heard(&engine), 1, "not theirs, and not the one from exile");
    assert_eq!(life(&engine, me()), 22, "that creature's power");
}

#[test]
fn what_doubles_triggers_of_something_entering_doubles_it() {
    static DOUBLES: &[AbilityDef] = &[AbilityDef::Replacement(
        ReplacementRule::TriggerMultiplier {
            source_filter: &Filter::ControlledByYou,
            event: TriggerEventKind::EntersBattlefield,
        },
    )];
    let mut engine = table(
        FROM_MY_GRAVEYARD,
        REANIMATES,
        DOUBLES,
        [Seat::with(&[WATCH, DEVICE, BEAR, WALL]), Seat::with(&[])],
    );
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    moves(&mut engine, bear, ZoneLocation::Graveyard(me()));
    use_device(&mut engine, 0);
    assert_eq!(heard(&engine), 2);
    assert_eq!(life(&engine, me()), 24);
}

// --------------------------------------------- damaged by each of its sources

static STINGS: &[AbilityDef] = &[triggered!(
    Trigger::DamagedBySource {
        source: &Filter::Any,
        recipient: &Filter::This,
    },
    &[Effect::LoseLife {
        amount: Amount::EventAmount,
        target: PlayerRel::EventPlayer,
    }]
)];
static BURNS: &[AbilityDef] = &[
    free(&[Effect::damage_each(1, &Filter::CREATURE)]),
    free(&[Effect::damage_each(5, &Filter::CREATURE)]),
];

fn attack_wall(engine: &mut Bench, blockers: &[ObjectId]) {
    let wall = the(engine, ZoneLocation::Battlefield, WALL);
    walk_until(engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            me(),
            PlayerAction::DeclareAttackers {
                attackers: vec![(wall, Defender::Player(them()))],
            },
        )
        .expect("it may attack");
    walk_until(engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    engine
        .apply(
            them(),
            PlayerAction::DeclareBlockers {
                blockers: blockers.iter().map(|&blocker| (blocker, wall)).collect(),
            },
        )
        .expect("they may block");
}

#[test]
fn each_source_of_damage_is_heard_with_its_controller() {
    let mut engine = table(
        &[],
        BURNS,
        STINGS,
        [Seat::with(&[DEVICE, WALL]), Seat::with(&[BEAR, BEAR])],
    );
    let wall = the(&engine, ZoneLocation::Battlefield, WALL);
    use_device(&mut engine, 0);
    assert_eq!(triggered(&engine, wall), 1);
    assert_eq!((life(&engine, me()), life(&engine, them())), (19, 20));

    // Two blockers deal lethal damage with the one it has: both are heard,
    // though all three are dead by then.
    let bears = objects(&engine, ZoneLocation::Battlefield, BEAR);
    attack_wall(&mut engine, &bears);
    walk_until(&mut engine, |e| {
        holds_priority_in(e, me(), crate::turn::Step::Main)
            || matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    settle(&mut engine, me());
    assert!(objects(&engine, ZoneLocation::Battlefield, WALL).is_empty());
    assert_eq!((life(&engine, me()), life(&engine, them())), (19, 16));
}

#[test]
fn the_damage_that_kills_it_is_heard() {
    let mut engine = table(
        &[],
        BURNS,
        STINGS,
        [Seat::with(&[DEVICE]), Seat::with(&[WALL])],
    );
    use_device(&mut engine, 1);
    assert!(objects(&engine, ZoneLocation::Battlefield, WALL).is_empty());
    assert_eq!(life(&engine, me()), 15);
}

// ------------------------------------------------- counters a player gets

static ON_ENERGY: &[AbilityDef] = &[triggered!(
    Trigger::PlayerGetsCounters {
        who: PlayerRel::You,
        kind: CounterKind::Energy,
    },
    &[Effect::GainLife {
        amount: Amount::EventAmount,
    }]
)];

#[test]
fn energy_got_at_once_is_heard_once_and_spending_it_is_not() {
    let mut engine = table(ON_ENERGY, &[], &[], [Seat::with(&[WATCH]), Seat::default()]);
    for (seat, kind, amount, times, total) in [
        (me(), CounterKind::Energy, 3, 1, 23),
        (me(), CounterKind::Energy, -2, 1, 23),
        (me(), CounterKind::Rad, 1, 1, 23),
        (them(), CounterKind::Energy, 1, 1, 23),
        (me(), CounterKind::Energy, 1, 2, 24),
    ] {
        engine.state.change_player_counters(seat, kind, amount);
        engine
            .apply(me(), PlayerAction::PassPriority)
            .expect("my priority");
        settle(&mut engine, me());
        assert_eq!(heard(&engine), times, "{seat:?} {kind:?} {amount}");
        assert_eq!(life(&engine, me()), total);
    }
}

// ----------------------------------------------- blocked by so many others

static TWO_BLOCK: &[AbilityDef] = &[triggered!(
    Trigger::BlockedByAtLeast {
        attacker: &Filter::CREATURE,
        blockers: &Filter::Not(&Filter::PowerAtLeast(3)),
        at_least: 2,
    },
    &[Effect::destroy(TargetSpec::EventObject)]
)];

#[test]
fn a_creature_blocked_by_two_is_heard_once_and_by_one_it_is_not() {
    for (blockers, big, times) in [(1, 0, 0), (2, 0, 1), (3, 0, 1), (1, 1, 0)] {
        let mut theirs = vec![BEAR; blockers];
        theirs.extend(vec![WALL; big]);
        let mut engine = table(
            TWO_BLOCK,
            &[],
            &[],
            [Seat::with(&[WATCH, WALL]), Seat::with(&theirs)],
        );
        let wall = objects(&engine, ZoneLocation::Battlefield, WALL)
            .into_iter()
            .find(|&id| engine.state().object(id).unwrap().controller == me())
            .unwrap();
        let blocking: Vec<ObjectId> = [BEAR, WALL]
            .into_iter()
            .flat_map(|index| objects(&engine, ZoneLocation::Battlefield, index))
            .filter(|&id| engine.state().object(id).unwrap().controller == them())
            .collect();
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseAttackers { .. })
        });
        engine
            .apply(
                me(),
                PlayerAction::DeclareAttackers {
                    attackers: vec![(wall, Defender::Player(them()))],
                },
            )
            .unwrap();
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseBlockers { .. })
        });
        engine
            .apply(
                them(),
                PlayerAction::DeclareBlockers {
                    blockers: blocking.iter().map(|&it| (it, wall)).collect(),
                },
            )
            .unwrap();
        assert_eq!(heard(&engine), times, "{blockers} small and {big} big");
        walk_until(&mut engine, |e| e.state().zones.stack_is_empty());
        assert_eq!(
            engine.state().object(wall).unwrap().zone == Zone::Battlefield,
            times == 0
        );
    }
}

// --------------------------------------------------------------- exhaust

static ON_EXHAUST: &[AbilityDef] = &[triggered!(
    Trigger::Performs {
        action: KeywordAction::ActivateExhaust,
        who: PlayerRel::You,
        filter: &Filter::Any,
    },
    &[Effect::gain_life(1)]
)];
static EXHAUSTS: &[AbilityDef] = &[
    activated!(
        baylee_cards_dsl::Cost::FREE,
        &[Effect::gain_life(10)],
        limit = ActivationLimit::Exhaust
    ),
    free(&[Effect::gain_life(100)]),
    activated!(
        baylee_cards_dsl::cost!(TapSelf),
        &[Effect::mana(baylee_core::mana::ManaColor::Green, 1)],
        mana_ability = true,
        limit = ActivationLimit::Exhaust
    ),
    activated!(
        baylee_cards_dsl::cost!(SacrificeSelf),
        &[Effect::gain_life(1000)],
        limit = ActivationLimit::Exhaust
    ),
];

#[test]
fn an_exhaust_ability_is_heard_and_another_is_not() {
    let mut engine = table(
        ON_EXHAUST,
        EXHAUSTS,
        &[],
        [Seat::with(&[WATCH, DEVICE]), Seat::default()],
    );
    let mut total = 20;
    for (index, gained, times) in [(0, 11, 1), (1, 100, 1), (2, 1, 2), (3, 1001, 3)] {
        use_device(&mut engine, index);
        total += gained;
        assert_eq!(heard(&engine), times, "ability {index}");
        assert_eq!(life(&engine, me()), total, "ability {index}");
    }
}
