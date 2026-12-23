//! Sauron's Ransom (LTR), played.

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

fn sauron_s_ransom() -> CardIndex {
    card_index("fe04a81b-413c-4bc8-bb83-29978da9a43d")
}

/// "Choose an opponent. They look at the top four cards of your library and
/// separate them into a face-down pile and a face-up pile. Put one pile into
/// your hand and the other into your graveyard. The Ring tempts you."
#[test]
fn sauron_s_ransom_has_the_opponent_separate_and_then_the_ring_tempts() {
    let hand = [&[sauron_s_ransom()][..], &LIBRARY].concat();
    let mut e = lk::game_now(SEED, &[index::GRIZZLY_BEARS], &[], &hand, &[]);
    for card in LIBRARY {
        lk::put_on_top(&mut e, lk::P0, card);
    }
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let top = lk::top_of(&e, lk::P0, 5);
    // No target: the opponent is chosen as it resolves, and here is only one.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 2), (ManaColor::Black, 1)],
    );
    lk::announce(&mut e, lk::P0, sauron_s_ransom(), 0, 0, &[], &[]);
    let down = [top[1], top[3]];
    assert_eq!(lk::separate(&mut e, &top[..4], &down), (lk::P1, lk::P0));
    assert_eq!(e.state().players[0].ring_temptations, 0, "the piles first");
    e.apply(lk::P0, PlayerAction::ChooseMode(0))
        .expect("the face-down pile");
    lk::drive(&mut e, &[bears], true, 0);
    lk::settle(&mut e);

    for card in &top[..4] {
        let hand = down.contains(card);
        let zone = if hand { Zone::Hand } else { Zone::Graveyard };
        assert_eq!(lk::zone_of(&e, *card), zone);
    }
    assert_eq!(lk::top_of(&e, lk::P0, 1), top[4..]);
    let me = &e.state().players[0];
    assert_eq!((me.ring_temptations, me.ring_bearer), (1, Some(bears)));
    assert_eq!(e.state().players[1].ring_temptations, 0);
}
