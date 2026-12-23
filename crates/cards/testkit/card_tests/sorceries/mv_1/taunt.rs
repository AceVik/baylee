//! Taunt: on the target player's next turn that player's creatures attack the
//! caster if able.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("24cf7fad-233b-49fd-b2a1-a29e3e30041c")
}

#[test]
fn their_creatures_attack_on_the_next_turn_only() {
    let mut e = kit::game_now(SEED, &[], &[index::HILL_GIANT], &[card()], &[]);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
    kit::cast_at(&mut e, P0, card(), &[], &[P1]);
    kit::next_main(&mut e, P1);
    kit::attackers_offered(&mut e);
    assert!(
        e.apply(P1, PlayerAction::DeclareAttackers { attackers: vec![] })
            .is_err(),
        "the Giant is able"
    );
    e.apply(
        P1,
        PlayerAction::DeclareAttackers {
            attackers: vec![(giant, Defender::Player(P0))],
        },
    )
    .unwrap();
    kit::next_main(&mut e, P0);
    kit::next_main(&mut e, P1);
    kit::attackers_offered(&mut e);
    e.apply(P1, PlayerAction::DeclareAttackers { attackers: vec![] })
        .unwrap();
}
