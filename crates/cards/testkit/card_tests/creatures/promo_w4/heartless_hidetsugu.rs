//! `cards/creatures/promo_w4/heartless_hidetsugu.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn heartless_hidetsugu() -> CardIndex {
    card_index("b68e965a-96f4-447a-99be-35dbd27846e9")
}

/// Heartless Hidetsugu ({3}{R}{R} 4/3 Legendary Ogre Shaman):
/// "{T}: Heartless Hidetsugu deals damage to each player equal to half that
/// player's life total, rounded down."
#[test]
fn heartless_hidetsugu_deals_half_each_players_life_rounded_down() {
    let mut e = Duel::new(SEED, forest())
        .battlefield(0, &[heartless_hidetsugu()])
        .life(0, 20)
        .life(1, 15)
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, lk::P0);

    let hidetsugu = lk::obj(&e, lk::P0, heartless_hidetsugu());
    assert_eq!(pt(&e, hidetsugu), (4, 3));

    lk::use_ability(&mut e, lk::P0, heartless_hidetsugu(), 0, &[], &[]);
    assert!(lk::tapped(&e, hidetsugu));
    assert_eq!(lk::life(&e, lk::P0), 10, "20 - floor(20/2) = 10");
    assert_eq!(lk::life(&e, lk::P1), 8, "15 - floor(15/2) = 8");
}
