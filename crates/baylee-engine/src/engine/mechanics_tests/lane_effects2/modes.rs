//! Modes counted by their pawprints (CR 700.2i) and a mode chosen at random
//! as a trigger goes on the stack (CR 603.3c).

use super::*;
use crate::choice::CastModeKind;
use baylee_cards_dsl::{AmountCmp, Condition, ModalRestriction, ModeCount, SpellMode};

const ANY_BODY: TargetSpec = TargetSpec::Object(&Filter::CREATURE);
const COUNTER: &[Effect] = &[Effect::AddCounter {
    kind: CounterKind::P1P1,
    amount: Amount::Fixed(1),
}];
/// One pawprint for a life, two for a counter on a creature, three for ten.
static SEASON: &[AbilityDef] = &[AbilityDef::Modal {
    modes: &[
        SpellMode {
            pawprints: 1,
            ..SpellMode::new(&[Effect::gain_life(1)])
        },
        SpellMode {
            pawprints: 2,
            targets: Some(TargetReq::one(ANY_BODY)),
            ..SpellMode::new(COUNTER)
        },
        SpellMode {
            pawprints: 3,
            ..SpellMode::new(&[Effect::gain_life(10)])
        },
    ],
    choose: ModeCount { min: 0, max: 5 },
    can_repeat_modes: true,
}];

fn grown(engine: &Bench, id: ObjectId) -> u16 {
    engine
        .state()
        .object(id)
        .expect("still an object")
        .counters
        .get(CounterKind::P1P1)
}

fn announced(engine: &Bench) -> Vec<u32> {
    let Pending::ChooseCastMode { options, .. } = engine.pending() else {
        panic!("the modes come first, got {:?}", engine.pending())
    };
    options
        .iter()
        .map(|option| match option.kind {
            CastModeKind::RepeatedModes(packed) => packed,
            other => panic!("modes that may repeat, got {other:?}"),
        })
        .collect()
}

#[track_caller]
fn take(engine: &mut Bench, packed: u32) {
    let at = announced(engine)
        .iter()
        .position(|set| *set == packed)
        .expect("this choice of modes is offered");
    engine
        .apply(me(), PlayerAction::ChooseMode(at))
        .expect("an offered choice");
}

/// "Choose up to five {P} worth of modes. You may choose the same mode more
/// than once": what is chosen comes to at most five, each mode is targeted
/// and carried out as often as it was chosen, and nothing may be chosen.
#[test]
fn a_season_is_chosen_by_its_pawprints() {
    for (packed, life_gained, counters_put) in
        [(0x110, 10, 1), (0x021, 1, 2), (0x005, 5, 0), (0, 0, 0)]
    {
        let (mut engine, _) = game(sorcery(SEASON), false, &[], &[GIANT]);
        let giant = the(&engine, ZoneLocation::Battlefield, GIANT);
        let before = life(&engine, me());
        let spell = cast(&mut engine);
        let sets = announced(&engine);
        assert_eq!(sets.len(), 16, "a + 2b + 3c <= 5");
        assert!(!sets.contains(&0x111), "six pawprints are too many");
        take(&mut engine, packed);
        for _ in 0..counters_put {
            choose(&mut engine, &[giant]);
        }
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()) - before, life_gained, "{packed:#x}");
        assert_eq!(grown(&engine, giant), counters_put, "{packed:#x}");
        assert_eq!(zone_of(&engine, spell), Zone::Graveyard, "{packed:#x}");
    }
}

/// A mode without a legal target is in none of the choices (CR 700.2a), and
/// the others still count by their pawprints.
#[test]
fn a_season_without_a_creature_leaves_that_mode_out() {
    let (mut engine, _) = game(sorcery(SEASON), false, &[], &[]);
    cast(&mut engine);
    let sets = announced(&engine);
    assert_eq!(sets.len(), 9, "a + 3c <= 5");
    assert!(sets.iter().all(|set| set & 0xf0 == 0));
}

const LIFE: Amount = Amount::LifeTotal(PlayerRel::You);
const MODES: &[SpellMode] = &[
    SpellMode::new(&[Effect::gain_life(1)]),
    SpellMode::new(&[Effect::gain_life(10)]),
    SpellMode {
        targets: Some(TargetReq::one(ANY_BODY)),
        ..SpellMode::new(COUNTER)
    },
];
static AT_RANDOM: &[AbilityDef] = &[modal_triggered!(
    Trigger::ETB,
    MODES,
    restriction = ModalRestriction::AtRandomUnless(None)
)];
static AT_RANDOM_UNLESS_RICH: &[AbilityDef] = &[modal_triggered!(
    Trigger::ETB,
    MODES,
    restriction = ModalRestriction::AtRandomUnless(Some(&Condition::AmountCompare {
        left: &LIFE,
        op: AmountCmp::AtLeast,
        right: &Amount::Fixed(21),
    }))
)];

/// The game after the permanent with `abilities` has entered, played with
/// `seed`, up to a question or the end of the trigger; and the life gained.
fn entered(
    seed: u64,
    abilities: &'static [AbilityDef],
    start: i32,
    against: &[u32],
) -> (Bench, i32) {
    let mut mine = Seat::with(&[]);
    mine.hand = vec![SPELL];
    let mut cards = bodies();
    cards.push(permanent("{0}", abilities));
    let mut engine = bench(seed, cards, [mine, Seat::with(against)]);
    to_main(&mut engine, me());
    let seat = usize::from(me().get());
    engine.state.players[seat].life = start;
    cast(&mut engine);
    walk_until(&mut engine, |e| {
        !matches!(e.pending(), Pending::Priority { .. })
            || life(e, me()) != start
            || (e.state.zones.list(ZoneLocation::Stack).is_empty()
                && objects(e, ZoneLocation::Battlefield, SPELL).len() == 1
                && e.trigger_queue.is_empty())
    });
    let gained = life(&engine, me()) - start;
    (engine, gained)
}

/// "Choose one at random": nobody is asked for a mode, every mode that can be
/// chosen comes up, one without a target never does, and the same seed picks
/// the same.
#[test]
fn a_mode_at_random_is_picked_from_those_that_can_be_chosen() {
    let mut seen = [0, 0];
    for seed in 7300..7324 {
        let (engine, gained) = entered(seed, AT_RANDOM, 20, &[]);
        assert!(
            matches!(engine.pending(), Pending::Priority { .. }),
            "seed {seed}: {:?}",
            engine.pending()
        );
        assert!(gained == 1 || gained == 10, "seed {seed}: gained {gained}");
        seen[usize::from(gained == 10)] += 1;
        assert_eq!(entered(seed, AT_RANDOM, 20, &[]).1, gained, "seed {seed}");
    }
    assert!(seen[0] > 4 && seen[1] > 4, "both come up: {seen:?}");
}

/// The mode picked is an ordinary mode from there on: its target is chosen by
/// the ability's controller (CR 603.3d).
#[test]
fn the_target_of_a_mode_at_random_is_chosen() {
    let aimed = (7300..7324)
        .filter(|seed| {
            let (mut engine, _) = entered(*seed, AT_RANDOM, 20, &[GIANT]);
            if !matches!(engine.pending(), Pending::ChooseTargets { .. }) {
                return false;
            }
            let giant = the(&engine, ZoneLocation::Battlefield, GIANT);
            choose(&mut engine, &[giant]);
            settle(&mut engine, me());
            assert_eq!(grown(&engine, giant), 1);
            true
        })
        .count();
    assert!((3..=16).contains(&aimed), "about a third of 24: {aimed}");
}

/// "If …, you choose one instead": the condition is looked at as the ability
/// goes on the stack.
#[test]
fn a_mode_at_random_is_chosen_instead_while_the_condition_holds() {
    for seed in 7300..7306 {
        let (engine, _) = entered(seed, AT_RANDOM_UNLESS_RICH, 20, &[]);
        assert!(matches!(engine.pending(), Pending::Priority { .. }));
        let (mut engine, gained) = entered(seed, AT_RANDOM_UNLESS_RICH, 21, &[]);
        assert_eq!(gained, 0);
        let Pending::ChooseCastMode { options, .. } = engine.pending() else {
            panic!("the controller chooses, got {:?}", engine.pending())
        };
        assert_eq!(options.len(), 2, "the mode without a target is left out");
        engine
            .apply(me(), PlayerAction::ChooseMode(1))
            .expect("the second mode");
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), 31);
    }
}

/// "If you've discarded a card this turn, you choose one instead", as the only
/// thing in the game that asks about discards: how many there were decides the
/// game, so two games that differ in it alone are not the same state.
#[test]
fn what_a_random_mode_asks_is_part_of_the_state() {
    static ASKS: &[AbilityDef] = &[modal_triggered!(
        Trigger::ETB,
        MODES,
        restriction = ModalRestriction::AtRandomUnless(Some(&Condition::AmountCompare {
            left: &Amount::CardsDiscardedThisTurn(PlayerRel::You),
            op: AmountCmp::AtLeast,
            right: &Amount::Fixed(1),
        }))
    )];
    let table = |abilities| {
        let mut cards = bodies();
        cards.push(permanent("{0}", abilities));
        let mut engine = bench(7330, cards, [Seat::with(&[SPELL]), Seat::default()]);
        to_main(&mut engine, me());
        engine
    };
    for (abilities, differ) in [(ASKS, true), (AT_RANDOM, false)] {
        let engine = table(abilities);
        let mut after = table(abilities);
        assert_eq!(
            engine.state().snapshot_hash(),
            after.state().snapshot_hash()
        );
        after.state.per_turn.note_discard(me());
        assert_eq!(
            engine.state().snapshot_hash() != after.state().snapshot_hash(),
            differ
        );
    }
}
