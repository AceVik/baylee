//! `jasmine_boreal_of_the_seven.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// Mana for plain creature spells only, and plain creatures that no creature
/// with an ability may block.
#[test]
fn plain_creatures_slip_past_the_others() {
    let jasmine = card_index("138201c0-556d-4c76-b383-90fc9dad0fe0");
    let (bears, elves) = (index::GRIZZLY_BEARS, index::LLANOWAR_ELVES);
    let (angel, giant) = (index::SERRA_ANGEL, index::HILL_GIANT);
    let mut e = lk::game_now(
        SEED,
        &[jasmine, bears],
        &[angel, giant],
        &[bears, elves],
        &[],
    );
    activate(&mut e, P0, jasmine, 0);
    assert!(lk::castable(&e, P0, bears));
    assert!(!lk::castable(&e, P0, elves), "it has a mana ability");
    let (id, flying, plain) = (
        lk::obj(&e, P0, bears),
        lk::obj(&e, P1, angel),
        lk::obj(&e, P1, giant),
    );
    let offer = lk::attack(&mut e, &[id]);
    assert!(lk::may_block(&offer, plain, id));
    assert!(!lk::may_block(&offer, flying, id));
}
