//! Vanquisher's Banner behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn vanquisher_s_banner() -> CardIndex {
    card_index("8cf38025-5821-45a0-9483-266353b7e82d")
}

fn benalish_hero() -> CardIndex {
    card_index("4c81cfb7-8765-4e28-ae33-4287fa9a86cc")
}

#[test]
fn vanquishers_banner_pumps_and_draws_on_casting_chosen_creature_type() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                benalish_hero(),
                hill_giant(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
            ],
        )
        .hand(0, &[vanquisher_s_banner(), benalish_hero(), ornithopter()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let board_hero = on_battlefield(&engine, p0, benalish_hero()).expect("Hero on board");
    let giant = on_battlefield(&engine, p0, hill_giant()).expect("Hill Giant on board");

    let five_plains: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(5).collect();
    tap_mana_where(&mut engine, p0, |id| five_plains.contains(&id));
    cast_with_floating(&mut engine, p0, vanquisher_s_banner());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseSubtype { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseSubtype(baylee_core::generated::subtypes::creature::SOLDIER),
        )
        .expect("choose Soldier");
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, board_hero), (2, 2), "Soldier gets +1/+1");
    assert_eq!(pt(&engine, giant), (3, 3), "non-Soldier unchanged");

    // Casting a Soldier creature spell draws a card.
    let lib_before = library_size(&engine, p0);
    let last_plains: Vec<ObjectId> = lands_of(&engine, p0)
        .into_iter()
        .filter(|id| !is_tapped(&engine, *id))
        .collect();
    tap_mana_where(&mut engine, p0, |id| last_plains.contains(&id));
    cast_with_floating(&mut engine, p0, benalish_hero());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(library_size(&engine, p0), lib_before - 1);
    assert_eq!(all_on_battlefield(&engine, p0, benalish_hero()).len(), 2);

    // Casting a non-Soldier creature spell does not draw.
    cast_with_floating(&mut engine, p0, ornithopter());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(library_size(&engine, p0), lib_before - 1);
}
