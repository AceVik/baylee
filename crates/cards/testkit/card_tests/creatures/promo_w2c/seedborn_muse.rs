//! `cards/creatures/lgn/seedborn_muse.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn seedborn_muse() -> CardIndex {
    card_index("463865bc-087e-477b-9e86-84e77f1ad931")
}

/// Seedborn Muse ({3}{G}{G} 2/4 Spirit):
/// "Untap all permanents you control during each other player's untap step."
#[test]
fn seedborn_muse_untaps_all_your_permanents_during_opponents_untap() {
    let mut e = lk::game(
        SEED,
        &[seedborn_muse(), forest(), sol_ring(), grizzly_bears()],
        &[],
        &[],
        &[],
    );
    let muse = lk::obj(&e, lk::P0, seedborn_muse());
    let p0_forest = lk::obj(&e, lk::P0, forest());
    let p0_ring = lk::obj(&e, lk::P0, sol_ring());
    let p0_bears = lk::obj(&e, lk::P0, grizzly_bears());
    assert_eq!(pt(&e, muse), (2, 4));

    tap_all_mana(&mut e, lk::P0);
    assert!(lk::tapped(&e, p0_forest));
    assert!(lk::tapped(&e, p0_ring));

    let _ = lk::attack(&mut e, &[p0_bears]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert!(lk::tapped(&e, p0_bears));

    reach_their_main_phase(&mut e, lk::P1);
    assert!(!lk::tapped(&e, p0_forest));
    assert!(!lk::tapped(&e, p0_ring));
    assert!(!lk::tapped(&e, p0_bears));
}
