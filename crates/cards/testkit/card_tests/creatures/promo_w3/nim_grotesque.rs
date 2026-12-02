//! `cards/creatures/promo_w3/nim_grotesque.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn nim_grotesque() -> CardIndex {
    card_index("ed4d4084-739b-43ac-bd2b-a86d1ecd7bbd")
}

/// Nim Grotesque ({6}{B} 3/6 Zombie):
/// "This creature gets +1/+0 for each artifact you control."
#[test]
fn nim_grotesque_gets_plus_one_power_per_artifact_you_control() {
    let mut e = lk::game(
        SEED,
        &[nim_grotesque(), ornithopter(), sol_ring()],
        &[fellwar_stone()],
        &[lightning_bolt()],
        &[],
    );
    let nim = lk::obj(&e, lk::P0, nim_grotesque());
    let thopter = lk::obj(&e, lk::P0, ornithopter());

    // 2 own artifacts -> 3 + 2 = 5 power; opponent's artifact does not count.
    assert_eq!(pt(&e, nim), (5, 6));

    // Destroy one of our artifacts -> drops to 4/6.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[thopter], &[]);
    assert_eq!(lk::zone_of(&e, thopter), Zone::Graveyard);
    assert_eq!(pt(&e, nim), (4, 6));
}
