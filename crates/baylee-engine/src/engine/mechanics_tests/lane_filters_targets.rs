//! Questions the lane "filters" found asked wrongly: one target of each
//! opponent, and an optional clause about a card in exile.

use super::*;
use crate::event::Cause;
use crate::object::Status;
use baylee_cards_dsl::prelude::{loyalty, spell, triggered};
use baylee_cards_dsl::{
    Condition, CounterKind, Duration, Filter, Modifier, PlayerRel, ReflexiveWhen, TargetSpec,
    Trigger, TriggerRemember, TriggerZone,
};

const BEAR: u32 = 99_820;
const SWEEP: u32 = 99_821;
const RING: u32 = 99_822;
const AXE: u32 = 99_823;
const SLEEPER: u32 = 99_824;
const ECHO: u32 = 99_825;
const WALKER: u32 = 99_826;
const HERALD: u32 = 99_827;
const COPIER: u32 = 99_605;
const BALROG: u32 = 99_606;
const ENVOY: u32 = 99_607;

const ONE_OF_EACH: TargetReq =
    TargetReq::up_to(TargetSpec::ObjectOfEachOpponent(&Filter::CREATURE), 255);

static TAP_ONE_OF_EACH: &[AbilityDef] =
    &[spell!(&[Effect::TapTarget], targets = Some(ONE_OF_EACH))];
static RING_TAPS: &[AbilityDef] = &[free(&[Effect::TapTarget], Some(ONE_OF_EACH))];
static WALKER_TAPS: &[AbilityDef] = &[loyalty!(
    -2,
    &[Effect::TapTarget],
    targets = Some(ONE_OF_EACH)
)];
static HERALD_TAPS: &[AbilityDef] = &[triggered!(
    Trigger::ETB,
    &[Effect::TapTarget],
    targets = Some(ONE_OF_EACH)
)];
static ENVOY_TAPS: &[AbilityDef] = &[triggered!(
    Trigger::ETB,
    &[Effect::TapTarget],
    targets = Some(TargetReq::one(TargetSpec::ObjectOfEachOpponent(
        &Filter::CREATURE
    )))
)];
/// "When you do, for each opponent, …": a trigger a resolution creates.
static BALROG_TAPS: &[AbilityDef] = &[triggered!(
    Trigger::ETB,
    &[Effect::ReflexiveTrigger {
        when: ReflexiveWhen::Always,
        once: true,
        condition: None,
        targets: Some(ONE_OF_EACH),
        remember: TriggerRemember::None,
        effects: &[Effect::TapTarget],
    }]
)];
static COPIES_A_TRIGGER: &[AbilityDef] = &[free(
    &[Effect::CopyTargetAbility],
    Some(TargetReq::one(TargetSpec::AbilityOnStack(
        &Filter::ControlledByYou,
    ))),
)];
static AXE_KILLS: &[AbilityDef] = &[free(
    &[Effect::Destroy {
        target: TargetSpec::Object(&Filter::CREATURE),
        no_regen: false,
    }],
    Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
)];
static THEIR_CARD: Filter = Filter::OwnedBy(PlayerRel::EachOpponent);
static WAKES_SOONER: &[AbilityDef] = &[triggered!(
    Trigger::PutIntoGraveyard {
        origin: None,
        filter: &THEIR_CARD
    },
    &[Effect::MayDo {
        effects: &[Effect::RemoveCounterSelf {
            kind: CounterKind::Time,
            n: 1,
        }],
    }],
    zone = TriggerZone::Exile,
    condition = Some(Condition::SourceMatches(&Filter::Suspended))
)];
static ECHOES: &[AbilityDef] = &[spell!(
    &[Effect::CopyTargetSpell { mods: &[] }],
    targets = Some(TargetReq::one(TargetSpec::Spell(&Filter::Any)))
)];

fn cards() -> Vec<&'static CardDef> {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let mut walker = face("Walker", "{0}", TypeSet::PLANESWALKER);
    walker.loyalty = Some(3);
    vec![
        plain(BEAR, creature_face("Bear", "{2}", 2, 2), &[]),
        plain(WALKER, walker, WALKER_TAPS),
        plain(HERALD, creature_face("Herald", "{0}", 1, 1), HERALD_TAPS),
        plain(ENVOY, creature_face("Envoy", "{0}", 1, 1), ENVOY_TAPS),
        plain(BALROG, creature_face("Balrog", "{0}", 1, 1), BALROG_TAPS),
        plain(
            COPIER,
            face("Copier", "{0}", TypeSet::ARTIFACT),
            COPIES_A_TRIGGER,
        ),
        plain(
            SWEEP,
            face("Sweep", "{0}", TypeSet::INSTANT),
            TAP_ONE_OF_EACH,
        ),
        plain(RING, face("Ring", "{0}", TypeSet::ARTIFACT), RING_TAPS),
        plain(AXE, face("Axe", "{0}", TypeSet::ARTIFACT), AXE_KILLS),
        plain(SLEEPER, creature_face("Sleeper", "{6}", 4, 4), WAKES_SOONER),
        plain(ECHO, face("Echo", "{0}", TypeSet::INSTANT), ECHOES),
    ]
}

fn is_tapped(engine: &Bench, id: ObjectId) -> bool {
    engine
        .state()
        .object(id)
        .is_some_and(|object| object.status.contains(Status::TAPPED))
}

fn asked(engine: &Bench) -> (Vec<ObjectId>, u32, u32) {
    let Pending::ChooseTargets {
        options, min, max, ..
    } = engine.pending()
    else {
        panic!("expected a target question, got {:?}", engine.pending());
    };
    let mut options = options.clone();
    options.sort_unstable();
    (options, *min, *max)
}

fn aim(engine: &mut Bench, at: &[ObjectId]) {
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: at.to_vec(),
                players: vec![],
            },
        )
        .expect("a target that is offered");
}

fn cast_from_hand(engine: &mut Bench, index: u32) {
    let card = the(engine, ZoneLocation::Hand(me()), index);
    engine
        .apply(me(), PlayerAction::CastSpell { card })
        .expect("the spell can be cast");
}

/// The Bears of the two opponents, `me()` being the first of three seats.
fn their_bears(engine: &Bench) -> (Vec<ObjectId>, Vec<ObjectId>) {
    let of = |seat: u8| -> Vec<ObjectId> {
        let mut bears = objects(engine, ZoneLocation::Battlefield, BEAR);
        bears.retain(|&id| engine.state().object(id).unwrap().controller == PlayerId::new(seat));
        bears.sort_unstable();
        bears
    };
    let (left, right) = (of(1), of(2));
    assert_eq!((left.len(), right.len()), (2, 2));
    (left, right)
}

/// "For each opponent, up to one target creature that player controls": each
/// opponent's creatures are a question of their own, for a spell, for an
/// activated ability and for a loyalty ability (CR 115.1, 601.2c). Before
/// rules revision 6 it was one question over all of them.
#[test]
fn one_target_of_each_opponent_is_asked_opponent_by_opponent() {
    for (seed, revision, by) in [
        (820, 6, SWEEP),
        (821, 6, RING),
        (822, 6, WALKER),
        (823, 5, SWEEP),
        (824, 5, RING),
        (825, 5, WALKER),
    ] {
        let mut engine = bench(
            seed,
            cards(),
            [
                Seat::with(&[RING, BEAR]).holding(&[SWEEP, WALKER]),
                Seat::with(&[BEAR, BEAR]),
                Seat::with(&[BEAR, BEAR]),
            ],
        );
        engine.state.rules_revision = revision;
        to_main(&mut engine, me());
        let (left, right) = their_bears(&engine);
        if by == SWEEP {
            cast_from_hand(&mut engine, SWEEP);
        } else {
            if by == WALKER {
                cast_from_hand(&mut engine, WALKER);
                settle(&mut engine, me());
            }
            let source = the(&engine, ZoneLocation::Battlefield, by);
            activate(&mut engine, me(), source, 0);
        }
        let tapped = if revision >= 6 {
            assert_eq!(asked(&engine), (left.clone(), 0, 1));
            aim(&mut engine, &[left[0]]);
            assert_eq!(asked(&engine), (right.clone(), 0, 1));
            aim(&mut engine, &[right[1]]);
            vec![left[0], right[1]]
        } else {
            let mut all = [left.clone(), right.clone()].concat();
            all.sort_unstable();
            assert_eq!(asked(&engine), (all, 0, 4));
            aim(&mut engine, &left);
            left.clone()
        };
        settle(&mut engine, me());
        for id in left.into_iter().chain(right) {
            assert_eq!(
                is_tapped(&engine, id),
                tapped.contains(&id),
                "{by} at revision {revision}"
            );
        }
    }
}

#[test]
fn mandatory_targets_skip_only_opponents_without_candidates() {
    for revision in [8, 9] {
        let mut engine = bench(
            829,
            cards(),
            [
                Seat::default().holding(&[ENVOY]),
                Seat::with(&[BEAR, BEAR]),
                Seat::with(&[BEAR, BEAR]),
                Seat::default(),
            ],
        );
        engine.state.rules_revision = revision;
        to_main(&mut engine, me());
        let (left, right) = their_bears(&engine);
        cast_from_hand(&mut engine, ENVOY);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        for options in [left, right] {
            assert_eq!(
                asked(&engine),
                (options.clone(), u32::from(revision >= 9), 1)
            );
            aim(&mut engine, &options[..1]);
        }
        settle(&mut engine, me());
        let tapped = objects(&engine, ZoneLocation::Battlefield, BEAR)
            .into_iter()
            .filter(|&id| is_tapped(&engine, id))
            .count();
        assert_eq!(tapped, 2);
    }
}

#[test]
fn mandatory_group_is_rebuilt_if_an_opponent_leaves_between_picks() {
    for leaver in [1, 2] {
        let mut engine = bench(
            830,
            cards(),
            [
                Seat::default().holding(&[ENVOY]),
                Seat::with(&[BEAR, BEAR]),
                Seat::with(&[BEAR, BEAR]),
            ],
        );
        engine.state.rules_revision = 9;
        to_main(&mut engine, me());
        let (left, right) = their_bears(&engine);
        cast_from_hand(&mut engine, ENVOY);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        aim(&mut engine, &left[..1]);
        engine
            .apply(PlayerId::new(leaver), PlayerAction::Concede)
            .unwrap();
        let remaining = if leaver == 1 { right } else { left };
        assert_eq!(asked(&engine), (remaining.clone(), 1, 1));
        aim(&mut engine, &remaining[1..]);
        settle(&mut engine, me());
        assert!(!is_tapped(&engine, remaining[0]));
        assert!(is_tapped(&engine, remaining[1]));
    }
}

/// A trigger was asked opponent by opponent before that revision already. What
/// it did not keep below it is which opponent each target was chosen for.
#[test]
fn a_trigger_asks_as_it_did_before() {
    for (seed, revision) in [(826, 5), (827, 6)] {
        let mut engine = bench(
            seed,
            cards(),
            [
                Seat::default().holding(&[HERALD]),
                Seat::with(&[BEAR, BEAR]),
                Seat::with(&[BEAR, BEAR]),
            ],
        );
        engine.state.rules_revision = revision;
        to_main(&mut engine, me());
        let (left, right) = their_bears(&engine);
        cast_from_hand(&mut engine, HERALD);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        assert_eq!(asked(&engine), (left.clone(), 0, 1));
        aim(&mut engine, &[left[1]]);
        assert_eq!(asked(&engine), (right.clone(), 0, 1));
        aim(&mut engine, &[right[0]]);
        assert_eq!(
            engine.state().source_memory.target_groups.is_empty(),
            revision < 6
        );
        settle(&mut engine, me());
        for id in left.iter().chain(&right) {
            assert_eq!(
                is_tapped(&engine, *id),
                [left[1], right[0]].contains(id),
                "{revision}"
            );
        }
    }
}

/// `by` enters and its trigger waits on the stack, aimed at the first Bear of
/// each opponent. Returns the engine, those opponents' Bears and the trigger.
fn a_trigger_aimed_at_one_of_each(
    seed: u64,
    revision: u16,
    by: u32,
) -> (Bench, Vec<ObjectId>, Vec<ObjectId>, ObjectId) {
    let mut engine = bench(
        seed,
        cards(),
        [
            Seat::with(&[COPIER]).holding(&[by]),
            Seat::with(&[BEAR, BEAR]),
            Seat::with(&[BEAR, BEAR]),
        ],
    );
    engine.state.rules_revision = revision;
    to_main(&mut engine, me());
    let (left, right) = their_bears(&engine);
    cast_from_hand(&mut engine, by);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    aim(&mut engine, &[left[0]]);
    aim(&mut engine, &[right[0]]);
    let on_stack = engine.state().zones.list(ZoneLocation::Stack).clone();
    assert_eq!(on_stack.len(), 1, "{by}: the trigger alone");
    (engine, left, right, on_stack[0])
}

/// A copy of the trigger may choose new targets, each of them the opponent's
/// it was chosen for (CR 707.10c, 115.7d): it never takes two of one
/// opponent's. Below rules revision 6 it could.
#[test]
fn a_copied_trigger_aims_at_one_of_each_opponent_too() {
    for (seed, revision, by) in [
        (830, 6, HERALD),
        (831, 5, HERALD),
        (832, 6, BALROG),
        (833, 5, BALROG),
    ] {
        let (mut engine, left, right, trigger) = a_trigger_aimed_at_one_of_each(seed, revision, by);
        let copier = the(&engine, ZoneLocation::Battlefield, COPIER);
        activate(&mut engine, me(), copier, 0);
        aim(&mut engine, &[trigger]);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        let (offered, ..) = asked(&engine);
        if revision >= 6 {
            assert_eq!(offered, vec![left[1]], "{by}");
            aim(&mut engine, &[left[1]]);
            assert_eq!(asked(&engine).0, vec![right[1]], "{by}");
            aim(&mut engine, &[right[1]]);
        } else {
            assert!(offered.contains(&right[1]), "{by}: {offered:?}");
            aim(&mut engine, &[right[1]]);
            aim(&mut engine, &[]);
        }
        settle(&mut engine, me());
        for &id in left.iter().chain(&right) {
            assert_eq!(
                is_tapped(&engine, id),
                revision >= 6 || id != left[1],
                "{by} at revision {revision}"
            );
        }
    }
}

/// A target that comes under another opponent's control is no longer one
/// "that player controls", and the trigger leaves it alone (CR 608.2b); its
/// other target is legal still. Below rules revision 6 both were hit.
#[test]
fn a_triggers_target_that_changes_hands_is_illegal() {
    for (seed, revision, by) in [
        (834, 6, HERALD),
        (835, 5, HERALD),
        (836, 6, BALROG),
        (837, 5, BALROG),
    ] {
        let (mut engine, left, right, _) = a_trigger_aimed_at_one_of_each(seed, revision, by);
        let timestamp = engine.state.next_timestamp();
        engine
            .state
            .effects
            .register(crate::effects::ContinuousEffect {
                id: baylee_core::ids::EffectId::new(0),
                source: Some(left[0]),
                controller: PlayerId::new(2),
                layer: baylee_cards_dsl::Layer::Control,
                filter: crate::effects::EffectFilter::object(&engine.state, left[0]),
                modifier: Modifier::GainControl,
                timestamp,
                duration: Duration::Indefinitely,
                origin: crate::effects::EffectOrigin::Resolution,
            });
        engine.state.refresh_characteristics();
        settle(&mut engine, me());
        assert_eq!(
            [left[0], right[0]].map(|id| is_tapped(&engine, id)),
            [revision < 6, true],
            "{by} at revision {revision}"
        );
    }
}

/// "Up to one" of an opponent may be none, and the other is still asked about.
#[test]
fn an_opponent_may_be_left_out() {
    let mut engine = bench_now(
        829,
        cards(),
        [
            Seat::default().holding(&[SWEEP]),
            Seat::with(&[BEAR]),
            Seat::with(&[BEAR]),
        ],
    );
    to_main(&mut engine, me());
    cast_from_hand(&mut engine, SWEEP);
    aim(&mut engine, &[]);
    let (theirs, ..) = asked(&engine);
    aim(&mut engine, &theirs);
    settle(&mut engine, me());
    let tapped: Vec<ObjectId> = objects(&engine, ZoneLocation::Battlefield, BEAR)
        .into_iter()
        .filter(|&id| is_tapped(&engine, id))
        .collect();
    assert_eq!(tapped, theirs);
}

/// "You may remove a time counter from this card" is asked while the card is
/// in exile, from rules revision 6 on, and only while a counter is there to
/// be removed (CR 608.2d).
#[test]
fn an_optional_time_counter_is_removed_from_a_card_in_exile() {
    for (seed, revision, counters) in [(825, 6, 2), (826, 6, 1), (827, 5, 2)] {
        let mut engine = bench(
            seed,
            cards(),
            [Seat::with(&[AXE, SLEEPER]), Seat::with(&[BEAR])],
        );
        engine.state.rules_revision = revision;
        to_main(&mut engine, me());
        let sleeper = the(&engine, ZoneLocation::Battlefield, SLEEPER);
        let state = engine.dev_state_mut(me()).expect("dev commands");
        state
            .move_object(
                sleeper,
                ZoneLocation::Exile(me()),
                ZonePosition::Top,
                Cause::Effect,
            )
            .expect("exiled");
        let object = state.object_mut(sleeper).expect("the card");
        object.riders.push(crate::object::Rider::Suspend);
        object.counters.add(CounterKind::Time, counters);
        let left = |engine: &Bench| {
            engine
                .state()
                .object(sleeper)
                .map_or(0, |object| object.counters.get(CounterKind::Time))
        };
        let (axe, bear) = (
            the(&engine, ZoneLocation::Battlefield, AXE),
            the(&engine, ZoneLocation::Battlefield, BEAR),
        );
        activate(&mut engine, me(), axe, 0);
        aim(&mut engine, &[bear]);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::YesNo { .. })
                || e.state().zones.stack_is_empty()
                    && matches!(e.pending(), Pending::Priority { player, .. } if *player == me())
        });
        let is_asked = matches!(engine.pending(), Pending::YesNo { .. });
        assert_eq!(is_asked, revision >= 6, "at {revision}");
        if is_asked {
            engine.apply(me(), PlayerAction::YesNo(true)).expect("yes");
        }
        assert_eq!(
            left(&engine),
            if is_asked { counters - 1 } else { counters },
            "at {revision}"
        );
    }
}

/// "Whenever you play a card" is written as a cast of something that is not a
/// token: a copy of a spell is no card either (CR 109.1), and the card is.
#[test]
fn a_copy_of_a_spell_is_not_a_card() {
    let mut engine = bench(
        828,
        cards(),
        [Seat::default().holding(&[SWEEP, ECHO]), Seat::with(&[BEAR])],
    );
    to_main(&mut engine, me());
    let sweep = the(&engine, ZoneLocation::Hand(me()), SWEEP);
    engine
        .apply(me(), PlayerAction::CastSpell { card: sweep })
        .expect("the spell can be cast");
    aim(&mut engine, &[]);
    let echo = the(&engine, ZoneLocation::Hand(me()), ECHO);
    engine
        .apply(me(), PlayerAction::CastSpell { card: echo })
        .expect("the spell can be cast");
    aim(&mut engine, &[sweep]);
    walk_until(&mut engine, |e| {
        objects(e, ZoneLocation::Stack, SWEEP).len() == 2
            || !matches!(e.pending(), Pending::Priority { .. })
    });
    let spells = engine.state().zones.list(ZoneLocation::Stack).clone();
    let is_card = |id: ObjectId| {
        let object = engine.state().object(id).expect("on the stack");
        let filter = Filter::Not(&Filter::IsToken);
        crate::eval::matches(&filter, engine.state(), object, me(), id)
    };
    assert_eq!(spells.len(), 2);
    assert!(is_card(sweep));
    assert_eq!(spells.iter().filter(|&&id| is_card(id)).count(), 1);
}
