//! Atris, Oracle of Half-Truths (THB), played.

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

fn atris() -> CardIndex {
    card_index("8b2b00ab-f1c5-4057-9957-d7daac95a847")
}

/// "Menace. When Atris enters, target opponent looks at the top three cards of
/// your library and separates them into a face-down pile and a face-up pile.
/// Put one pile into your hand and the other into your graveyard."
#[test]
fn atris_has_the_target_separate_three_cards_and_its_controller_choose() {
    for face_down in [true, false] {
        let hand = [&[atris()][..], &LIBRARY].concat();
        let mut e = lk::game_now(SEED, &[], &[], &hand, &[]);
        for card in LIBRARY {
            lk::put_on_top(&mut e, lk::P0, card);
        }
        let top = lk::top_of(&e, lk::P0, 4);
        lk::float(
            &mut e,
            lk::P0,
            &[(ManaColor::Blue, 3), (ManaColor::Black, 1)],
        );
        cast_with_floating(&mut e, lk::P0, atris());
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        let id = lk::obj(&e, lk::P0, atris());
        assert!(keywords(&e, id).contains(KeywordSet::MENACE));
        let Pending::ChooseTargets { player_options, .. } = e.pending().clone() else {
            panic!("a target, got {:?}", e.pending())
        };
        assert_eq!(player_options, [lk::P1], "an opponent, not yourself");
        lk::aim(&mut e, &[], &[lk::P1]);

        let down = [top[2]];
        assert_eq!(lk::separate(&mut e, &top[..3], &down), (lk::P1, lk::P0));
        lk::take_pile(&mut e, face_down);
        for card in &top[..3] {
            let hand = down.contains(card) == face_down;
            let zone = if hand { Zone::Hand } else { Zone::Graveyard };
            assert_eq!(lk::zone_of(&e, *card), zone);
        }
        assert_eq!(lk::top_of(&e, lk::P0, 1), top[3..], "three, not four");
    }
}
