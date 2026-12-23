//! `ActivationZone::Exile` and `GraveyardOrExile`: "Put this card from exile
//! onto the battlefield tapped", "Return this card from your graveyard or
//! from exile to the battlefield tapped."

use super::*;
use crate::object::Status;
use crate::zone::Zone;
use baylee_cards_dsl::{Duration, MoveSubject, TargetSpec, ZoneRef};

const DRIFTER: u32 = 99_795;
const UNDYING: u32 = 99_796;

const fn back(from: Option<ZoneRef>) -> Effect {
    Effect::MoveAndModify {
        subject: MoveSubject::Target(TargetSpec::ThisObject),
        expected_origin: from,
        blink: false,
        owner_control: false,
        tapped: true,
        face: None,
        counters: None,
        modifiers: &[],
        duration: Duration::Indefinitely,
        attach_source: false,
        when_source_leaves: None,
    }
}

const fn from_zone(
    zone: ActivationZone,
    timing: ActivationTiming,
    effects: &'static [Effect],
) -> AbilityDef {
    AbilityDef::Activated {
        cost: Cost::FREE,
        effects,
        targets: None,
        second_targets: None,
        third_targets: None,
        timing,
        mana_ability: false,
        zone,
        limit: ActivationLimit::Unlimited,
        x_value: baylee_cards_dsl::ActivationX::Any,
        cost_reduction: None,
    }
}

static DRIFT: &[AbilityDef] = &[from_zone(
    ActivationZone::Exile,
    ActivationTiming::SorcerySpeed,
    &[back(Some(ZoneRef::Exile))],
)];
static RETURN: &[AbilityDef] = &[from_zone(
    ActivationZone::GraveyardOrExile,
    ActivationTiming::InstantSpeed,
    &[back(None)],
)];

fn cards() -> Vec<&'static CardDef> {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    vec![
        plain(DRIFTER, creature_face("Drifter", "{5}", 3, 5), DRIFT),
        plain(UNDYING, creature_face("Undying", "{3}", 4, 4), RETURN),
    ]
}

/// `card` of the first seat, moved to `to` before that seat's main phase.
fn lying(seed: u64, card: u32, to: ZoneLocation) -> (Bench, ObjectId) {
    let mut engine = bench_now(seed, cards(), [Seat::with(&[card]), Seat::with(&[])]);
    let id = the(&engine, ZoneLocation::Battlefield, card);
    engine
        .dev_state_mut(me())
        .expect("dev commands")
        .move_object(id, to, ZonePosition::Top, Cause::Effect)
        .expect("moved");
    to_main(&mut engine, me());
    (engine, id)
}

fn offered(engine: &Bench, card: ObjectId) -> bool {
    offer(engine).1.abilities.contains(&(card, 0))
}

fn returns_tapped(engine: &mut Bench, card: ObjectId) {
    activate(engine, me(), card, 0);
    settle(engine, me());
    let object = engine.state().object(card).expect("the card");
    assert_eq!((object.zone, object.controller), (Zone::Battlefield, me()));
    assert!(object.status.contains(Status::TAPPED));
    assert!(!offered(engine, card), "it does not work from here");
}

#[test]
fn a_card_comes_back_from_exile() {
    let (mut engine, drifter) = lying(795, DRIFTER, ZoneLocation::Exile(me()));
    assert!(offered(&engine, drifter));
    returns_tapped(&mut engine, drifter);
}

/// Only its owner, only as a sorcery, only from exile, and not while it lies
/// face down.
#[test]
fn it_works_for_its_owner_and_face_up() {
    let (mut engine, drifter) = lying(796, DRIFTER, ZoneLocation::Exile(me()));
    to_main(&mut engine, them());
    assert!(!offered(&engine, drifter), "not for the other seat");
    engine
        .apply(them(), PlayerAction::PassPriority)
        .expect("a pass");
    let (player, _) = offer(&engine);
    assert_eq!(player, me());
    assert!(!offered(&engine, drifter), "not in another player's turn");

    let (engine, drifter) = lying(797, DRIFTER, ZoneLocation::Graveyard(me()));
    assert!(!offered(&engine, drifter), "not from the graveyard");

    let (mut engine, drifter) = lying(798, DRIFTER, ZoneLocation::Exile(me()));
    engine
        .dev_state_mut(me())
        .expect("dev commands")
        .object_mut(drifter)
        .expect("the Drifter")
        .status
        .insert(Status::FACE_DOWN);
    for seat in [them(), me()] {
        to_main(&mut engine, seat);
    }
    assert!(!offered(&engine, drifter), "not face down");
    engine
        .apply(
            me(),
            PlayerAction::ActivateAbility {
                source: drifter,
                ability_index: 0,
            },
        )
        .expect_err("and it is refused as well");
}

#[test]
fn a_card_comes_back_from_either_zone() {
    for (seed, from) in [
        (799, ZoneLocation::Graveyard(me())),
        (800, ZoneLocation::Exile(me())),
    ] {
        let (mut engine, undying) = lying(seed, UNDYING, from);
        assert!(offered(&engine, undying), "{from:?}");
        returns_tapped(&mut engine, undying);
    }
}

/// The card that left the zone in response is another object (CR 400.7).
#[test]
fn a_card_that_moved_in_response_stays_where_it_is() {
    let (mut engine, undying) = lying(801, UNDYING, ZoneLocation::Graveyard(me()));
    activate(&mut engine, me(), undying, 0);
    engine
        .dev_state_mut(me())
        .expect("dev commands")
        .move_object(
            undying,
            ZoneLocation::Exile(me()),
            ZonePosition::Top,
            Cause::Effect,
        )
        .expect("moved");
    settle(&mut engine, me());
    assert_eq!(
        engine.state().object(undying).expect("the card").zone,
        Zone::Exile
    );
}
