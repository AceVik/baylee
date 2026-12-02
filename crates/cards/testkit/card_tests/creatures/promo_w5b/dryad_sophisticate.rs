//! `crates/cards/sets/2006/src/gpt/dryad_sophisticate.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn dryad_sophisticate() -> CardIndex {
    card_index("7cf59255-0ad7-4ca8-bc95-f3a8cc2643d5")
}

/// Dryad Sophisticate ({1}{G} 2/1 Dryad):
/// "Nonbasic landwalk (This creature can't be blocked as long as defending
/// player controls a nonbasic land.)"
#[test]
fn dryad_sophisticate_is_unblockable_only_when_defender_controls_nonbasic_land() {
    // Only basic Forest -> Grizzly Bears CAN block.
    let mut e_basic = lk::game(
        SEED,
        &[dryad_sophisticate()],
        &[forest(), index::GRIZZLY_BEARS],
        &[],
        &[],
    );
    let dryad1 = lk::obj(&e_basic, lk::P0, dryad_sophisticate());
    let bears1 = lk::obj(&e_basic, lk::P1, index::GRIZZLY_BEARS);
    let offer1 = lk::attack(&mut e_basic, &[dryad1]);
    assert!(
        lk::may_block(&offer1, bears1, dryad1),
        "basic land does not enable nonbasic landwalk"
    );

    // Nonbasic land Tolaria West -> Grizzly Bears CANNOT block.
    let mut e_nonbasic = lk::game(
        SEED + 1,
        &[dryad_sophisticate()],
        &[index::TOLARIA_WEST, index::GRIZZLY_BEARS],
        &[],
        &[],
    );
    let dryad2 = lk::obj(&e_nonbasic, lk::P0, dryad_sophisticate());
    let bears2 = lk::obj(&e_nonbasic, lk::P1, index::GRIZZLY_BEARS);
    let offer2 = lk::attack(&mut e_nonbasic, &[dryad2]);
    assert!(
        !lk::may_block(&offer2, bears2, dryad2),
        "nonbasic land enables nonbasic landwalk"
    );
    lk::block(&mut e_nonbasic, &[]);
    lk::through_combat(&mut e_nonbasic);
    assert_eq!(lk::life(&e_nonbasic, lk::P1), 18);
}
