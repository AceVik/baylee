//! `cards/creatures/promo_w4/ghor_clan_savage.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn ghor_clan_savage() -> CardIndex {
    card_index("28f35fa1-befa-40b4-95ab-30bb53d339ab")
}

/// Ghor-Clan Savage ({3}{G}{G} 2/3 Centaur Berserker):
/// "Bloodthirst 3 (If an opponent was dealt damage this turn, this creature
/// enters with three +1/+1 counters on it.)"
#[test]
fn ghor_clan_savage_enters_with_three_counters_only_if_opponent_took_damage() {
    // No damage dealt to opponent: enters as a 2/3 with 0 counters.
    let mut e_calm = lk::game(SEED, &[], &[], &[ghor_clan_savage()], &[]);
    lk::float(
        &mut e_calm,
        lk::P0,
        &[(ManaColor::Colorless, 3), (ManaColor::Green, 2)],
    );
    cast_with_floating(&mut e_calm, lk::P0, ghor_clan_savage());
    lk::settle(&mut e_calm);
    let calm = lk::obj(&e_calm, lk::P0, ghor_clan_savage());
    assert_eq!(counters_on(&e_calm, calm, CounterKind::P1P1), 0);
    assert_eq!(pt(&e_calm, calm), (2, 3));

    // After dealing damage to opponent this turn: enters as a 5/6 with 3 +1/+1 counters.
    let mut e = lk::game(SEED, &[], &[], &[lightning_bolt(), ghor_clan_savage()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[], &[lk::P1]);
    assert_eq!(lk::life(&e, lk::P1), 17);

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 3), (ManaColor::Green, 2)],
    );
    cast_with_floating(&mut e, lk::P0, ghor_clan_savage());
    lk::settle(&mut e);
    let savage = lk::obj(&e, lk::P0, ghor_clan_savage());
    assert_eq!(counters_on(&e, savage, CounterKind::P1P1), 3);
    assert_eq!(pt(&e, savage), (5, 6));
}
