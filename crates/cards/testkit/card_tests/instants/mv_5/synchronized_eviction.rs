//! `cards/instants/mv_5/synchronized_eviction.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

#[test]
fn two_elves_make_it_cheaper_and_the_target_goes_second() {
    let card = index::SYNCHRONIZED_EVICTION;
    let mut e = kit::game_now(
        SEED,
        &[index::LLANOWAR_ELVES, index::FYNDHORN_ELVES],
        &[index::HILL_GIANT],
        &[card],
        &[],
    );
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    kit::cast_at(&mut e, P0, card, &[giant], &[]);
    let library = e.state().zones.list(ZoneLocation::Library(P1));
    assert_eq!(library[library.len() - 2], giant);
}
