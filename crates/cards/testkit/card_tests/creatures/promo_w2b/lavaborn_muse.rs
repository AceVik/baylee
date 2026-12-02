//! `crates/cards/sets/2003/src/lgn/lavaborn_muse.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn lavaborn_muse() -> CardIndex {
    card_index("2825ff5a-5340-4494-bfde-80f6f5bce5a2")
}

/// Lavaborn Muse ({3}{R} 3/3 Spirit):
/// "At the beginning of each opponent's upkeep, if that player has two or fewer
/// cards in hand, this creature deals 3 damage to that player."
#[test]
fn lavaborn_muse_burns_opponent_only_with_two_or_fewer_cards_and_never_burns_you() {
    // Opponent has 2 cards in hand -> takes 3 damage on their upkeep;
    // controller has 0 cards -> never takes damage on controller's own upkeep.
    let mut e_hit = lk::game(
        SEED,
        &[lavaborn_muse()],
        &[],
        &[],
        &[plains(), plains()],
    );
    assert_eq!(lk::life(&e_hit, lk::P0), 20, "never triggers on your own upkeep");

    reach_their_main_phase(&mut e_hit, lk::P1);
    assert_eq!(
        lk::life(&e_hit, lk::P1),
        17,
        "opponent with 2 cards on upkeep took 3 damage"
    );

    reach_their_main_phase(&mut e_hit, lk::P0);
    assert_eq!(lk::life(&e_hit, lk::P0), 20);

    // Opponent has 3 cards in hand -> intervening-if fails, deals 0 damage.
    let mut e_miss = lk::game(
        SEED,
        &[lavaborn_muse()],
        &[],
        &[],
        &[plains(), plains(), plains()],
    );
    reach_their_main_phase(&mut e_miss, lk::P1);
    assert_eq!(
        lk::life(&e_miss, lk::P1),
        20,
        "opponent with 3 cards on upkeep is spared"
    );
}
