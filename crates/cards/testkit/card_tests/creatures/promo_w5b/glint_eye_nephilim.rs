//! `crates/cards/sets/2006/src/gpt/glint_eye_nephilim.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn glint_eye_nephilim() -> CardIndex {
    card_index("d6b6d965-1401-4566-adb3-90b03218af8d")
}

/// Glint-Eye Nephilim ({U}{B}{R}{G} 2/2 Nephilim):
/// "Whenever this creature deals combat damage to a player, draw that many
/// cards."
/// "{1}, Discard a card: This creature gets +1/+1 until end of turn."
#[test]
fn glint_eye_nephilim_discards_to_pump_and_draws_equal_to_combat_damage() {
    let mut e = lk::game(SEED, &[glint_eye_nephilim()], &[], &[swamp()], &[]);
    let nephilim = lk::obj(&e, lk::P0, glint_eye_nephilim());
    let card = in_hand(&e, lk::P0, swamp()).unwrap();

    // Ability 1: {1}, Discard a card -> becomes 3/3 until end of turn.
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
    activate(&mut e, lk::P0, glint_eye_nephilim(), 1);
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(options, vec![card]);
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![card],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(hand_size(&e, lk::P0), 0);
    assert_eq!(pt(&e, nephilim), (3, 3));

    // Deals 3 combat damage to P1 -> draws 3 cards.
    lk::attack(&mut e, &[nephilim]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 17);
    assert_eq!(hand_size(&e, lk::P0), 3, "drew 3 cards for 3 combat damage");

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, nephilim), (2, 2));
}
