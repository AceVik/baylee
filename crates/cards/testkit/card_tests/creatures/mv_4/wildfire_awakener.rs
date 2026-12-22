//! `cards/creatures/mv_4/wildfire_awakener.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// X tokens, and each of them stings a player as it becomes tapped.
#[test]
fn x_elementals_enter_and_attack_for_a_damage_each() {
    let card = index::WILDFIRE_AWAKENER;
    let mut e = kit::game_now(SEED, &[], &[], &[card], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 4), (ManaColor::White, 1)]);
    cast_with_floating(&mut e, P0, card);
    e.apply(P0, PlayerAction::ChooseNumber(2)).unwrap();
    kit::resolve_with(&mut e, &[]);
    let tokens = tokens_of(&e, P0);
    assert_eq!(tokens.len(), 2);
    let life = kit::life(&e, P1);
    kit::next_main(&mut e, P0);
    kit::attackers_offered(&mut e);
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(tokens[0], Defender::Player(P1))],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        !matches!(e.pending(), Pending::Priority { .. }) || kit::life(e, P1) < life
    });
    match e.pending() {
        Pending::ChoosePlayer { .. } => kit::aim_player(&mut e, P1),
        _ => kit::aim(&mut e, &[], &[P1]),
    }
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P1), life - 1);
}
