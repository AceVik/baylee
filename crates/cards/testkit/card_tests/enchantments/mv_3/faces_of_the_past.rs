//! Faces of the Past: a dead creature's kind taps, or untaps, together.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("c8cd2b52-6d32-413f-9b26-2f9d436dbeae")
}

/// "Tap all untapped creatures that share a creature type with it or untap all
/// tapped creatures that share a creature type with it": on both sides, and
/// nobody of another kind.
#[test]
fn a_dead_goblin_taps_every_goblin() {
    let (raiders, brigade) = (index::MONS_S_GOBLIN_RAIDERS, index::GOBLIN_BALLOON_BRIGADE);
    let own = [card(), raiders, brigade, index::HILL_GIANT];
    let mut e = kit::game_now(SEED, &own, &[brigade], &[], &[]);
    let dying = kit::obj(&e, P0, raiders);
    let kin = [kit::obj(&e, P0, brigade), kit::obj(&e, P1, brigade)];
    let giant = kit::obj(&e, P0, index::HILL_GIANT);
    bury(&mut e, &[dying]);
    kit::pass_once(&mut e);
    kit::resolve_with(&mut e, &[]);
    assert!(
        kin.iter().all(|&goblin| kit::tapped(&e, goblin)),
        "the first way"
    );
    assert!(!kit::tapped(&e, giant));
}
