//! Questions the lane "filters" found asked wrongly: one target of each
//! opponent.

use super::*;
use crate::object::Status;
use baylee_cards_dsl::prelude::{loyalty, spell, triggered};
use baylee_cards_dsl::{Filter, TargetSpec, Trigger};

const BEAR: u32 = 99_820;
const SWEEP: u32 = 99_821;
const RING: u32 = 99_822;
const WALKER: u32 = 99_826;
const HERALD: u32 = 99_827;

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

fn cards() -> Vec<&'static CardDef> {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let mut walker = face("Walker", "{0}", TypeSet::PLANESWALKER);
    walker.loyalty = Some(3);
    vec![
        plain(BEAR, creature_face("Bear", "{2}", 2, 2), &[]),
        plain(WALKER, walker, WALKER_TAPS),
        plain(HERALD, creature_face("Herald", "{0}", 1, 1), HERALD_TAPS),
        plain(
            SWEEP,
            face("Sweep", "{0}", TypeSet::INSTANT),
            TAP_ONE_OF_EACH,
        ),
        plain(RING, face("Ring", "{0}", TypeSet::ARTIFACT), RING_TAPS),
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

/// A trigger was asked opponent by opponent before that revision already, and
/// plays in both as it did: it records no groups, so what checks its targets
/// on resolution stays what it was.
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
        assert!(engine.state().source_memory.target_groups.is_empty());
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
