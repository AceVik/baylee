//! Stolen Uniform — {U} — Instant
//! The Equipment is worn for a turn and is off again when it goes home.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("17c0cf45-a031-40e8-a37f-eda98a8f785b")
}

/// "Choose target creature you control and target Equipment. Gain control of
/// that Equipment until end of turn. Attach it to the chosen creature. When you
/// lose control of that Equipment this turn, if it's attached to a creature you
/// control, unattach it."
#[test]
fn it_goes_home_without_your_creature() {
    let (bears, axe) = (index::GRIZZLY_BEARS, index::BONESPLITTER);
    let mut e = kit::game_now(SEED, &[bears], &[axe], &[card()], &[]);
    let (bears, axe) = (kit::obj(&e, P0, bears), kit::obj(&e, P1, axe));
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
    cast_with_floating(&mut e, P0, card());
    kit::aim(&mut e, &[bears], &[]);
    kit::aim(&mut e, &[axe], &[]);
    kit::settle(&mut e);
    let worn = |e: &Engine<RegistryLookup>| {
        let axe = e.state().object(axe).unwrap();
        (axe.controller, axe.attached_to)
    };
    assert_eq!(worn(&e), (P0, Some(bears)));
    assert_eq!(pt(&e, bears), (4, 2));

    pass_until(&mut e, |e| {
        e.state().turn.active == P1 && e.state().turn.phase == Phase::FirstMain && stack_is_empty(e)
    });
    assert_eq!(worn(&e), (P1, None));
    assert_eq!(pt(&e, bears), (2, 2));
}
