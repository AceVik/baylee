//! `cards/instants/promo_w1b/hanabi_blast.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn hanabi_blast() -> CardIndex {
    card_index("8e47b355-98fe-452a-a81e-b901c1f2cb6f")
}

#[test]
fn hanabi_blast_deals_two_to_player_returns_to_hand_then_discards_random() {
    // Only Hanabi Blast in hand: it returns to hand and is then discarded as the sole card.
    let mut engine = lk::game(SEED, &[], &[], &[hanabi_blast()], &[]);

    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 3)]);
    lk::cast_at(&mut engine, lk::P0, hanabi_blast(), &[], &[lk::P1]);

    assert_eq!(lk::life(&engine, lk::P1), 18);
    assert!(in_hand(&engine, lk::P0, hanabi_blast()).is_none());
    assert!(in_graveyard(&engine, lk::P0, hanabi_blast()).is_some());

    // With another card in hand, exactly 1 remains in hand and 1 is discarded to graveyard.
    let mut engine = lk::game(
        SEED,
        &[],
        &[grizzly_bears()],
        &[hanabi_blast(), forest()],
        &[],
    );
    let bears = lk::obj(&engine, lk::P1, grizzly_bears());

    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 3)]);
    lk::cast_at(&mut engine, lk::P0, hanabi_blast(), &[bears], &[]);

    assert!(in_graveyard(&engine, lk::P1, grizzly_bears()).is_some());
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(lk::P0)).len(),
        1
    );
    assert_eq!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Graveyard(lk::P0))
            .len(),
        1
    );
}
