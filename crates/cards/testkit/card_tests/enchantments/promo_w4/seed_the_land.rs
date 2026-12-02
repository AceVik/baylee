//! Behavioral test for `cards/enchantments/mv_4/seed_the_land.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn seed_the_land() -> CardIndex {
    card_index("75b39a67-6720-482f-935a-c142ca0f7891")
}

#[test]
fn seed_the_land_creates_snake_for_whichever_player_had_a_land_enter() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[seed_the_land()])
        .hand(0, &[forest()])
        .hand(1, &[island()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // P0 plays Forest -> P0 gets a 1/1 green Snake token.
    let p0_land = in_hand(&engine, p0, forest()).unwrap();
    engine
        .apply(p0, PlayerAction::PlayLand { card: p0_land })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    let p0_tokens = tokens_of(&engine, p0);
    assert_eq!(p0_tokens.len(), 1);
    assert_eq!(pt(&engine, p0_tokens[0]), (1, 1));
    assert!(tokens_of(&engine, p1).is_empty());

    // P1 plays Island on Turn 2 -> P1 gets a 1/1 green Snake token, P0 stays at 1.
    next_turn_main(&mut engine, p1);
    let p1_land = in_hand(&engine, p1, island()).unwrap();
    engine
        .apply(p1, PlayerAction::PlayLand { card: p1_land })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(tokens_of(&engine, p0).len(), 1);
    let p1_tokens = tokens_of(&engine, p1);
    assert_eq!(p1_tokens.len(), 1);
    assert_eq!(pt(&engine, p1_tokens[0]), (1, 1));
}
