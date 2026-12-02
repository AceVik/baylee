//! `dis/dread_slag.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn dread_slag() -> CardIndex {
    card_index("4fd87eb8-624b-48f4-b6f0-ee2e09f91387")
}

/// 9/9 Trample; gets -4/-4 for each card in your hand (2 cards -> 1/1, 1 -> 5/5, 0 -> 9/9).
#[test]
fn dread_slag_shrinks_by_four_per_card_in_hand() {
    let mut e = lk::game(
        SEED,
        &[dread_slag()],
        &[],
        &[forest(), lightning_bolt()],
        &[],
    );
    let slag = lk::obj(&e, lk::P0, dread_slag());
    assert!(keywords(&e, slag).contains(KeywordSet::TRAMPLE));
    assert_eq!(pt(&e, slag), (1, 1));

    play_land(&mut e, lk::P0, forest());
    assert_eq!(pt(&e, slag), (5, 5));

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[], &[lk::P1]);
    assert_eq!(hand_size(&e, lk::P0), 0);
    assert_eq!(pt(&e, slag), (9, 9));
}
