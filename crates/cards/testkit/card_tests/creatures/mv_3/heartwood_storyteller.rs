//! Heartwood Storyteller, played: the caster's opponents, each of them asked.

use super::*;
use baylee_card_testkit::card_tests::{legends_kit as kit, seats_kit as seats};
use baylee_core::generated::index;
use kit::{P0, P1};
use seats::P2;

fn card() -> CardIndex {
    card_index("82e6da87-f8a4-4897-bf0f-c0f2cd06b8b1")
}

#[test]
fn the_casters_opponents_may_draw() {
    let hand = [index::DIVINATION, index::GRIZZLY_BEARS];
    let mut e = seats::table(SEED, &[(&[card()], &[]), (&[], &hand), (&[], &[])]);
    seats::main_of(&mut e, P1);
    let before = seats::hands(&e);
    kit::float(&mut e, P1, &[(ManaColor::Green, 2)]);
    kit::cast_at(&mut e, P1, index::GRIZZLY_BEARS, &[], &[]);
    assert_eq!(
        seats::hands(&e),
        [before[0], before[1] - 1, before[2]],
        "a creature spell"
    );
    kit::float(&mut e, P1, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut e, P1, index::DIVINATION);
    assert_eq!(kit::until_asked(&mut e), P2);
    seats::answer(&mut e, P2, true);
    assert_eq!(
        seats::hands(&e)[2],
        before[2],
        "nothing before the last answer"
    );
    seats::answer(&mut e, P0, false);
    assert_eq!(
        seats::hands(&e),
        [before[0], before[1] - 2, before[2] + 1],
        "before the spell itself"
    );
    kit::settle(&mut e);
    assert_eq!(seats::hands(&e), [before[0], before[1], before[2] + 1]);
}

#[test]
fn your_own_spell_feeds_your_opponents_and_not_you() {
    let mut e = seats::table(
        SEED,
        &[(&[card()], &[index::DIVINATION]), (&[], &[]), (&[], &[])],
    );
    let before = seats::hands(&e);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut e, P0, index::DIVINATION);
    assert_eq!(kit::until_asked(&mut e), P1);
    seats::answer(&mut e, P1, true);
    seats::answer(&mut e, P2, true);
    kit::settle(&mut e);
    assert_eq!(
        seats::hands(&e),
        [before[0] + 1, before[1] + 1, before[2] + 1]
    );
}
