//! `cards/instants/mv_2/punishing_fire.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "1890ef1b-38e5-432d-b040-f33cea7814e7"
fn punishing_fire() -> CardIndex {
    card_index("1890ef1b-38e5-432d-b040-f33cea7814e7")
}

/// Punishing Fire (`{1}{R}`): deals 2 damage to any target; from the graveyard,
/// does not trigger on your own life gain, but triggers when an opponent gains
/// life and returns to your hand if you pay `{R}`.
#[test]
fn punishing_fire_deals_two_and_returns_from_gy_when_opponent_gains_life() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[punishing_fire(), index::HEALING_SALVE],
        &[index::HEALING_SALVE],
    );

    // Cast Punishing Fire at P1 (20 -> 18) -> goes to P0's graveyard.
    lk::float(&mut engine, P0, &[(ManaColor::Red, 2)]);
    lk::cast_at(&mut engine, P0, punishing_fire(), &[], &[P1]);
    assert_eq!(lk::life(&engine, P1), 18);
    assert!(in_graveyard(&engine, P0, punishing_fire()).is_some());

    // P0 gaining life does NOT trigger Punishing Fire.
    lk::float(&mut engine, P0, &[(ManaColor::White, 1)]);
    lk::cast_modal(&mut engine, P0, index::HEALING_SALVE, 0, 0, &[], &[P0]);
    assert_eq!(lk::life(&engine, P0), 23);
    assert!(in_graveyard(&engine, P0, punishing_fire()).is_some());

    // P1 gaining life triggers Punishing Fire -> paying {R} returns it to hand.
    reach_their_main_phase(&mut engine, P1);
    lk::float(&mut engine, P1, &[(ManaColor::White, 1)]);
    lk::announce(&mut engine, P1, index::HEALING_SALVE, 0, 0, &[], &[P1]);
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::PayMana { .. },
                ..
            }
        )
    });
    lk::float(&mut engine, P0, &[(ManaColor::Red, 1)]);
    lk::yes_no(&mut engine, true);
    lk::settle(&mut engine);

    assert_eq!(lk::life(&engine, P1), 21);
    assert_eq!(
        lk::pool_total(&engine, P0),
        0,
        "paid {{R}} for return trigger"
    );
    assert!(
        in_hand(&engine, P0, punishing_fire()).is_some(),
        "Punishing Fire returned from graveyard to P0's hand"
    );
}
