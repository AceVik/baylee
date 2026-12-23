//! A price that is something its payer has happen first: a counter of any kind
//! removed, the creature that dealt the damage sacrificed.

use super::*;
use baylee_cards_dsl::{
    Amount, CounterKind, Filter, PlayerRel, PriceTogether, RemoveCounterCount,
    RemoveCounterSubject, Trigger, triggered,
};
use baylee_core::ids::Defender;
use baylee_core::preset::RULES_REVISION;

const TOOL: u32 = 99_700;
const BEAR: u32 = 99_701;
const HELM: u32 = 99_702;

const fn a_counter(subject: RemoveCounterSubject) -> Effect {
    Effect::RemoveCounters {
        subject,
        kind: None,
        count: RemoveCounterCount::Exact(Amount::Fixed(1)),
    }
}

const GAIN_TWO: Effect = Effect::GainLife {
    amount: Amount::Fixed(2),
};

const fn first(paid: &'static [Effect]) -> PriceTogether {
    PriceTogether {
        player: PlayerRel::You,
        cost: Cost::FREE,
        paid,
        unpaid: &[],
    }
}

/// "You may remove a counter from a creature you control (from this). If you
/// do, you gain 2 life."
static TOOLS: &[AbilityDef] = &[
    free(
        &[Effect::PlayerMayPayTogether(&first(&[
            a_counter(RemoveCounterSubject::Choice(&Filter::YOUR_CREATURE)),
            GAIN_TWO,
        ]))],
        None,
    ),
    free(
        &[Effect::PlayerMayPayTogether(&first(&[
            a_counter(RemoveCounterSubject::Source),
            GAIN_TWO,
        ]))],
        None,
    ),
];
const FROM_A_CREATURE: u32 = 0;
const FROM_THIS: u32 = 1;

/// "Whenever a creature deals combat damage to a player, you may sacrifice it.
/// If you do, you gain 2 life."
static HELMS: &[AbilityDef] = &[triggered!(
    Trigger::DealsCombatDamageToPlayer(&Filter::CREATURE),
    &[Effect::PlayerMayPayTogether(&first(&[
        Effect::SacrificeEvent,
        GAIN_TWO,
    ]))]
)];

fn board(revision: u16, mine: &[u32], theirs: &[u32]) -> Bench {
    let thing = |index, name, types, abilities| {
        card(
            index,
            face(name, "{0}", types),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let mut engine = bench_at(
        revision,
        700,
        vec![
            thing(TOOL, "Tool", TypeSet::ARTIFACT, TOOLS),
            card(
                BEAR,
                creature_face("Bear", "{0}", 2, 2),
                KeywordSet::EMPTY,
                &[],
            ),
            thing(HELM, "Helm", TypeSet::ARTIFACT, HELMS),
        ],
        [Seat::with(mine), Seat::with(theirs)],
    );
    to_main(&mut engine, me());
    engine
}

#[track_caller]
fn choose(engine: &mut Bench, objects: &[ObjectId]) {
    let objects = objects.to_vec();
    engine
        .apply(me(), PlayerAction::ChooseObjects { objects })
        .expect("a creature");
}

/// Walks to a yes-or-no question for me and says yes; whether there was one.
fn yes(engine: &mut Bench) -> bool {
    walk_until(engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
            || (e.state().zones.stack_is_empty() && matches!(e.pending(), Pending::Priority { .. }))
    });
    let Pending::YesNo { player, .. } = *engine.pending() else {
        return false;
    };
    assert_eq!(player, me());
    engine.apply(me(), PlayerAction::YesNo(true)).expect("yes");
    true
}

fn put(engine: &mut Bench, on: ObjectId, kind: CounterKind) {
    let object = engine.state.object_mut(on).expect("in play");
    object.counters.add(kind, 1);
    engine.refresh_offer();
}

/// Only what has a counter pays, whatever its kind; without one nobody is
/// asked (CR 118.3).
#[test]
fn a_counter_of_any_kind_is_removed_first() {
    let mut engine = board(RULES_REVISION, &[TOOL, BEAR, BEAR, BEAR], &[BEAR]);
    let tool = the(&engine, ZoneLocation::Battlefield, TOOL);
    let bears = objects(&engine, ZoneLocation::Battlefield, BEAR);
    let (mine, theirs): (Vec<_>, Vec<_>) = bears
        .iter()
        .partition(|&&id| engine.state().object(id).expect("in play").controller == me());
    put(&mut engine, theirs[0], CounterKind::P1P1);
    for index in [FROM_A_CREATURE, FROM_THIS] {
        activate(&mut engine, me(), tool, index);
        assert!(!yes(&mut engine), "no counter of mine for {index}");
    }
    put(&mut engine, mine[0], CounterKind::Charge);
    put(&mut engine, mine[1], CounterKind::P1P1);
    activate(&mut engine, me(), tool, FROM_A_CREATURE);
    assert!(yes(&mut engine));
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("which creature, not {:?}", engine.pending());
    };
    assert_eq!(options, mine[..2]);
    choose(&mut engine, &mine[..1]);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 22);
    let left = |engine: &Bench, id| {
        let object = engine.state().object(id).expect("in play");
        object.counters.iter().map(|(_, n)| n).sum::<u16>()
    };
    assert_eq!((left(&engine, mine[0]), left(&engine, mine[1])), (0, 1));
    put(&mut engine, tool, CounterKind::Charge);
    activate(&mut engine, me(), tool, FROM_THIS);
    assert!(yes(&mut engine));
    settle(&mut engine, me());
    assert_eq!((left(&engine, tool), life(&engine, me())), (0, 24));
}

/// `COMPAT(rules_revision 6)`: an older game asked without a counter too, and
/// a yes bought the rest.
#[test]
fn an_older_game_asks_without_a_counter() {
    let mut engine = board(5, &[TOOL], &[]);
    let tool = the(&engine, ZoneLocation::Battlefield, TOOL);
    activate(&mut engine, me(), tool, FROM_THIS);
    assert!(yes(&mut engine));
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 22);
}

/// One's own creature is sacrificed for the life; nobody is asked for one that
/// is gone, nor for an opponent's (CR 701.21a).
#[test]
fn what_dealt_the_damage_is_sacrificed_first() {
    for gone in [false, true] {
        let mut engine = board(RULES_REVISION, &[HELM, BEAR], &[HELM]);
        let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
        walk_until(
            &mut engine,
            |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me()),
        );
        engine
            .apply(
                me(),
                PlayerAction::DeclareAttackers {
                    attackers: vec![(bear, Defender::Player(them()))],
                },
            )
            .expect("an attack");
        walk_until(&mut engine, |e| life(e, them()) == 18);
        if gone {
            engine
                .state
                .move_object(
                    bear,
                    ZoneLocation::Exile(me()),
                    crate::zone::ZonePosition::Top,
                    crate::event::Cause::Effect,
                )
                .expect("it goes");
        }
        // Theirs hears it as well and has nothing of its own to sacrifice.
        assert_eq!(yes(&mut engine), !gone);
        settle(&mut engine, me());
        let dead = objects(&engine, ZoneLocation::Graveyard(me()), BEAR).len();
        assert_eq!(dead, usize::from(!gone));
        assert_eq!(life(&engine, me()), if gone { 20 } else { 22 });
        assert_eq!(life(&engine, them()), 18);
    }
}
