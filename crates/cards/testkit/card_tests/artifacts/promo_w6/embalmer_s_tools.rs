//! Embalmer's Tools behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn embalmer_s_tools() -> CardIndex {
    card_index("5bb4ee32-11c6-4ed4-a071-c3cf48070fff")
}

fn sanitarium_skeleton() -> CardIndex {
    card_index("d09b0648-e324-4a16-b78c-d1849177c04f")
}

fn those_who_serve() -> CardIndex {
    card_index("0ee088dc-c7c7-4f7f-9d1f-be3d79550d95")
}

#[test]
fn embalmer_s_tools_discounts_graveyard_creature_ability_and_taps_zombie_to_mill() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(
            0,
            &[embalmer_s_tools(), those_who_serve(), swamp(), mountain()],
        )
        .hand(0, &[sanitarium_skeleton()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let _ = hand_to_graveyard(&mut engine, p0, sanitarium_skeleton());
    let zombie = on_battlefield(&engine, p0, those_who_serve()).expect("Zombie on board");

    // Sanitarium Skeleton's {2}{B} ability in graveyard costs only {1}{B}.
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, sanitarium_skeleton(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert!(in_hand(&engine, p0, sanitarium_skeleton()).is_some());

    // Tap untapped Zombie you control: Target player mills a card.
    let lib_before = library_size(&engine, p1);
    activate(&mut engine, p0, embalmer_s_tools(), 1);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![zombie],
            },
        )
        .expect("tap Zombie");
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: Vec::new(),
                players: vec![p1],
            },
        )
        .expect("target opponent to mill");
    pass_until(&mut engine, stack_is_empty);

    assert!(is_tapped(&engine, zombie));
    assert_eq!(library_size(&engine, p1), lib_before - 1);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p1)).len(),
        1
    );

    // With no untapped Zombie remaining, ability 1 is not offered.
    let tools = on_battlefield(&engine, p0, embalmer_s_tools()).expect("Tools on board");
    assert!(!ability_offered(&engine, tools, 1));
}
