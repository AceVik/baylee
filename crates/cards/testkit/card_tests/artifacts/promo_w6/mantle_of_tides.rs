//! Mantle of Tides behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn mantle_of_tides() -> CardIndex {
    card_index("56a80bd3-b81b-428d-96e1-f03ab6199cf3")
}

fn benalish_hero() -> CardIndex {
    card_index("4c81cfb7-8765-4e28-ae33-4287fa9a86cc")
}

fn divination() -> CardIndex {
    card_index("273b339c-964b-4a18-8eb5-ceb8abcdfd9e")
}

#[test]
fn mantle_of_tides_auto_attaches_on_second_draw_and_pumps_equipped() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[
                mantle_of_tides(),
                benalish_hero(),
                island(),
                island(),
                island(),
            ],
        )
        .hand(0, &[divination()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Advance to Turn 3 so draw-step card counts as 1st draw this turn.
    assert!(walk_to_own_main(&mut engine, p0));

    let mantle = on_battlefield(&engine, p0, mantle_of_tides()).expect("Mantle on board");
    let hero = on_battlefield(&engine, p0, benalish_hero()).expect("Hero on board");
    assert_eq!(engine.state().object(mantle).unwrap().attached_to, None);

    // First draw from Divination is 2nd card drawn this turn -> Mantle attaches for free.
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, divination());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![hero],
                players: Vec::new(),
            },
        )
        .expect("attach Mantle on 2nd draw");
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().object(mantle).unwrap().attached_to,
        Some(hero)
    );
    assert_eq!(pt(&engine, hero), (2, 3), "1/1 + 1/+2");
}
