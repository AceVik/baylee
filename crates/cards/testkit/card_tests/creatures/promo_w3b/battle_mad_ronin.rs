//! `crates/cards/sets/2004/src/chk/battle_mad_ronin.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn battle_mad_ronin() -> CardIndex {
    card_index("39a7c52d-0b89-47c1-a376-5004c94c2e0f")
}

/// Battle-Mad Ronin ({1}{R} 1/1 Human Samurai):
/// "Bushido 2 (Whenever this creature blocks or becomes blocked, it gets +2/+2
/// until end of turn.)" and "This creature attacks each combat if able."
#[test]
fn battle_mad_ronin_must_attack_and_gets_bushido_two_when_blocked() {
    let mut e = lk::game(
        SEED,
        &[battle_mad_ronin()],
        &[index::GRIZZLY_BEARS],
        &[],
        &[],
    );
    let ronin = lk::obj(&e, lk::P0, battle_mad_ronin());
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);
    assert_eq!(pt(&e, ronin), (1, 1));

    // Must attack each combat if able: declaring zero attackers is rejected.
    let _ = lk::attackers_offered(&mut e);
    assert!(
        e.apply(
            lk::P0,
            PlayerAction::DeclareAttackers { attackers: vec![] },
        )
        .is_err(),
        "Battle-Mad Ronin must attack each combat if able"
    );

    let _ = lk::declare(&mut e, &[ronin]);
    lk::block(&mut e, &[(bears, ronin)]);
    lk::settle(&mut e);
    assert_eq!(pt(&e, ronin), (3, 3), "Bushido 2 pumps 1/1 to 3/3 when blocked");

    lk::through_combat(&mut e);
    assert!(in_graveyard(&e, lk::P1, index::GRIZZLY_BEARS).is_some());
    assert!(on_battlefield(&e, lk::P0, battle_mad_ronin()).is_some());

    // Bushido pump expires at end of turn.
    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, ronin), (1, 1));
}
