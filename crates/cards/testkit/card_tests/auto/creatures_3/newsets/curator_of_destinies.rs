//! Curator of Destinies (FDN), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const LIBRARY: [CardIndex; 5] = [
    index::DARK_RITUAL,
    index::LIGHTNING_BOLT,
    index::GRIZZLY_BEARS,
    index::GIANT_GROWTH,
    index::ANCESTRAL_RECALL,
];

fn curator() -> CardIndex {
    card_index("9938d178-0ce6-45c0-b317-fd5c54231579")
}

/// "This spell can't be countered. Flying. When this creature enters, look at
/// the top five cards of your library and separate them into a face-down pile
/// and a face-up pile. An opponent chooses one of those piles. Put that pile
/// into your hand and the other into your graveyard."
#[test]
fn curator_of_destinies_resolves_through_a_counterspell_and_separates_five() {
    for face_down in [true, false] {
        let hand = [&[curator(), index::OPT][..], &LIBRARY].concat();
        let mut e = lk::game_now(SEED, &[], &[], &hand, &[counterspell()]);
        let below = lk::put_on_top(&mut e, lk::P0, index::OPT);
        for card in LIBRARY {
            lk::put_on_top(&mut e, lk::P0, card);
        }
        let top = lk::top_of(&e, lk::P0, 5);
        lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 6)]);
        lk::announce(&mut e, lk::P0, curator(), 0, 0, &[], &[]);
        let spell = *e.state().zones.list(ZoneLocation::Stack).last().unwrap();
        e.apply(lk::P0, PlayerAction::PassPriority).unwrap();
        lk::float(&mut e, lk::P1, &[(ManaColor::Blue, 2)]);
        lk::announce(&mut e, lk::P1, counterspell(), 0, 0, &[spell], &[]);

        let down = [top[0], top[4]];
        assert_eq!(lk::separate(&mut e, &top, &down), (lk::P0, lk::P1));
        assert_eq!(lk::zone_of(&e, spell), Zone::Battlefield, "not countered");
        assert!(keywords(&e, spell).contains(KeywordSet::FLYING));
        assert!(in_hand(&e, lk::P1, counterspell()).is_none(), "it was cast");
        lk::take_pile(&mut e, face_down);
        for card in &top {
            let hand = down.contains(card) == face_down;
            let zone = if hand { Zone::Hand } else { Zone::Graveyard };
            assert_eq!(lk::zone_of(&e, *card), zone);
        }
        assert_eq!(lk::top_of(&e, lk::P0, 1), [below], "five, not six");
    }
}
