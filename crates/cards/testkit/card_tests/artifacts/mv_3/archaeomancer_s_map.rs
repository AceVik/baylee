//! Archaeomancer's Map: two Plains to hand, and a land for each one that puts
//! an opponent ahead.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("ef833546-f755-4ac5-867a-3926984e68a0")
}

/// "Search your library for up to two basic Plains cards, reveal them, put
/// them into your hand, then shuffle."
#[test]
fn two_basic_plains_come_to_hand() {
    let plains = index::PLAINS;
    let mut e = kit::game_now(SEED, &[], &[], &[card(), plains, plains, plains], &[]);
    let set = [0; 3].map(|_| kit::put_on_top(&mut e, P0, plains));
    cast_with_floating(&mut e, P0, card());
    let (_, options) = kit::card_choice(&mut e);
    assert_eq!(options.len(), 3, "the Forests are no Plains: {options:?}");
    kit::choose(&mut e, &set[..2]);
    kit::settle(&mut e);
    assert_eq!(kit::cards_in_hand(&e, P0), 2);
}

/// "Whenever a land an opponent controls enters, if that player controls more
/// lands than you, you may put a land card from your hand onto the
/// battlefield."
#[test]
fn a_land_that_puts_them_ahead_is_answered_and_one_that_draws_level_is_not() {
    let (forest, plains) = (index::FOREST, index::PLAINS);
    for (theirs, ahead) in [(&[forest][..], true), (&[][..], false)] {
        let mut e = kit::game_now(SEED, &[card(), forest], theirs, &[plains], &[forest]);
        kit::next_main(&mut e, P1);
        play_land(&mut e, P1, forest);
        if ahead {
            let mine = in_hand(&e, P0, plains).expect("in hand");
            let (chooser, options) = kit::card_choice(&mut e);
            assert_eq!(chooser, P0);
            assert!(options.contains(&mine));
            kit::choose(&mut e, &[mine]);
        }
        kit::settle(&mut e);
        assert_eq!(on_battlefield(&e, P0, plains).is_some(), ahead);
        assert_eq!(lands_of(&e, P0).len(), 1 + usize::from(ahead));
    }
}
