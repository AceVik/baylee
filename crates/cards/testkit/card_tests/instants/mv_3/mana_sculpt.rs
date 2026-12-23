//! Mana Sculpt: a Wizard keeps what the countered spell cost.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const SCULPT: CardIndex = index::MANA_SCULPT;
const WIZARD: CardIndex = index::FUGITIVE_WIZARD;
const BOLT: CardIndex = index::LIGHTNING_BOLT;
const BLAZE: CardIndex = index::BLAZE;

/// Player 0 counters player 1's Blaze for X = 2 on that player's turn; returns the
/// colorless mana of player 0 in the next main phase.
fn sculpted(board: &[CardIndex]) -> u32 {
    let mut e = kit::game_now(SEED, board, &[], &[SCULPT], &[BLAZE, BOLT]);
    kit::next_main(&mut e, P1);
    kit::float(&mut e, P1, &[(ManaColor::Red, 3)]);
    kit::announce(&mut e, P1, BLAZE, 0, 2, &[], &[P0]);
    let blaze = on_stack(&e, BLAZE).expect("it is on the stack");
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == P0),
    );
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    kit::cast_at(&mut e, P0, SCULPT, &[blaze], &[]);
    assert_eq!(
        (kit::life(&e, P0), kit::zone_of(&e, blaze)),
        (20, Zone::Graveyard)
    );
    kit::next_main(&mut e, P0);
    kit::pool_of(&e, P0, ManaColor::Colorless)
}

/// "Counter target spell. If you control a Wizard, add an amount of {C} equal
/// to the amount of mana spent to cast that spell at the beginning of your next
/// main phase": what was paid, X included, and not the mana value.
#[test]
fn a_wizard_gives_the_spent_mana_back() {
    assert_eq!(sculpted(&[WIZARD]), 3);
    assert_eq!(sculpted(&[index::GRIZZLY_BEARS]), 0);
}
