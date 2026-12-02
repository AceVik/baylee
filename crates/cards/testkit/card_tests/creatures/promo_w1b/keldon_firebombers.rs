//! `crates/cards/sets/2000/src/pcy/keldon_firebombers.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn keldon_firebombers() -> CardIndex {
    card_index("d5e02fa5-827e-414b-acb5-932de4bb3ee3")
}

/// Drives Keldon Firebombers' ETB trigger to completion, answering each
/// player's "choose up to three lands to keep" prompt with the first `min`
/// offered lands.
fn resolve_firebombers(e: &mut Engine<RegistryLookup>) {
    for _ in 0..40 {
        if at_rest(e, lk::P0) {
            return;
        }
        match e.pending().clone() {
            Pending::Priority { player, .. } => {
                e.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseCards {
                player,
                options,
                min,
                max,
                ..
            } => {
                assert_eq!(min, max, "player keeps exact clamped count of lands");
                let keep: Vec<ObjectId> = options.into_iter().take(usize::from(min)).collect();
                e.apply(player, PlayerAction::ChooseObjects { objects: keep })
                    .unwrap();
            }
            other => panic!("unexpected pending during Keldon Firebombers ETB: {other:?}"),
        }
    }
    panic!("Keldon Firebombers ETB never settled");
}

/// Keldon Firebombers ({3}{R}{R} 3/3 Human Soldier):
/// "When this creature enters, each player sacrifices all lands they control
/// except for three."
#[test]
fn keldon_firebombers_trims_each_player_to_three_lands_and_spares_fewer() {
    // P0 has 5 Forests -> keeps 3, sacrifices 2.
    // P1 has 4 Islands -> keeps 3, sacrifices 1.
    let mut e = lk::game(
        SEED,
        &[forest(), forest(), forest(), forest(), forest()],
        &[island(), island(), island(), island()],
        &[keldon_firebombers()],
        &[],
    );
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 2), (ManaColor::Colorless, 3)],
    );
    cast_with_floating(&mut e, lk::P0, keldon_firebombers());
    resolve_firebombers(&mut e);

    assert!(on_battlefield(&e, lk::P0, keldon_firebombers()).is_some());
    assert_eq!(mine(&e, lk::P0, forest(), Zone::Battlefield).len(), 3);
    assert_eq!(mine(&e, lk::P0, forest(), Zone::Graveyard).len(), 2);
    assert_eq!(mine(&e, lk::P1, island(), Zone::Battlefield).len(), 3);
    assert_eq!(mine(&e, lk::P1, island(), Zone::Graveyard).len(), 1);

    // A player with fewer than three lands (P1 with 2 Islands) sacrifices none.
    let mut e_few = lk::game(
        SEED,
        &[forest(), forest(), forest(), forest()],
        &[island(), island()],
        &[keldon_firebombers()],
        &[],
    );
    lk::float(
        &mut e_few,
        lk::P0,
        &[(ManaColor::Red, 2), (ManaColor::Colorless, 3)],
    );
    cast_with_floating(&mut e_few, lk::P0, keldon_firebombers());
    resolve_firebombers(&mut e_few);

    assert_eq!(mine(&e_few, lk::P0, forest(), Zone::Battlefield).len(), 3);
    assert_eq!(mine(&e_few, lk::P0, forest(), Zone::Graveyard).len(), 1);
    assert_eq!(mine(&e_few, lk::P1, island(), Zone::Battlefield).len(), 2);
    assert_eq!(mine(&e_few, lk::P1, island(), Zone::Graveyard).len(), 0);
}
