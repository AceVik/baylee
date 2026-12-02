//! `dis/jagged_poppet.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn jagged_poppet() -> CardIndex {
    card_index("4beec1a6-a9c6-471f-b6fa-c754a42ad227")
}

/// Damage dealt to Jagged Poppet makes you discard that many cards; while Hellbent,
/// its combat damage to a player forces that player to discard that many cards.
#[test]
fn jagged_poppet_discards_on_damage_and_forces_opponent_discard_when_hellbent() {
    let mut e = lk::game(
        SEED,
        &[jagged_poppet()],
        &[],
        &[lightning_bolt(), forest(), plains(), island()],
        &[forest(), plains(), island(), mountain()],
    );
    let poppet = lk::obj(&e, lk::P0, jagged_poppet());

    // Bolt Poppet for 3 -> P0 discards all 3 remaining cards (reaching Hellbent).
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[poppet], &[]);
    assert_eq!(hand_size(&e, lk::P0), 0);

    // Attack unblocked for 3 combat damage while Hellbent -> P1 discards 3 of 4 cards.
    let _ = lk::attack(&mut e, &[poppet]);
    lk::block(&mut e, &[]);
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == lk::P1),
    );
    let Pending::ChooseCards { options, min, .. } = e.pending().clone() else {
        panic!("expected P1 keep choice");
    };
    assert_eq!(min, 1, "P1 keeps 1 of 4 cards after discarding 3");
    e.apply(
        lk::P1,
        PlayerAction::ChooseObjects {
            objects: vec![options[0]],
        },
    )
    .unwrap();
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 17);
    assert_eq!(hand_size(&e, lk::P1), 1);
}
