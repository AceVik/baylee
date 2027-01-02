//! `goliath_daydreamer.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// A spell from the hand waits in exile with a dream counter and is cast for
/// nothing as the creature attacks.
#[test]
fn the_dreamt_spell_is_cast_again_as_it_attacks() {
    let giant = card_index("9207facd-fbf9-4faa-ac44-6c0bcac81551");
    let bolt = index::LIGHTNING_BOLT;
    let mut e = lk::game_now(SEED, &[giant], &[], &[bolt], &[]);
    let card = in_hand(&e, P0, bolt).unwrap();
    lk::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, P0, bolt, &[], &[P1]);
    assert_eq!(lk::zone_of(&e, card), Zone::Exile);
    let before = lk::life(&e, P0) + lk::life(&e, P1);
    let attacker = lk::obj(&e, P0, giant);
    lk::attackers_offered(&mut e);
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(attacker, Defender::Player(P1))],
        },
    )
    .unwrap();
    lk::resolve_with(&mut e, &[card]);
    assert_eq!(lk::life(&e, P0) + lk::life(&e, P1), before - 3);
    // It was not cast from the hand this time.
    assert_eq!(lk::zone_of(&e, card), Zone::Graveyard);
}
