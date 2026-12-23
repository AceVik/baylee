//! Sanctuary Wall: it may stun its target, at its own expense.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("83856c3a-652e-4afc-9dc0-0072324ac36f")
}

/// Taps the opponent's Bears; the stun counters on them and on the Wall.
#[track_caller]
fn hold(stun: bool) -> (u16, u16) {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[card()], &[bears], &[], &[]);
    let (wall, theirs) = (kit::obj(&e, P0, card()), kit::obj(&e, P1, bears));
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::White, 1), (ManaColor::Colorless, 2)],
    );
    activate(&mut e, P0, card(), 0);
    kit::aim(&mut e, &[theirs], &[]);
    assert_eq!(kit::until_asked(&mut e), P0);
    assert!(kit::tapped(&e, theirs), "tapped either way");
    kit::yes_no(&mut e, stun);
    kit::settle(&mut e);
    (
        counters_on(&e, theirs, CounterKind::Stun),
        counters_on(&e, wall, CounterKind::Stun),
    )
}

/// "Tap target creature. You may put a stun counter on it. If you do, put a
/// stun counter on this creature."
#[test]
fn a_stun_counter_costs_a_stun_counter() {
    assert_eq!(hold(true), (1, 1));
    assert_eq!(hold(false), (0, 0));
}
