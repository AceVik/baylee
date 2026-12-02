//! `cards/creatures/promo_w6f/rattleblaze_scarecrow.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn rattleblaze_scarecrow() -> CardIndex {
    card_index("313130ab-13db-4d0a-b3f3-b60e060b303c")
}

fn scathe_zombies() -> CardIndex {
    card_index("e0fefaf0-da20-4d58-8db7-019dba16c780")
}

/// Rattleblaze Scarecrow ({6} 5/3 Artifact Creature — Scarecrow):
/// "This creature has persist as long as you control a black creature."
/// "This creature has haste as long as you control a red creature."
#[test]
fn rattleblaze_scarecrow_gains_haste_with_red_and_persist_with_black_creatures() {
    // With a red creature: enters with haste and can attack immediately.
    let mut e_red = lk::game(SEED, &[gray_ogre()], &[], &[rattleblaze_scarecrow()], &[]);
    lk::float(&mut e_red, lk::P0, &[(ManaColor::Colorless, 6)]);
    cast_with_floating(&mut e_red, lk::P0, rattleblaze_scarecrow());
    lk::settle(&mut e_red);
    let crow_red = lk::obj(&e_red, lk::P0, rattleblaze_scarecrow());
    assert_eq!(pt(&e_red, crow_red), (5, 3));
    assert!(keywords(&e_red, crow_red).contains(KeywordSet::HASTE));
    assert!(!keywords(&e_red, crow_red).contains(KeywordSet::PERSIST));
    let attackers = lk::attackers_offered(&mut e_red);
    assert!(attackers.contains(&crow_red));

    // Without a red or black creature: neither haste nor persist; stays dead on kill.
    let mut e_none = lk::game(
        SEED,
        &[grizzly_bears()],
        &[gray_ogre(), scathe_zombies()],
        &[rattleblaze_scarecrow()],
        &[],
    );
    lk::float(&mut e_none, lk::P0, &[(ManaColor::Colorless, 6)]);
    cast_with_floating(&mut e_none, lk::P0, rattleblaze_scarecrow());
    lk::settle(&mut e_none);
    let crow_none = lk::obj(&e_none, lk::P0, rattleblaze_scarecrow());
    assert!(!keywords(&e_none, crow_none).contains(KeywordSet::HASTE));
    assert!(!keywords(&e_none, crow_none).contains(KeywordSet::PERSIST));
    kill(&mut e_none, crow_none);
    assert!(on_battlefield(&e_none, lk::P0, rattleblaze_scarecrow()).is_none());
    assert!(in_graveyard(&e_none, lk::P0, rattleblaze_scarecrow()).is_some());

    // With a black creature: has persist and returns as a 4/2 with a -1/-1 counter.
    let mut e_black = lk::game(
        SEED,
        &[rattleblaze_scarecrow(), scathe_zombies()],
        &[],
        &[],
        &[],
    );
    let crow_black = lk::obj(&e_black, lk::P0, rattleblaze_scarecrow());
    assert!(keywords(&e_black, crow_black).contains(KeywordSet::PERSIST));
    assert!(!keywords(&e_black, crow_black).contains(KeywordSet::HASTE));
    kill(&mut e_black, crow_black);
    let back = lk::obj(&e_black, lk::P0, rattleblaze_scarecrow());
    assert_eq!(counters_on(&e_black, back, CounterKind::M1M1), 1);
    assert_eq!(pt(&e_black, back), (4, 2));
}
