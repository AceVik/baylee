//! `cards/1999/src/uds/impatience.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn impatience() -> CardIndex {
    card_index("97c8f5e1-9fc1-4a62-a757-1c0454754cd3")
}

/// `Impatience` ({2}{R}, Enchantment):
/// At the beginning of each player's end step, if that player didn't cast a
/// spell this turn, `Impatience` deals 2 damage to that player.
#[test]
fn impatience_deals_two_at_end_step_only_if_active_player_cast_no_spell() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[mountain(), mountain(), mountain()])
        .battlefield(1, &[forest(), forest()])
        .hand(0, &[impatience()])
        .hand(1, &[grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // P0 turn 1: P0 casts Impatience -> end step deals 0 damage to P0 (20).
    cast_from_hand(&mut engine, p0, impatience());
    pass_until(&mut engine, stack_is_empty);
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(life_of(&engine, p0), 20);

    // P1 turn 1: P1 casts nothing -> end step deals 2 damage to P1 (20 -> 18).
    reach_their_main_phase(&mut engine, p0);
    assert_eq!(life_of(&engine, p1), 18);

    // P0 turn 2: P0 casts nothing -> end step deals 2 damage to P0 (20 -> 18).
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(life_of(&engine, p0), 18);

    // P1 turn 2: P1 casts Grizzly Bears -> end step deals 0 damage to P1 (stays 18).
    cast_from_hand(&mut engine, p1, grizzly_bears());
    pass_until(&mut engine, stack_is_empty);
    reach_their_main_phase(&mut engine, p0);
    assert_eq!(life_of(&engine, p1), 18);
}
