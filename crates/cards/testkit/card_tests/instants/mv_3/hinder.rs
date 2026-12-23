//! Hinder: the countered card goes on top or to the bottom of its owner's
//! library.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("c9db6b94-a7b1-4b93-b454-4dead8f85e34")
}

/// "Counter target spell. If that spell is countered this way, put that card
/// on your choice of the top or bottom of its owner's library instead of into
/// that player's graveyard."
#[test]
fn the_countered_card_goes_to_the_end_you_choose() {
    let giant = index::HILL_GIANT;
    for (choice, top) in [(0, true), (1, false)] {
        let mut e = kit::game_now(SEED, &[], &[], &[giant], &[card()]);
        let spell = in_hand(&e, P0, giant).unwrap();
        kit::float(&mut e, P0, &[(ManaColor::Red, 4)]);
        cast_with_floating(&mut e, P0, giant);
        pass_until(
            &mut e,
            |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == P1),
        );
        kit::float(&mut e, P1, &[(ManaColor::Blue, 3)]);
        kit::announce(&mut e, P1, card(), 0, 0, &[spell], &[]);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCastMode { .. })
        });
        assert!(matches!(e.pending(), Pending::ChooseCastMode { player, .. } if *player == P1));
        e.apply(P1, PlayerAction::ChooseMode(choice)).unwrap();
        kit::settle(&mut e);
        let library = e.state().zones.list(ZoneLocation::Library(P0));
        assert_eq!(kit::zone_of(&e, spell), Zone::Library);
        // The list runs from the bottom card to the top one.
        let end = if top { library.last() } else { library.first() };
        assert_eq!(end, Some(&spell));
    }
}
