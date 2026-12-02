//! `sets/2013/src/dgm/punish_the_enemy.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn punish_the_enemy() -> CardIndex {
    card_index("09f73f77-a9bc-4718-be7d-ba6e08576e3a")
}

/// Punish the Enemy (`09f73f77-a9bc-4718-be7d-ba6e08576e3a`) — {4}{R} Instant:
/// "Punish the Enemy deals 3 damage to target player or planeswalker and 3 damage to target
/// creature."
#[test]
fn punish_the_enemy_deals_three_to_target_player_and_three_to_target_creature() {
    let mut e = lk::game(
        SEED,
        &[],
        &[index::HILL_GIANT],
        &[punish_the_enemy()],
        &[],
    );
    let giant = lk::obj(&e, P1, index::HILL_GIANT);

    lk::float(&mut e, P0, &[(ManaColor::Red, 5)]);
    cast_with_floating(&mut e, P0, punish_the_enemy());
    lk::aim(&mut e, &[], &[P1]);
    lk::aim(&mut e, &[giant], &[]);
    lk::settle(&mut e);

    assert_eq!(lk::life(&e, P1), 17);
    assert_eq!(lk::zone_of(&e, giant), Zone::Graveyard);
}
