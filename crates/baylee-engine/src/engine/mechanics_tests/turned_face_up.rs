//! "As this creature is turned face up, put counters on it" (CR 708.11) and
//! "can't be turned face up", at the special action and at an effect.

use super::*;
use crate::choice::TURN_FACE_UP;
use crate::object::Status;
use baylee_cards_dsl::{
    Amount, Condition, CounterKind, FaceDownSpec, Filter, Modifier, ReplacementRule, Trigger,
    ZoneSel, static_ability, triggered,
};

const SPY: u32 = 99_780;
const BEAR: u32 = 99_781;
const WATCHDOG: u32 = 99_782;

static OTHERS: Filter = Filter::And(&[Filter::YOUR_CREATURE, Filter::Another]);
/// Counters for the other creatures, and life equal to its power once it is
/// face up.
static SPYING: &[AbilityDef] = &[
    AbilityDef::Replacement(ReplacementRule::TurnedFaceUpWithCounters {
        kind: CounterKind::P1P1,
        amount: Amount::CountOf {
            filter: &OTHERS,
            zone: ZoneSel::Battlefield,
        },
    }),
    triggered!(
        Trigger::TurnedFaceUp,
        &[Effect::GainLife {
            amount: Amount::SourcePower,
        }]
    ),
];
static OPPOSING: Filter = Filter::ControlledByOpponent;
static GUARDS: &[AbilityDef] = &[static_ability!(
    OPPOSING,
    Modifier::CantBeTurnedFaceUp,
    condition = Some(Condition::YourTurn)
)];

/// A face-down Spy beside two Bears, and what the other player has.
fn board(theirs: &[u32]) -> (Bench, ObjectId) {
    let none = KeywordSet::EMPTY;
    let mut spy = creature_face("Spy", "{2}", 1, 1);
    spy.rare = rare(FaceRare {
        morph: Some(ManaCost::ZERO),
        ..FaceRare::NONE
    });
    let cards = vec![
        card(SPY, spy, none, SPYING),
        card(BEAR, creature_face("Bear", "{1}{G}", 2, 2), none, &[]),
        card(
            WATCHDOG,
            creature_face("Watchdog", "{1}{W}", 1, 1),
            none,
            GUARDS,
        ),
    ];
    let mine = Seat::with(&[SPY, BEAR, BEAR]);
    let mut engine = bench(780, cards, [mine, Seat::with(theirs)]);
    let spy = the(&engine, ZoneLocation::Battlefield, SPY);
    assert!(
        engine
            .state
            .turn_permanent_face_down(spy, FaceDownSpec::DEFAULT)
    );
    (engine, spy)
}

fn counters(engine: &Bench, id: ObjectId) -> (bool, u16) {
    let object = engine.state().object(id).unwrap();
    (
        object.status.contains(Status::FACE_DOWN),
        object.counters.get(CounterKind::P1P1),
    )
}

/// The counters are on it before anything can see it face up.
#[test]
fn it_is_turned_face_up_with_its_counters() {
    let (mut engine, spy) = board(&[]);
    to_main(&mut engine, me());
    let (_, legal) = offer(&engine);
    assert!(legal.abilities.contains(&(spy, TURN_FACE_UP)));
    engine
        .apply(
            me(),
            PlayerAction::ActivateAbility {
                source: spy,
                ability_index: TURN_FACE_UP,
            },
        )
        .expect("a morph cost of nothing");
    assert_eq!(counters(&engine, spy), (false, 2));
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 23, "a 3/3 as the ability triggered");
}

#[test]
fn an_effect_turns_it_face_up_with_its_counters() {
    let (mut engine, spy) = board(&[]);
    assert!(engine.state.turn_permanent_face_up(spy));
    assert_eq!(counters(&engine, spy), (false, 2));
}

/// Forbidden in the other player's turn, by either way, and only then.
#[test]
fn what_cant_be_turned_face_up_stays_face_down() {
    let (mut engine, spy) = board(&[WATCHDOG]);
    to_main(&mut engine, me());
    let (_, legal) = offer(&engine);
    assert!(legal.abilities.contains(&(spy, TURN_FACE_UP)), "my turn");
    walk_until(&mut engine, |e| {
        e.state().turn.active == them()
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == me())
    });
    let (_, legal) = offer(&engine);
    assert!(!legal.abilities.contains(&(spy, TURN_FACE_UP)));
    assert!(!engine.state.turn_permanent_face_up(spy));
    assert_eq!(counters(&engine, spy), (true, 0));
}
