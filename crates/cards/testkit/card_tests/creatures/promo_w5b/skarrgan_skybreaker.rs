//! `crates/cards/sets/2006/src/gpt/skarrgan_skybreaker.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn skarrgan_skybreaker() -> CardIndex {
    card_index("0a45d8d4-2a5e-4b5b-b430-fc2fd5fd82c0")
}

/// Skarrgan Skybreaker ({4}{R}{R}{G} 3/3 Giant Shaman):
/// "Bloodthirst 3."
/// "{1}, Sacrifice this creature: It deals damage equal to its power to any
/// target."
#[test]
fn skarrgan_skybreaker_bloodthirst_3_boosts_sacrifice_damage() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[index::LIGHTNING_BOLT, skarrgan_skybreaker()],
        &[],
    );

    // Bolt P1 (20 -> 17) -> Bloodthirst 3 enters Skybreaker as a 6/6.
    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Red, 3),
            (ManaColor::Green, 1),
            (ManaColor::Colorless, 5),
        ],
    );
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[], &[lk::P1]);
    lk::cast_at(&mut e, lk::P0, skarrgan_skybreaker(), &[], &[]);
    let breaker = lk::obj(&e, lk::P0, skarrgan_skybreaker());
    assert_eq!(pt(&e, breaker), (6, 6));

    // {1}, Sacrifice Skybreaker -> deals 6 damage to P1 using LKI power (17 -> 11).
    lk::use_ability(&mut e, lk::P0, skarrgan_skybreaker(), 0, &[], &[lk::P1]);
    assert_eq!(lk::zone_of(&e, breaker), Zone::Graveyard);
    assert_eq!(lk::life(&e, lk::P1), 11);
}
