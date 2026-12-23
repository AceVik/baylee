//! Crush Underfoot: a Giant chosen on resolution deals damage equal to its
//! power.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("81686da0-85fc-4938-962b-24443de3ada1")
}

/// "Choose a Giant creature you control. It deals damage equal to its power to
/// target creature."
#[test]
fn a_giant_of_yours_hits_the_target() {
    let (giant, bears, angel) = (index::HILL_GIANT, index::GRIZZLY_BEARS, index::SERRA_ANGEL);
    let mut e = kit::game_now(
        SEED,
        &[giant, giant, bears],
        &[angel, giant],
        &[card()],
        &[],
    );
    let mine = all_on_battlefield(&e, P0, giant);
    let target = kit::obj(&e, P1, angel);
    kit::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    kit::announce(&mut e, P0, card(), 0, 0, &[target], &[]);
    let (asked, options) = kit::card_choice(&mut e);
    assert_eq!((asked, options), (P0, mine.clone()), "Giants you control");
    kit::choose(&mut e, &mine[..1]);
    kit::settle(&mut e);
    assert_eq!(kit::damage_on(&e, target), 3);
    assert_eq!(kit::damage_on(&e, mine[0]), 0, "nothing hits back");
}

#[test]
fn without_a_giant_nothing_happens() {
    let (bears, angel) = (index::GRIZZLY_BEARS, index::SERRA_ANGEL);
    let mut e = kit::game_now(SEED, &[bears], &[angel], &[card()], &[]);
    let target = kit::obj(&e, P1, angel);
    kit::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    kit::cast_at(&mut e, P0, card(), &[target], &[]);
    assert_eq!(kit::damage_on(&e, target), 0);
}
