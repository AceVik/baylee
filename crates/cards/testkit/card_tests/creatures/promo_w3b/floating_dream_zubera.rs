//! `crates/cards/sets/2004/src/chk/floating_dream_zubera.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn floating_dream_zubera() -> CardIndex {
    card_index("3d2e9712-d546-40ac-a5ea-2dd7b7d9e0c1")
}

/// Floating-Dream Zubera ({1}{U} 1/2 Zubera Spirit):
/// "When this creature dies, draw a card for each Zubera that died this turn."
#[test]
fn floating_dream_zubera_draws_a_card_per_dead_zubera() {
    let mut e = lk::game(
        SEED,
        &[floating_dream_zubera(), index::DRIPPING_TONGUE_ZUBERA],
        &[],
        &[index::LIGHTNING_BOLT, index::LIGHTNING_BOLT],
        &[],
    );
    let blue_z = lk::obj(&e, lk::P0, floating_dream_zubera());
    let green_z = lk::obj(&e, lk::P0, index::DRIPPING_TONGUE_ZUBERA);

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 2)]);
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[green_z], &[]);

    let hand_before = hand_size(&e, lk::P0);
    // Cast the second Bolt (-1 card in hand) and draw 2 cards from 2 dead Zuberas -> +1 net.
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[blue_z], &[]);
    assert_eq!(hand_size(&e, lk::P0), hand_before - 1 + 2);
}
