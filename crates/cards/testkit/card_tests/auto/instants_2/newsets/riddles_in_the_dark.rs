//! Riddles in the Dark (HOB), played.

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

fn riddles() -> CardIndex {
    card_index("78bed291-0ec7-466f-bc7a-9dae7d0b56ae")
}

/// Player 0 casts it with [`LIBRARY`] on top of their library, the last card
/// uppermost. Returns the cards, the top one first.
fn cast() -> (Engine<RegistryLookup>, Vec<ObjectId>) {
    let hand = [&[riddles()][..], &LIBRARY].concat();
    let mut e = lk::game_now(SEED, &[], &[], &hand, &[]);
    for card in LIBRARY {
        lk::put_on_top(&mut e, lk::P0, card);
    }
    let top = lk::top_of(&e, lk::P0, 5);
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 3)]);
    lk::announce(&mut e, lk::P0, riddles(), 0, 0, &[], &[]);
    (e, top)
}

/// "Look at the top four cards of your library and separate them into a
/// face-down pile and a face-up pile. An opponent chooses one of the piles.
/// Put that pile into your hand and the other into your graveyard."
#[test]
fn riddles_in_the_dark_gives_the_pile_an_opponent_chooses() {
    for (down, face_down) in [(1, true), (1, false), (0, false), (4, true), (0, true)] {
        let (mut e, top) = cast();
        let (down, up) = top[..4].split_at(down);
        assert_eq!(lk::separate(&mut e, &top[..4], down), (lk::P0, lk::P1));
        lk::take_pile(&mut e, face_down);
        let (hand, rest) = if face_down { (down, up) } else { (up, down) };
        for (cards, zone) in [(hand, Zone::Hand), (rest, Zone::Graveyard)] {
            for card in cards {
                assert_eq!(lk::zone_of(&e, *card), zone, "{down:?} {face_down}");
            }
        }
        assert_eq!(lk::top_of(&e, lk::P0, 1), top[4..], "the fifth card stays");
    }
}
