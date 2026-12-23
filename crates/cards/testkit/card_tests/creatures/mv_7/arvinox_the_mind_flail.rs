//! Arvinox: a creature only over three stolen permanents, and a hand hidden
//! at the bottom of the other library.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use baylee_engine::zone::{ZoneLocation, ZonePosition};
use kit::{P0, P1};

const BEARS: CardIndex = index::GRIZZLY_BEARS;
const BOLT: CardIndex = index::LIGHTNING_BOLT;
const THEFT: CardIndex = index::CONTROL_MAGIC;

fn card() -> CardIndex {
    card_index("9abecd23-a2d9-43c7-8d01-f8afdc53026e")
}

fn is_creature(e: &Engine<RegistryLookup>, id: ObjectId) -> bool {
    let object = e.state().object(id).expect("it is there");
    object.characteristics().types.contains(TypeSet::CREATURE)
}

/// Seat 0's Arvinox has ended a turn over `bottom`, the last card of seat 1's
/// library. Seat 0 is back in its main phase.
#[track_caller]
fn a_turn_over(bottom: CardIndex) -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[bottom]);
    let bottom = in_hand(&e, P1, bottom).expect("it is in hand");
    e.dev_state_mut(P1)
        .expect("the harness may set up")
        .move_object(
            bottom,
            ZoneLocation::Library(P1),
            ZonePosition::Bottom,
            baylee_engine::event::Cause::Setup,
        )
        .expect("a hand card may be moved");
    e.refresh_offer();
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert_eq!(kit::zone_of(&e, bottom), Zone::Exile);
    pass_until(&mut e, |e| {
        e.state().turn.active == P0
            && e.state().turn.phase == Phase::FirstMain
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P0)
    });
    (e, bottom)
}

/// "Exile the bottom card of each opponent's library face down": seat 0 may
/// look at it, its owner may not, and black mana pays for a green creature.
#[test]
fn the_bottom_card_is_hidden_and_cast_for_mana_of_any_color() {
    let (mut e, bears) = a_turn_over(BEARS);
    let hidden = e.state().object(bears).unwrap();
    assert!(hidden.status.contains(Status::FACE_DOWN));
    assert!(hidden.may_look_at_exile(P0) && !hidden.may_look_at_exile(P1));
    kit::float(&mut e, P0, &[(ManaColor::Black, 2)]);
    e.apply(P0, PlayerAction::CastSpell { card: bears })
        .expect("a permanent spell may be cast");
    kit::settle(&mut e);
    assert_eq!(kit::obj(&e, P0, BEARS), bears);
}

/// "You may cast permanent spells from among them": an instant stays there.
#[test]
fn an_instant_among_them_is_not_cast() {
    let (mut e, bolt) = a_turn_over(BOLT);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    let Pending::Priority { legal, .. } = e.pending() else {
        panic!("priority expected, got {:?}", e.pending());
    };
    assert!(!legal.castable.contains(&bolt));
}

/// "Arvinox isn't a creature unless you control three or more permanents you
/// don't own."
#[test]
fn three_stolen_permanents_make_it_a_creature() {
    let mut e = kit::game_now(SEED, &[card()], &[BEARS; 3], &[THEFT; 3], &[]);
    let arvinox = kit::obj(&e, P0, card());
    for stolen in 0..3 {
        assert!(!is_creature(&e, arvinox), "over {stolen}");
        let bears = kit::obj(&e, P1, BEARS);
        kit::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
        kit::cast_at(&mut e, P0, THEFT, &[bears], &[]);
    }
    assert!(is_creature(&e, arvinox));
    assert_eq!(pt(&e, arvinox), (9, 9));
}
