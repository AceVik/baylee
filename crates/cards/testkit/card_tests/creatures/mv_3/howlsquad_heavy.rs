//! `cards/creatures/mv_3/howlsquad_heavy.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// "That token attacks this combat if able", and at max speed the Heavy taps
/// for {R} per Goblin.
#[test]
fn the_new_goblin_must_attack_and_max_speed_counts_the_goblins() {
    let heavy = index::HOWLSQUAD_HEAVY;
    let mut e = kit::game_now(SEED, &[heavy], &[], &[], &[]);
    let source = kit::obj(&e, P0, heavy);
    let granted = baylee_engine::choice::granted_ability(0);
    assert!(!kit::offered(&e, heavy, P0, granted), "not at this speed");
    e.dev_state_mut(P0).unwrap().players[0].speed = 4;
    let able = kit::attackers_offered(&mut e);
    let Pending::ChooseAttackers { required, .. } = e.pending().clone() else {
        unreachable!()
    };
    let token = *able.iter().find(|id| **id != source).expect("the Goblin");
    assert!(keywords(&e, token).contains(KeywordSet::HASTE));
    assert_eq!(required, vec![token], "only the token has to");
    kit::declare(&mut e, &[token]);
    kit::block(&mut e, &[]);
    kit::through_combat(&mut e);
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source,
            ability_index: granted,
        },
    )
    .unwrap();
    assert_eq!(kit::pool_of(&e, P0, ManaColor::Red), 2);
}
