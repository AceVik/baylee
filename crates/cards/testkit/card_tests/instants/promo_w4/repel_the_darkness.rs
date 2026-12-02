//! `cards/instants/mv_3/repel_the_darkness.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "47f5ea79-2bf2-4e17-9c6d-e1cbcd9d30d1"
fn repel_the_darkness() -> CardIndex {
    card_index("47f5ea79-2bf2-4e17-9c6d-e1cbcd9d30d1")
}

/// Repel the Darkness (`{2}{W}`): taps up to two target creatures and draws a
/// card.
#[test]
fn repel_the_darkness_taps_two_creatures_and_draws_a_card() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::GRIZZLY_BEARS, index::HILL_GIANT, index::SERRA_ANGEL],
        &[repel_the_darkness()],
        &[],
    );
    let bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);
    let angel = lk::obj(&engine, P1, index::SERRA_ANGEL);
    let lib_before = library_size(&engine, P0);

    lk::float(&mut engine, P0, &[(ManaColor::White, 3)]);
    lk::cast_at(&mut engine, P0, repel_the_darkness(), &[bears, giant], &[]);

    assert!(lk::tapped(&engine, bears));
    assert!(lk::tapped(&engine, giant));
    assert!(!lk::tapped(&engine, angel));
    assert_eq!(library_size(&engine, P0), lib_before - 1, "drew 1 card");
}
