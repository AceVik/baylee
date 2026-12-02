//! `crates/cards/sets/2000/src/pcy/fickle_efreet.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn fickle_efreet() -> CardIndex {
    card_index("e5cd1024-ec1a-4df9-8bc6-ad2f3f443d06")
}

/// Fickle Efreet ({3}{R} 5/2 Efreet):
/// "Whenever this creature attacks or blocks, flip a coin at end of combat.
/// If you lose the flip, an opponent gains control of this creature."
#[test]
fn fickle_efreet_flips_at_end_of_combat_when_attacking_and_hands_over_on_loss() {
    let mut saw_kept = false;
    let mut saw_lost = false;
    for seed in 1..64_u64 {
        let mut e = lk::game(seed, &[fickle_efreet()], &[], &[], &[]);
        let efreet = lk::obj(&e, lk::P0, fickle_efreet());
        let _ = lk::attack(&mut e, &[efreet]);
        lk::block(&mut e, &[]);
        lk::through_combat(&mut e);

        assert_eq!(lk::life(&e, lk::P1), 15, "unblocked 5/2 dealt 5 damage");
        if on_battlefield(&e, lk::P0, fickle_efreet()).is_some() {
            saw_kept = true;
        } else if on_battlefield(&e, lk::P1, fickle_efreet()).is_some() {
            saw_lost = true;
        } else {
            panic!("Fickle Efreet disappeared after combat");
        }
        if saw_kept && saw_lost {
            break;
        }
    }
    assert!(
        saw_kept,
        "winning the coin flip keeps control of Fickle Efreet"
    );
    assert!(
        saw_lost,
        "losing the coin flip gives an opponent control of Fickle Efreet"
    );
}

/// Blocking with Fickle Efreet also schedules the end-of-combat coin flip.
#[test]
fn fickle_efreet_flips_at_end_of_combat_when_blocking() {
    let mut saw_kept = false;
    let mut saw_lost = false;
    for seed in 1..64_u64 {
        let mut e = lk::game(
            seed,
            &[fickle_efreet()],
            &[index::MERFOLK_OF_THE_PEARL_TRIDENT],
            &[],
            &[],
        );
        let efreet = lk::obj(&e, lk::P0, fickle_efreet());
        let merfolk = lk::obj(&e, lk::P1, index::MERFOLK_OF_THE_PEARL_TRIDENT);

        reach_their_main_phase(&mut e, lk::P1);
        let _ = lk::attack(&mut e, &[merfolk]);
        lk::block(&mut e, &[(efreet, merfolk)]);
        lk::through_combat(&mut e);

        assert!(in_graveyard(&e, lk::P1, index::MERFOLK_OF_THE_PEARL_TRIDENT).is_some());
        if on_battlefield(&e, lk::P0, fickle_efreet()).is_some() {
            saw_kept = true;
        } else if on_battlefield(&e, lk::P1, fickle_efreet()).is_some() {
            saw_lost = true;
        } else {
            panic!("Fickle Efreet disappeared after surviving a block");
        }
        if saw_kept && saw_lost {
            break;
        }
    }
    assert!(saw_kept, "winning the block flip keeps control");
    assert!(saw_lost, "losing the block flip gives control to opponent");
}
