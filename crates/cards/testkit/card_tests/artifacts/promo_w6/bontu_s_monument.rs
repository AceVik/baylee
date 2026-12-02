//! Bontu's Monument behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn bontu_s_monument() -> CardIndex {
    card_index("940ba435-7abc-40f8-a5af-c1c653b3284e")
}

fn carrion_screecher() -> CardIndex {
    card_index("7b813e46-34f6-4918-97a7-a4b2a2464e86")
}

fn benalish_hero() -> CardIndex {
    card_index("4c81cfb7-8765-4e28-ae33-4287fa9a86cc")
}

#[test]
fn bontu_s_monument_discounts_black_creatures_and_drains_on_any_creature_cast() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(
            0,
            &[bontu_s_monument(), swamp(), swamp(), plains(), plains()],
        )
        .hand(0, &[carrion_screecher(), benalish_hero()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Carrion Screecher costs {3}{B}, discounted by {1} to {2}{B}.
    let black_mana: Vec<ObjectId> = all_on_battlefield(&engine, p0, swamp())
        .into_iter()
        .chain(
            all_on_battlefield(&engine, p0, plains())
                .into_iter()
                .take(1),
        )
        .collect();
    tap_mana_where(&mut engine, p0, |id| black_mana.contains(&id));
    cast_with_floating(&mut engine, p0, carrion_screecher());
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, carrion_screecher()).is_some());
    assert_eq!(engine.state().players[1].life, 19);
    assert_eq!(engine.state().players[0].life, 21);

    // Non-black creature pays full {W} (last remaining Plains) and still drains 1.
    let last_plains: Vec<ObjectId> = all_on_battlefield(&engine, p0, plains())
        .into_iter()
        .filter(|id| !is_tapped(&engine, *id))
        .collect();
    assert_eq!(last_plains.len(), 1);
    tap_mana_where(&mut engine, p0, |id| last_plains.contains(&id));
    cast_with_floating(&mut engine, p0, benalish_hero());
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, benalish_hero()).is_some());
    assert_eq!(engine.state().players[1].life, 18);
    assert_eq!(engine.state().players[0].life, 22);
}
