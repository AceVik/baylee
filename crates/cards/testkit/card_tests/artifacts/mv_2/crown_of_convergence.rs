//! Crown of Convergence: creatures of the top card's color grow, and the card
//! can be sent to the bottom.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("316c265b-67e2-48b3-aac8-07a898dbb20f")
}

/// The green Bears grow under the green Elves and the red Giant does not; under
/// Giant Growth, green but no creature, nobody does.
#[test]
fn creatures_of_the_top_cards_color_grow() {
    let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
    let mut e = kit::game_now(SEED, &[card(), bears, giant], &[], &[], &[]);
    kit::put_on_top(&mut e, P0, index::GIANT_GROWTH);
    let elves = kit::put_on_top(&mut e, P0, index::LLANOWAR_ELVES);
    kit::float(&mut e, P0, &[(ManaColor::Green, 1), (ManaColor::White, 1)]);
    activate(&mut e, P0, card(), 0);
    assert_eq!(pt(&e, kit::obj(&e, P0, bears)), (3, 3));
    assert_eq!(pt(&e, kit::obj(&e, P0, giant)), (3, 3), "red");
    kit::resolve_with(&mut e, &[]);
    assert_ne!(kit::top_of(&e, P0, 1), vec![elves]);
    assert_eq!(kit::zone_of(&e, elves), Zone::Library);
    assert_eq!(pt(&e, kit::obj(&e, P0, bears)), (2, 2), "no creature card");
}
