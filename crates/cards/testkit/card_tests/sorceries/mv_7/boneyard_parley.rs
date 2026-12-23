//! Boneyard Parley: an opponent divides the dead, you take one half.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("a3d048c8-e8df-4b50-a422-fc94a69f44bb")
}

/// Three creature cards from both graveyards: the opponent makes the piles, the
/// one you choose arrives under your control whoever owns the cards, and the
/// rest goes back to its owner's graveyard.
#[test]
fn the_chosen_pile_is_yours_and_the_rest_goes_back() {
    let (bears, giant, elf) = (index::GRIZZLY_BEARS, index::HILL_GIANT, llanowar_elves());
    let mut e = kit::game_now(SEED, &[], &[], &[card(), bears], &[giant, elf]);
    let bears = kit::into_graveyard(&mut e, P0, bears);
    let giant = kit::into_graveyard(&mut e, P1, giant);
    let elf = kit::into_graveyard(&mut e, P1, elf);
    kit::float(&mut e, P0, &[(ManaColor::Black, 7)]);
    cast_with_floating(&mut e, P0, card());
    kit::aim(&mut e, &[bears, giant, elf], &[]);
    let (separator, options) = kit::card_choice(&mut e);
    assert_eq!(
        (separator, options.len()),
        (P1, 3),
        "an opponent separates them"
    );
    for id in &options {
        assert_eq!(kit::zone_of(&e, *id), Zone::Exile);
    }
    kit::choose(&mut e, &[elf]);
    let Pending::ChoosePile { player, piles, .. } = e.pending().clone() else {
        panic!("a choice of piles was expected: {:?}", e.pending());
    };
    assert_eq!(player, P0);
    let pile = piles
        .iter()
        .position(|p| p.len() == 2)
        .expect("the other two");
    e.apply(P0, PlayerAction::ChooseMode(pile)).unwrap();
    kit::settle(&mut e);
    for id in [bears, giant] {
        let object = e.state().object(id).unwrap();
        assert_eq!((object.zone, object.controller), (Zone::Battlefield, P0));
    }
    assert_eq!(kit::zone_of(&e, elf), Zone::Graveyard);
    assert!(
        in_graveyard(&e, P1, llanowar_elves()).is_some(),
        "its owner's"
    );
}
