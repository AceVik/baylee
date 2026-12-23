//! Riptide Replicator: tokens of the chosen color and type, as big as its
//! charge.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("f526ce8a-27f5-4785-aed3-944b080c9c1a")
}

/// "As this artifact enters, choose a color and a creature type. This artifact
/// enters with X charge counters on it. {4}, {T}: Create an X/X creature token
/// of the chosen color and type, where X is the number of charge counters on
/// this artifact."
#[test]
fn a_token_of_the_chosen_color_and_type_as_large_as_the_charge() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 7)]);
    kit::announce(&mut e, P0, card(), 0, 3, &[], &[]);
    kit::choose_color_and_type(
        &mut e,
        ManaColor::Red,
        baylee_core::generated::subtypes::creature::SLIVER,
    );
    kit::settle(&mut e);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
    kit::use_ability(&mut e, P0, card(), 0, &[], &[]);
    let [token] = tokens_of(&e, P0)[..] else {
        panic!("one token: {:?}", tokens_of(&e, P0));
    };
    let seen = e.state().object(token).unwrap().characteristics();
    assert_eq!((seen.power, seen.toughness), (Some(3), Some(3)));
    assert!(
        seen.subtypes
            .contains(baylee_core::generated::subtypes::creature::SLIVER)
    );
    assert_eq!(
        seen.colors,
        baylee_core::color::ColorSet::from_slice(&[Color::Red])
    );
}
