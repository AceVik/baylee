//! Retraced Image: a card whose name is already on the battlefield comes down.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("a97f2f2a-5a8c-4f8a-99d1-83ebc4b0bdba")
}

/// "Reveal a card in your hand, then put that card onto the battlefield if it has the same name as
/// a permanent."
#[test]
fn only_a_name_on_the_battlefield_comes_into_play() {
    let bears = index::GRIZZLY_BEARS;
    for (theirs, enters) in [(bears, true), (gray_ogre(), false)] {
        let mut e = kit::game_now(SEED, &[], &[theirs], &[card(), bears, forest()], &[]);
        let bear = in_hand(&e, P0, bears).unwrap();
        kit::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
        cast_with_floating(&mut e, P0, card());
        let (asked, options) = kit::card_choice(&mut e);
        assert_eq!((asked, options.len()), (P0, 2));
        kit::choose(&mut e, &[bear]);
        kit::settle(&mut e);
        let zone = if enters {
            Zone::Battlefield
        } else {
            Zone::Hand
        };
        assert_eq!(kit::zone_of(&e, bear), zone);
        assert_eq!(e.state().object(bear).unwrap().controller, P0);
    }
}

/// Until rules revision 5 the card was a stub, and a game below 6 plays it as
/// one (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_plays_the_stub() {
    assert!(kit::silent_at(5, card()));
}
