//! Volrath's Laboratory: a 2/2 of the chosen color and type each time.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("f2a6e26c-6bd6-4fca-ba9f-d52d01fc03ef")
}

/// "{5}, {T}: Create a 2/2 creature token of the chosen color and type."
#[test]
fn a_two_two_of_the_chosen_color_and_type() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 5)]);
    cast_with_floating(&mut e, P0, card());
    kit::choose_color_and_type(
        &mut e,
        ManaColor::Black,
        baylee_core::generated::subtypes::creature::GOBLIN,
    );
    kit::settle(&mut e);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 5)]);
    kit::use_ability(&mut e, P0, card(), 0, &[], &[]);
    let [token] = tokens_of(&e, P0)[..] else {
        panic!("one token: {:?}", tokens_of(&e, P0));
    };
    let seen = e.state().object(token).unwrap().characteristics();
    assert_eq!((seen.power, seen.toughness), (Some(2), Some(2)));
    assert!(
        seen.subtypes
            .contains(baylee_core::generated::subtypes::creature::GOBLIN)
    );
    assert_eq!(
        seen.colors,
        baylee_core::color::ColorSet::from_slice(&[Color::Black])
    );
}
