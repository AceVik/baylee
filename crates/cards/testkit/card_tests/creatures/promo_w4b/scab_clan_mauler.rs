//! `crates/cards/sets/2005/src/psal/scab_clan_mauler.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn scab_clan_mauler() -> CardIndex {
    card_index("db0b6e35-d7f2-435a-87d7-9e8c36426f4d")
}

/// Scab-Clan Mauler ({R}{G} 1/1 Human Berserker):
/// "Bloodthirst 2 (If an opponent was dealt damage this turn, this creature
/// enters with two +1/+1 counters on it.)"
/// "Trample"
#[test]
fn scab_clan_mauler_enters_as_1_1_without_bloodthirst() {
    let mut e = lk::game(SEED, &[], &[], &[scab_clan_mauler()], &[]);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 1), (ManaColor::Green, 1)],
    );
    lk::cast_at(&mut e, lk::P0, scab_clan_mauler(), &[], &[]);

    let mauler = lk::obj(&e, lk::P0, scab_clan_mauler());
    assert_eq!(counters_on(&e, mauler, CounterKind::P1P1), 0);
    assert_eq!(pt(&e, mauler), (1, 1));
}

#[test]
fn scab_clan_mauler_bloodthirst_2_and_trample_after_damaging_opponent() {
    let mut e = lk::game(
        SEED,
        &[],
        &[index::MERFOLK_OF_THE_PEARL_TRIDENT],
        &[index::LIGHTNING_BOLT, scab_clan_mauler()],
        &[],
    );
    let merfolk = lk::obj(&e, lk::P1, index::MERFOLK_OF_THE_PEARL_TRIDENT);

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 2), (ManaColor::Green, 1)],
    );
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[], &[lk::P1]);
    assert_eq!(lk::life(&e, lk::P1), 17);

    lk::cast_at(&mut e, lk::P0, scab_clan_mauler(), &[], &[]);
    let mauler = lk::obj(&e, lk::P0, scab_clan_mauler());
    assert_eq!(counters_on(&e, mauler, CounterKind::P1P1), 2);
    assert_eq!(pt(&e, mauler), (3, 3));

    // Next turn, 3/3 Trample blocked by 1/1 Merfolk deals 2 excess damage to P1 (17 -> 15).
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let offer = lk::attack(&mut e, &[mauler]);
    assert!(lk::may_block(&offer, merfolk, mauler));
    lk::block(&mut e, &[(merfolk, mauler)]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, merfolk), Zone::Graveyard);
    assert_eq!(lk::life(&e, lk::P1), 15);
}
