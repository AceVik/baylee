//! Explosive Singularity: untapped creatures tapped for {1} each, summoning-
//! sick ones too.

use super::*;
use baylee_card_testkit::card_tests::cost_kit as pay;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("30d79f61-f9d9-441a-b600-83721af8553b")
}

/// "You may tap any number of untapped creatures you control. This spell
/// costs {1} less to cast for each creature tapped this way."
#[test]
fn three_creatures_pay_three() {
    let board = [index::GRIZZLY_BEARS, index::HILL_GIANT, gray_ogre()];
    let mut e = kit::game_now(SEED, &board, &[index::SERRA_ANGEL], &[card()], &[]);
    let mine: Vec<_> = board.iter().map(|&c| kit::obj(&e, P0, c)).collect();
    kit::float(&mut e, P0, &[(ManaColor::Red, 7)]);
    let before = kit::life(&e, P1);
    let spell = pay::cast_as(&mut e, P0, card(), CastModeKind::Normal);
    let (asked, prompt, count, options) = pay::asked(&e);
    assert_eq!((asked, prompt), (P0, ChoicePrompt::CostTap));
    assert_eq!(
        count,
        (3, 3),
        "seven mana pay for it with all three and not with fewer"
    );
    assert_eq!(
        options.len(),
        3,
        "creatures you control, the opponent's Angel not"
    );
    kit::choose(&mut e, &mine);
    kit::aim_player(&mut e, P1);
    pay::is_cast(&e, P0, spell);
    assert!(
        mine.iter().all(|&id| kit::tapped(&e, id)),
        "a cost, paid at once"
    );
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P1), before - 10);
}

/// A tapped creature is not offered, and the red mana is owed in any case.
#[test]
fn a_tapped_creature_and_red_mana_are_no_help() {
    let board = [index::GRIZZLY_BEARS, index::HILL_GIANT];
    let mut e = kit::game_now(SEED, &board, &[], &[card()], &[]);
    let (bears, giant) = (kit::obj(&e, P0, board[0]), kit::obj(&e, P0, board[1]));
    e.dev_state_mut(P0)
        .unwrap()
        .object_mut(bears)
        .unwrap()
        .status
        .insert(baylee_engine::object::Status::TAPPED);
    kit::float(&mut e, P0, &[(ManaColor::Red, 9)]);
    pay::cast_as(&mut e, P0, card(), CastModeKind::Normal);
    let (_, _, count, options) = pay::asked(&e);
    assert_eq!((count, options), ((1, 1), vec![giant]));

    let mut e = kit::game_now(SEED, &board, &[], &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Green, 9), (ManaColor::Red, 1)]);
    assert!(!kit::castable(&e, P0, card()), "one red mana is not two");
}
