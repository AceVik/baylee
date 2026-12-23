//! Fortune's Favor (EMN), played.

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

fn fortune_s_favor() -> CardIndex {
    card_index("9baff93e-4ef9-404d-884b-f651a11f3742")
}

/// "Target opponent looks at the top four cards of your library and separates
/// them into a face-down pile and a face-up pile. Put one pile into your hand
/// and the other into your graveyard."
#[test]
fn fortune_s_favor_has_the_target_separate_and_its_controller_choose() {
    for face_down in [true, false] {
        let hand = [&[fortune_s_favor()][..], &LIBRARY].concat();
        let mut e = lk::game_now(SEED, &[], &[], &hand, &[]);
        for card in LIBRARY {
            lk::put_on_top(&mut e, lk::P0, card);
        }
        let top = lk::top_of(&e, lk::P0, 5);
        lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 4)]);
        cast_with_floating(&mut e, lk::P0, fortune_s_favor());
        let Pending::ChoosePlayer { options, .. } = e.pending().clone() else {
            panic!("a target, got {:?}", e.pending())
        };
        assert_eq!(options, [lk::P1], "an opponent, not yourself");
        lk::aim_player(&mut e, lk::P1);

        let down = [top[0], top[2]];
        assert_eq!(lk::separate(&mut e, &top[..4], &down), (lk::P1, lk::P0));
        lk::take_pile(&mut e, face_down);
        for card in &top[..4] {
            let hand = down.contains(card) == face_down;
            let zone = if hand { Zone::Hand } else { Zone::Graveyard };
            assert_eq!(lk::zone_of(&e, *card), zone);
        }
        assert_eq!(lk::top_of(&e, lk::P0, 1), top[4..]);
    }
}
