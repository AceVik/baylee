//! `Effect::CountersInExile` and `Effect::GainSuspend`: "Exile target
//! creature and put two time counters on it. If it doesn't have suspend, it
//! gains suspend."

use super::*;
use crate::choice::YesNoPrompt;
use crate::zone::Zone;
use baylee_cards_dsl::{Amount, CounterKind, Filter, TargetSpec};

const DRIVER: u32 = 99_770;
const BEAR: u32 = 99_771;

const CREATURE: TargetSpec = TargetSpec::Object(&Filter::CREATURE);
static DRIVE: &[AbilityDef] = &[free(
    &[Effect::CaptureAffected {
        first: &[Effect::Exile { target: CREATURE }],
        then: &[Effect::ForEachRemembered {
            filter: &Filter::Any,
            effects: &[
                Effect::CountersInExile {
                    card: TargetSpec::EventObject,
                    kind: CounterKind::Time,
                    amount: Amount::Fixed(2),
                },
                Effect::GainSuspend {
                    card: TargetSpec::EventObject,
                },
            ],
        }],
    }],
    Some(TargetReq::one(CREATURE)),
)];

fn cards() -> Vec<&'static CardDef> {
    vec![
        card(
            DRIVER,
            face("Driver", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            DRIVE,
        ),
        card(
            BEAR,
            creature_face("Bear", "{2}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        ),
    ]
}

/// A Bear of the other seat, exiled in the first seat's main phase.
fn table(seed: u64) -> (Bench, ObjectId) {
    let mut engine = bench_now(seed, cards(), [Seat::with(&[DRIVER]), Seat::with(&[BEAR])]);
    to_main(&mut engine, me());
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    let driver = the(&engine, ZoneLocation::Battlefield, DRIVER);
    activate(&mut engine, me(), driver, 0);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![bear],
                players: vec![],
            },
        )
        .expect("the Bear is a target");
    settle(&mut engine, me());
    (engine, bear)
}

fn time(engine: &Bench, card: ObjectId) -> (Zone, u16) {
    let object = engine.state().object(card).expect("the Bear");
    (object.zone, object.counters.get(CounterKind::Time))
}

/// CR 702.62a: its owner, not the player who exiled it, removes a counter in
/// each of their upkeeps and may then cast it for nothing; the creature has
/// haste.
#[test]
fn the_owner_of_the_exiled_card_counts_down_and_casts_it() {
    let (mut engine, bear) = table(770);
    assert_eq!(time(&engine, bear), (Zone::Exile, 2));
    to_main(&mut engine, them());
    assert_eq!(time(&engine, bear), (Zone::Exile, 1));
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    let Pending::YesNo {
        player,
        prompt: YesNoPrompt::CastWithoutPaying { card },
        ..
    } = engine.pending().clone()
    else {
        panic!("suspend asks: {:?}", engine.pending())
    };
    assert_eq!((player, card), (them(), bear));
    assert_eq!(engine.state().turn.active, them());
    engine
        .apply(them(), PlayerAction::YesNo(true))
        .expect("yes");
    to_main(&mut engine, them());
    let object = engine.state().object(bear).expect("the Bear");
    assert_eq!(object.zone, Zone::Battlefield);
    assert!(
        object
            .characteristics()
            .keywords
            .contains(KeywordSet::HASTE),
        "it has haste"
    );
}

/// A card that leaves exile any other way is a new object without suspend
/// (CR 400.7), also when it is exiled again.
#[test]
fn a_card_that_left_exile_is_not_suspended_any_more() {
    let (mut engine, bear) = table(771);
    let state = engine.dev_state_mut(me()).expect("dev commands");
    for to in [ZoneLocation::Graveyard(them()), ZoneLocation::Exile(them())] {
        state
            .move_object(bear, to, ZonePosition::Top, Cause::Effect)
            .expect("moved");
    }
    state
        .object_mut(bear)
        .expect("the Bear")
        .counters
        .set(CounterKind::Time, 1);
    for seat in [them(), me(), them()] {
        to_main(&mut engine, seat);
    }
    assert_eq!(time(&engine, bear), (Zone::Exile, 1));
}
