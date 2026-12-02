//! `crates/cards/sets/2006/src/gpt/daggerclaw_imp.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn daggerclaw_imp() -> CardIndex {
    card_index("689c5a47-24ec-4cbf-bc93-ebb492732cad")
}

/// Daggerclaw Imp ({2}{B} 3/1 Imp):
/// "Flying. This creature can't block."
#[test]
fn daggerclaw_imp_flies_when_attacking_and_cannot_block() {
    let mut e = lk::game(SEED, &[daggerclaw_imp()], &[index::GRIZZLY_BEARS], &[], &[]);
    let imp = lk::obj(&e, lk::P0, daggerclaw_imp());
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);

    // Attacks with Flying over ground Grizzly Bears.
    let offer = lk::attack(&mut e, &[imp]);
    assert!(!lk::may_block(&offer, bears, imp));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 17);

    // Next turn: cannot block attacking Grizzly Bears.
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    reach_their_main_phase(&mut e, lk::P1);
    let offer = lk::attack(&mut e, &[bears]);
    assert!(!lk::may_block(&offer, imp, bears), "Imp cannot block");
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
}
