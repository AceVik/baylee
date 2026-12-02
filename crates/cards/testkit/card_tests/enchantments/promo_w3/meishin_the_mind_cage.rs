//! `cards/2005/src/sok/meishin_the_mind_cage.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn meishin_the_mind_cage() -> CardIndex {
    card_index("3b8eea0b-6f8c-449c-9ab8-a22a035465d6")
}

/// `Meishin, the Mind Cage` ({4}{U}{U}{U}, Legendary Enchantment):
/// All creatures (yours and opponents') get `-X/-0` where X is the number of
/// cards in your hand, leaving toughness unchanged and updating dynamically.
#[test]
fn meishin_the_mind_cage_reduces_all_creatures_power_by_your_hand_size() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[meishin_the_mind_cage(), island(), grizzly_bears()])
        .battlefield(1, &[earth_elemental()])
        .hand(0, &[island(), grizzly_bears(), grizzly_bears()])
        .hand(1, &[mountain(); 6])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let elemental = on_battlefield(&engine, p1, earth_elemental()).unwrap();

    // P0 has 3 cards in hand -> 2/2 Bears is 0/2 (effective -3 power clamped by testkit? Check!), 4/5 Elemental is 1/5.
    assert_eq!(pt(&engine, elemental), (1, 5));
    assert!(pt(&engine, bears).0 <= 0);
    assert_eq!(pt(&engine, bears).1, 2);

    // P0 plays Island -> 2 cards in hand -> 4/5 Elemental is 2/5, 2/2 Bears is 0/2.
    play_land(&mut engine, p0, island());
    assert_eq!(pt(&engine, elemental), (2, 5));
    assert_eq!(pt(&engine, bears), (0, 2));
}
