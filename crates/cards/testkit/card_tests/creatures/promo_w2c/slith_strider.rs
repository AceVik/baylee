//! `cards/creatures/mrd/slith_strider.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn slith_strider() -> CardIndex {
    card_index("6e52e48f-b7a0-4195-8fff-8baed7b7d3fc")
}

/// Slith Strider ({1}{U}{U} 1/1 Slith):
/// "Whenever this creature becomes blocked, draw a card."
/// "Whenever this creature deals combat damage to a player, put a +1/+1
/// counter on it."
#[test]
fn slith_strider_grows_on_player_combat_damage_and_draws_when_blocked() {
    let mut e = lk::game(
        SEED,
        &[slith_strider()],
        &[benalish_hero()],
        &[],
        &[],
    );
    let slith = lk::obj(&e, lk::P0, slith_strider());
    let hero = lk::obj(&e, lk::P1, benalish_hero());
    assert_eq!(pt(&e, slith), (1, 1));

    let _ = lk::attack(&mut e, &[slith]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 19);
    assert_eq!(counters_on(&e, slith, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, slith), (2, 2));

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);

    let hand_before = e.state().zones.list(ZoneLocation::Hand(lk::P0)).len();
    let _ = lk::attack(&mut e, &[slith]);
    lk::block(&mut e, &[(hero, slith)]);
    lk::through_combat(&mut e);

    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(lk::P0)).len(),
        hand_before + 1
    );
    assert!(in_graveyard(&e, lk::P1, benalish_hero()).is_some());
    assert_eq!(counters_on(&e, slith, CounterKind::P1P1), 1);
}
