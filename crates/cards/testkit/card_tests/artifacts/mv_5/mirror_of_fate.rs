//! Mirror of Fate: exiled cards become the whole library.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("38ffe614-e8f7-4625-b921-9409e7e7ee5b")
}

/// "{T}, Sacrifice this artifact: Choose up to seven face-up exiled cards you
/// own. Exile all the cards from your library, then put the chosen cards on
/// top of your library."
#[test]
fn the_chosen_exiled_cards_are_the_whole_library() {
    let (bears, ogre, giant) = (index::GRIZZLY_BEARS, index::GRAY_OGRE, index::HILL_GIANT);
    let swords = index::SWORDS_TO_PLOWSHARES;
    let hand = [swords, swords, swords, swords];
    let mut e = kit::game_now(SEED, &[card(), bears, ogre, giant], &[bears], &hand, &[]);
    let mine = [bears, ogre, giant].map(|name| kit::obj(&e, P0, name));
    let theirs = kit::obj(&e, P1, bears);
    for target in mine.into_iter().chain([theirs]) {
        kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
        kit::cast_at(&mut e, P0, swords, &[target], &[]);
        assert_eq!(kit::zone_of(&e, target), Zone::Exile);
    }
    let deck = kit::top_of(&e, P0, 1)[0];
    activate(&mut e, P0, card(), 0);
    let (asked, options) = kit::card_choice(&mut e);
    assert_eq!((asked, options.len()), (P0, 3), "exiled cards you own");
    assert!(!options.contains(&theirs));
    kit::choose(&mut e, &mine[..2]);
    assert_eq!(kit::arrange(&mut e, &[mine[1], mine[0]]), P0);
    kit::settle(&mut e);
    assert_eq!(library_size(&e, P0), 2);
    assert_eq!(kit::top_of(&e, P0, 2), [mine[1], mine[0]]);
    assert_eq!(kit::zone_of(&e, deck), Zone::Exile);
    assert_eq!(kit::zone_of(&e, mine[2]), Zone::Exile, "not chosen");
}
