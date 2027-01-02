//! `rix_maadi_guildmage.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "Target player who lost life this turn": nobody can be named before, and
/// only the one who lost life after.
#[test]
fn only_a_player_who_lost_life_is_a_target() {
    let guildmage = card_index("cb88ada9-d3bf-4f0a-817a-c41f0ea9cc78");
    let bolt = index::LIGHTNING_BOLT;
    let mut e = lk::game_now(SEED, &[guildmage], &[], &[bolt], &[]);
    lk::float(&mut e, P0, &[(ManaColor::Black, 1), (ManaColor::Red, 2)]);
    assert!(!lk::offered(&e, guildmage, P0, 0));
    lk::cast_at(&mut e, P0, bolt, &[], &[P1]);
    assert!(lk::offered(&e, guildmage, P0, 0));
    activate(&mut e, P0, guildmage, 0);
    let Pending::ChooseTargets { player_options, .. } = e.pending().clone() else {
        panic!("a target player is asked for: {:?}", e.pending());
    };
    assert_eq!(player_options, [P1]);
    lk::aim(&mut e, &[], &[P1]);
    lk::settle(&mut e);
    assert_eq!(lk::life(&e, P1), 16);
}
