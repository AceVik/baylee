//! Eladamri, Korvecdal: creatures are cast off the library, or shown from
//! hand or library and put onto the battlefield.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("9aff3d55-e25d-4f06-a783-c3aa9eb9fd50")
}

/// "You may cast creature spells from the top of your library", and no others.
#[test]
fn only_creatures_are_cast_from_the_top() {
    let (ogre, bolt) = (index::GRAY_OGRE, index::LIGHTNING_BOLT);
    for (top, may) in [(ogre, true), (bolt, false)] {
        let mut e = kit::game_now(SEED, &[card()], &[], &[top], &[]);
        let id = kit::put_on_top(&mut e, P0, top);
        kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
        assert_eq!(kit::playable(&e, P0, id), may);
        if may {
            kit::cast_from(&mut e, P0, id, &[], &[]);
            assert_eq!(kit::zone_of(&e, id), Zone::Battlefield);
        }
    }
}

/// "Reveal a card from your hand or the top card of your library. If you
/// reveal a creature card this way, put it onto the battlefield": a creature
/// goes, anything else stays where it was.
#[test]
fn a_creature_shown_from_either_place_enters() {
    let (ogre, bears, bolt) = (
        index::GRAY_OGRE,
        index::GRIZZLY_BEARS,
        index::LIGHTNING_BOLT,
    );
    for (place, shown) in [(0, ogre), (1, ogre), (0, bolt), (1, bolt)] {
        let mut e = kit::game_now(SEED, &[card(), bears, bears], &[], &[shown], &[]);
        let id = if place == 0 {
            in_hand(&e, P0, shown).unwrap()
        } else {
            kit::put_on_top(&mut e, P0, shown)
        };
        let from = kit::zone_of(&e, id);
        kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
        activate(&mut e, P0, card(), 2);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCastMode { .. })
        });
        e.apply(P0, PlayerAction::ChooseMode(place)).unwrap();
        kit::resolve_with(&mut e, &[id]);
        let to = if shown == ogre {
            Zone::Battlefield
        } else {
            from
        };
        assert_eq!(kit::zone_of(&e, id), to, "from place {place}");
        assert!(lands_of(&e, P0).iter().all(|&l| !kit::tapped(&e, l)));
        let field = e.state().zones.list(ZoneLocation::Battlefield).iter();
        assert_eq!(field.filter(|&&c| kit::tapped(&e, c)).count(), 3);
    }
}
