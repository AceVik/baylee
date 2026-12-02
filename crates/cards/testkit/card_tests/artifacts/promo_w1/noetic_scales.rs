#[allow(clippy::wildcard_imports)]
use super::*;

fn noetic_scales() -> CardIndex {
    card_index("aebddadd-f05b-4ad5-bda4-603a134f68dc")
}

#[test]
fn noetic_scales_bounces_each_active_players_creatures_exceeding_hand_size() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[noetic_scales(), gray_ogre(), earth_elemental()])
        .hand(0, &[plains(), island()])
        .battlefield(1, &[gray_ogre(), earth_elemental()])
        .hand(1, &[plains(), island()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // On P1's upkeep, P1 has 2 cards in hand -> Earth Elemental (power 4 > 2) bounces,
    // while Gray Ogre (power 2 <= 2) stays on the battlefield.
    reach_their_main_phase(&mut engine, p1);
    assert!(on_battlefield(&engine, p1, gray_ogre()).is_some());
    assert!(on_battlefield(&engine, p1, earth_elemental()).is_none());
    assert!(in_hand(&engine, p1, earth_elemental()).is_some());

    // On P0's own next upkeep, P0 has 2 cards in hand -> same power > 2 rule applies to P0.
    assert!(walk_to_own_main(&mut engine, p0));
    assert!(on_battlefield(&engine, p0, gray_ogre()).is_some());
    assert!(on_battlefield(&engine, p0, earth_elemental()).is_none());
    assert!(in_hand(&engine, p0, earth_elemental()).is_some());
}
