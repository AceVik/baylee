//! Experimental Lab // Staff Room: a manifested creature with counters, and
//! the choice after combat damage.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use baylee_engine::choice::CastModeKind;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("8869df0c-fe84-4964-8d38-a8ecefa9c252")
}

/// "When you unlock this door, manifest dread, then put two +1/+1 counters
/// and a trample counter on that creature."
#[test]
fn the_lab_makes_a_trampling_face_down_creature() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 3)],
    );
    cast_with_floating(&mut e, P0, card());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let left = choose_cast_kind(&e, CastModeKind::Face(0));
        e.apply(P0, PlayerAction::ChooseMode(left)).unwrap();
    }
    let top = kit::top_of(&e, P0, 2);
    kit::resolve_with(&mut e, &top);
    let made = top
        .into_iter()
        .find(|id| kit::zone_of(&e, *id) == Zone::Battlefield)
        .expect("one of the two is manifested");
    assert!(
        e.state()
            .object(made)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(counters_on(&e, made, CounterKind::P1P1), 2);
    assert_eq!(counters_on(&e, made, CounterKind::Trample), 1);
    assert_eq!(pt(&e, made), (4, 4));
}

/// "Whenever a creature you control deals combat damage to a player, turn
/// that creature face up or put a +1/+1 counter on it." A creature that is
/// face up already can only take the counter.
#[test]
fn the_staff_room_puts_a_counter_on_a_face_up_creature() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[bears], &[], &[card()], &[]);
    let mine = kit::obj(&e, P0, bears);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e, P0, card());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let right = choose_cast_kind(&e, CastModeKind::Face(1));
        e.apply(P0, PlayerAction::ChooseMode(right)).unwrap();
    }
    kit::settle(&mut e);
    strike(&mut e, &[mine]);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 18);
    assert_eq!(pt(&e, mine), (3, 3));
}

/// Attacks with these creatures. Nothing can block, so no block is asked for.
#[track_caller]
fn strike(e: &mut Engine<RegistryLookup>, attackers: &[ObjectId]) {
    let able = kit::attackers_offered(e);
    assert!(attackers.iter().all(|a| able.contains(a)));
    let attackers = attackers
        .iter()
        .map(|a| (*a, Defender::Player(P1)))
        .collect();
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
}
