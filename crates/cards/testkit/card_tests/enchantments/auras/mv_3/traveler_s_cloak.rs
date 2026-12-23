//! Traveler's Cloak: a card as it enters, and a way past whoever has the chosen land.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::{index, subtypes};
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("5241182d-e2ca-4b31-809f-fbff2822dbf6")
}

/// "As this Aura enters, choose a land type. When this Aura enters, draw a card. Enchanted creature
/// has landwalk of the chosen type."
#[test]
fn the_enchanted_creature_walks_the_chosen_land_type() {
    for (chosen, blockable) in [
        (subtypes::land::SWAMP, false),
        (subtypes::land::ISLAND, true),
    ] {
        let (bears, ogre) = (index::GRIZZLY_BEARS, gray_ogre());
        let mut e = kit::game_now(
            SEED,
            &[bears, ogre, island()],
            &[bears, swamp()],
            &[card()],
            &[],
        );
        let (walker, blocker) = (kit::obj(&e, P0, bears), kit::obj(&e, P1, bears));
        let other = kit::obj(&e, P0, ogre);
        kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
        cast_with_floating(&mut e, P0, card());
        kit::aim(&mut e, &[walker], &[]);
        assert_eq!(kit::cards_in_hand(&e, P0), 0);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseSubtype { .. })
        });
        e.apply(P0, PlayerAction::ChooseSubtype(chosen)).unwrap();
        kit::settle(&mut e);
        assert_eq!(kit::cards_in_hand(&e, P0), 1, "a card for the Aura");

        let offer = kit::attack(&mut e, &[walker, other]);
        assert_eq!(kit::may_block(&offer, blocker, walker), blockable);
        assert!(kit::may_block(&offer, blocker, other));
    }
}

/// Until rules revision 5 the card was a stub, and a game below 6 plays it as
/// one (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_plays_the_stub() {
    assert!(kit::silent_at(5, card()));
}
