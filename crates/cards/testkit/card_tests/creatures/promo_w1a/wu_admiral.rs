//! `cards/creatures/promo_w1a/wu_admiral.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn wu_admiral() -> CardIndex {
    card_index("578c5b92-9f7e-4645-9624-f2c1a16b6aaf")
}

/// Wu Admiral ({4}{U} 3/3 Human Soldier):
/// "This creature gets +1/+1 as long as an opponent controls an Island."
#[test]
fn wu_admiral_gets_bonus_only_while_an_opponent_controls_an_island() {
    let mut e = lk::game(
        SEED,
        &[wu_admiral(), island()],
        &[forest()],
        &[vindicate()],
        &[island()],
    );
    let admiral = lk::obj(&e, lk::P0, wu_admiral());
    assert_eq!(
        pt(&e, admiral),
        (3, 3),
        "controller's own Island and opponent's Forest do not buff Wu Admiral"
    );

    // Opponent plays an Island -> Wu Admiral becomes 4/4.
    reach_their_main_phase(&mut e, lk::P1);
    let their_island = play_land(&mut e, lk::P1, island());
    assert_eq!(pt(&e, admiral), (4, 4));

    // Destroying the opponent's Island returns Wu Admiral to 3/3.
    reach_their_main_phase(&mut e, lk::P0);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 2), (ManaColor::Black, 1)],
    );
    lk::cast_at(&mut e, lk::P0, vindicate(), &[their_island], &[]);
    assert_eq!(pt(&e, admiral), (3, 3));
}
