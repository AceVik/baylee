//! `cards/creatures/promo_w1a/robber_fly.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn robber_fly() -> CardIndex {
    card_index("0d44d4f3-9713-4d18-a985-9e7ff0df85d3")
}

/// Robber Fly ({2}{R} 1/1 Insect, Flying):
/// "Whenever this creature becomes blocked, defending player discards all the
/// cards in their hand, then draws that many cards."
#[test]
fn robber_fly_wheels_defending_players_hand_when_blocked() {
    let mut e = lk::game(
        SEED,
        &[robber_fly()],
        &[air_elemental()],
        &[mountain()],
        &[mountain(), island(), swamp()],
    );
    let fly = lk::obj(&e, lk::P0, robber_fly());
    let elemental = lk::obj(&e, lk::P1, air_elemental());
    assert!(keywords(&e, fly).contains(KeywordSet::FLYING));
    let p1_lib_before = library_size(&e, lk::P1);

    let _ = lk::attack(&mut e, &[fly]);
    lk::block(&mut e, &[(elemental, fly)]);
    lk::settle(&mut e);

    // P1 discarded all 3 original cards and drew 3 fresh filler Forests.
    assert!(in_graveyard(&e, lk::P1, mountain()).is_some());
    assert!(in_graveyard(&e, lk::P1, island()).is_some());
    assert!(in_graveyard(&e, lk::P1, swamp()).is_some());
    assert_eq!(hand_size(&e, lk::P1), 3);
    assert_eq!(library_size(&e, lk::P1), p1_lib_before - 3);
    assert!(in_hand(&e, lk::P1, forest()).is_some());

    // Attacking controller's hand is untouched.
    assert!(in_hand(&e, lk::P0, mountain()).is_some());
}

#[test]
fn robber_fly_does_not_trigger_when_unblocked() {
    let mut e = lk::game(SEED, &[robber_fly()], &[], &[], &[mountain(), island()]);
    let fly = lk::obj(&e, lk::P0, robber_fly());
    let p1_lib_before = library_size(&e, lk::P1);

    let _ = lk::attack(&mut e, &[fly]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 19);
    assert!(in_hand(&e, lk::P1, mountain()).is_some());
    assert!(in_hand(&e, lk::P1, island()).is_some());
    assert_eq!(library_size(&e, lk::P1), p1_lib_before);
}
