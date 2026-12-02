//! `crates/cards/sets/2006/src/dis/transguild_courier.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::color::{Color, ColorSet};
use baylee_core::generated::index;

fn transguild_courier() -> CardIndex {
    card_index("86f94f8e-f45e-42fc-8ad6-e9bdfaaa997d")
}

/// Transguild Courier ({4} 3/3 Artifact Creature — Golem):
/// "Transguild Courier is all colors."
#[test]
fn transguild_courier_is_all_five_colors_across_zones_and_gameplay() {
    let all_five = ColorSet::from_slice(&[
        Color::White,
        Color::Blue,
        Color::Black,
        Color::Red,
        Color::Green,
    ]);
    let mut e = lk::game(
        SEED,
        &[],
        &[index::WHITE_KNIGHT],
        &[transguild_courier()],
        &[],
    );
    let knight = lk::obj(&e, lk::P1, index::WHITE_KNIGHT);

    // All five colors in hand before being cast.
    let courier_in_hand = in_hand(&e, lk::P0, transguild_courier()).unwrap();
    assert_eq!(
        e.state()
            .object(courier_in_hand)
            .unwrap()
            .characteristics()
            .colors,
        all_five
    );

    // Cast for {4} -> all five colors on the battlefield.
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 4)]);
    lk::cast_at(&mut e, lk::P0, transguild_courier(), &[], &[]);
    let courier = lk::obj(&e, lk::P0, transguild_courier());
    assert_eq!(pt(&e, courier), (3, 3));
    assert_eq!(
        e.state().object(courier).unwrap().characteristics().colors,
        all_five
    );

    // Because Courier is black, it cannot block White Knight (protection from black).
    reach_their_main_phase(&mut e, lk::P1);
    let offer = lk::attack(&mut e, &[knight]);
    assert!(
        !lk::may_block(&offer, courier, knight),
        "all-colors Courier is black and cannot block protection from black"
    );
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    // Still all five colors in the graveyard.
    bury(&mut e, &[courier]);
    assert_eq!(
        e.state().object(courier).unwrap().characteristics().colors,
        all_five
    );
}
