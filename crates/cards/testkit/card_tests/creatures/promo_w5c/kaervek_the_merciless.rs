//! `cards/sets/2006/src/tsp/kaervek_the_merciless.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn kaervek_the_merciless() -> CardIndex {
    card_index("c7b72d38-0aa0-4e17-9dd5-9276d7cb21ec")
}

#[test]
fn kaervek_deals_spell_mana_value_when_opponent_casts_a_spell() {
    let mut e = lk::game(
        SEED,
        &[kaervek_the_merciless()],
        &[grizzly_bears()],
        &[lightning_bolt()],
        &[serra_angel()],
    );
    let p1_bear = lk::obj(&e, lk::P1, grizzly_bears());

    // Casting our own spell does not trigger Kaervek.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[p1_bear], &[]);
    assert_eq!(lk::life(&e, lk::P1), 20);

    // Opponent casts Serra Angel (MV 5) -> Kaervek deals 5 damage to P1.
    reach_their_main_phase(&mut e, lk::P1);
    lk::float(&mut e, lk::P1, &[(ManaColor::White, 5)]);
    cast_with_floating(&mut e, lk::P1, serra_angel());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[], &[lk::P1]);
    lk::settle(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 15);
}
