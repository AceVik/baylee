//! Behavioral tests for Bosk Banneret.

#[allow(clippy::wildcard_imports)]
use super::*;

fn bosk_banneret() -> CardIndex {
    card_index("b84dedfd-4020-444f-ac5a-54c65c0d0378")
}

fn hag_hedge_mage() -> CardIndex {
    card_index("364e8bd6-52e5-4397-8d2a-10c4706e5a45")
}

#[test]
fn bosk_banneret_reduces_treefolk_and_shaman_spells_only() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[bosk_banneret(), forest(), mountain()])
        .hand(0, &[hag_hedge_mage(), gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    tap_all_mana(&mut engine, p0);
    let shaman = in_hand(&engine, p0, hag_hedge_mage()).expect("shaman in hand");
    let ogre = in_hand(&engine, p0, gray_ogre()).expect("ogre in hand");
    let legal = priority_offer(&engine);

    // {2}{B/G} Hag Shaman costs {1}{B/G}; {2}{R} Ogre still costs {2}{R}.
    assert!(legal.castable.contains(&shaman));
    assert!(!legal.castable.contains(&ogre));

    cast_with_floating(&mut engine, p0, hag_hedge_mage());
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, hag_hedge_mage()).is_some());
}

#[test]
fn bosk_banneret_reduces_treefolk_cost_by_one() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[bosk_banneret(), forest()])
        .hand(0, &[bosk_banneret()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    tap_all_mana(&mut engine, p0);
    let second = in_hand(&engine, p0, bosk_banneret()).expect("second treefolk in hand");
    assert!(priority_offer(&engine).castable.contains(&second));
    cast_with_floating(&mut engine, p0, bosk_banneret());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(all_on_battlefield(&engine, p0, bosk_banneret()).len(), 2);
}
