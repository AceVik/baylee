//! Scroll Rack: cards of the hand for as many from the library.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("648bd03d-247e-4d6f-87a9-12a67688cbf5")
}

/// "{1}, {T}: Exile any number of cards from your hand face down. Put that
/// many cards from the top of your library into your hand. Then look at the
/// exiled cards and put them on top of your library in any order."
#[test]
fn two_cards_change_places_with_the_top_of_the_library() {
    let (bolt, ogre, giant) = (index::LIGHTNING_BOLT, index::GRAY_OGRE, index::HILL_GIANT);
    let mut e = kit::game_now(SEED, &[card()], &[], &[bolt, ogre, giant], &[]);
    let [bolt, ogre, giant] = [bolt, ogre, giant].map(|c| in_hand(&e, P0, c).unwrap());
    let top = kit::top_of(&e, P0, 2);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    activate(&mut e, P0, card(), 0);
    let (_, offered) = kit::card_choice(&mut e);
    assert_eq!(offered.len(), 3);
    kit::choose(&mut e, &[bolt, ogre]);
    assert_eq!(kit::arrange(&mut e, &[ogre, bolt]), P0);
    kit::settle(&mut e);
    assert_eq!(kit::top_of(&e, P0, 2), [ogre, bolt]);
    for id in [giant, top[0], top[1]] {
        assert_eq!(kit::zone_of(&e, id), Zone::Hand);
    }
    assert!(e.state().zones.list(ZoneLocation::Exile(P0)).is_empty());
}

/// "Any number" may be none.
#[test]
fn none_changes_nothing() {
    let bolt = index::LIGHTNING_BOLT;
    let mut e = kit::game_now(SEED, &[card()], &[], &[bolt], &[]);
    let top = kit::top_of(&e, P0, 1);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    activate(&mut e, P0, card(), 0);
    kit::card_choice(&mut e);
    kit::choose(&mut e, &[]);
    kit::settle(&mut e);
    assert!(in_hand(&e, P0, bolt).is_some());
    assert_eq!(kit::top_of(&e, P0, 1), top);
}
