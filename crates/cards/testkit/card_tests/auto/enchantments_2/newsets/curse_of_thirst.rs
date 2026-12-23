//! Curse of Thirst (DKA), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn curse() -> CardIndex {
    card_index("ffe3ad06-50d8-4ca3-a1f7-aa31dc2c486e")
}

/// "Enchant player. At the beginning of enchanted player's upkeep, this Aura
/// deals damage to that player equal to the number of Curses attached to
/// them": each counts the Curses on its own player, whoever controls them.
#[test]
fn curse_of_thirst_counts_the_curses_on_the_player_it_enchants() {
    let mut e = lk::game_now(SEED, &[], &[], &[curse(), curse(), curse()], &[]);
    for host in [lk::P1, lk::P1, lk::P0] {
        lk::float(&mut e, lk::P0, &[(ManaColor::Black, 5)]);
        cast_with_floating(&mut e, lk::P0, curse());
        lk::aim_player(&mut e, host);
        lk::settle(&mut e);
    }
    let before = [lk::life(&e, lk::P0), lk::life(&e, lk::P1)];
    lk::next_main(&mut e, lk::P1);
    assert_eq!(lk::life(&e, lk::P1), before[1] - 2 * 2, "two Curses, twice");
    assert_eq!(lk::life(&e, lk::P0), before[0], "not in their upkeep");
    lk::next_main(&mut e, lk::P0);
    assert_eq!(lk::life(&e, lk::P0), before[0] - 1);
    assert_eq!(lk::life(&e, lk::P1), before[1] - 4);
}
