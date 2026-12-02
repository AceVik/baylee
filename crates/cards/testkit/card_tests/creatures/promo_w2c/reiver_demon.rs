//! `cards/creatures/mrd/reiver_demon.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn reiver_demon() -> CardIndex {
    card_index("7dcb95a9-c114-4333-8b45-4380f92d9695")
}

/// Reiver Demon ({4}{B}{B}{B}{B} 6/6 Demon):
/// "Flying"
/// "When this creature enters, if you cast it from your hand, destroy all
/// nonartifact, nonblack creatures. They can't be regenerated."
#[test]
fn reiver_demon_cast_from_hand_destroys_only_nonartifact_nonblack_creatures() {
    let mut e = lk::game(
        SEED,
        &[grizzly_bears(), scathe_zombies()],
        &[grizzly_bears(), scathe_zombies(), index::DRAGON_ENGINE],
        &[reiver_demon()],
        &[],
    );
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Black, 4), (ManaColor::Colorless, 4)],
    );
    cast_with_floating(&mut e, lk::P0, reiver_demon());
    lk::settle(&mut e);

    let demon = lk::obj(&e, lk::P0, reiver_demon());
    assert_eq!(pt(&e, demon), (6, 6));
    assert!(keywords(&e, demon).contains(KeywordSet::FLYING));

    assert!(in_graveyard(&e, lk::P0, grizzly_bears()).is_some());
    assert!(in_graveyard(&e, lk::P1, grizzly_bears()).is_some());
    assert!(on_battlefield(&e, lk::P0, scathe_zombies()).is_some());
    assert!(on_battlefield(&e, lk::P1, scathe_zombies()).is_some());
    assert!(on_battlefield(&e, lk::P1, index::DRAGON_ENGINE).is_some());
}

#[test]
fn reiver_demon_not_cast_from_hand_skips_board_wipe() {
    let mut e = lk::game(
        SEED,
        &[grizzly_bears()],
        &[savannah_lions()],
        &[reiver_demon(), index::ZOMBIFY],
        &[],
    );
    let demon_gy = hand_to_graveyard(&mut e, lk::P0, reiver_demon());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Black, 1), (ManaColor::Colorless, 3)],
    );
    lk::cast_at(&mut e, lk::P0, index::ZOMBIFY, &[demon_gy], &[]);

    assert!(on_battlefield(&e, lk::P0, reiver_demon()).is_some());
    assert!(on_battlefield(&e, lk::P0, grizzly_bears()).is_some());
    assert!(on_battlefield(&e, lk::P1, savannah_lions()).is_some());
}
