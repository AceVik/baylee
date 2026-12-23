//! Fatal Grudge: a creature given up costs them a creature.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("37114872-9804-4ee8-a443-21ea6eaddb0c")
}

/// "Each opponent chooses a permanent they control that shares a card type
/// with the sacrificed permanent and sacrifices it. Draw a card."
#[test]
fn a_creature_given_up_costs_them_a_creature() {
    let (bears, giant, ring) = (index::GRIZZLY_BEARS, index::HILL_GIANT, index::SOL_RING);
    let mut e = kit::game_now(SEED, &[bears], &[giant, bears, ring], &[card()], &[]);
    let own = kit::obj(&e, P0, bears);
    let theirs = kit::obj(&e, P1, giant);
    cast_with_floating(&mut e, P0, card());
    if matches!(e.pending(), Pending::ChooseCards { .. }) {
        kit::choose(&mut e, &[own]);
    }
    assert_eq!(kit::zone_of(&e, own), Zone::Graveyard);
    let (chooser, offered) = kit::card_choice(&mut e);
    assert_eq!(
        (chooser, offered.len()),
        (P1, 2),
        "two creatures, no Sol Ring"
    );
    kit::choose(&mut e, &[theirs]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, theirs), Zone::Graveyard);
    assert_eq!(kit::cards_in_hand(&e, P0), 1);
}
