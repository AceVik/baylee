#[allow(clippy::wildcard_imports)]
use super::*;

fn thought_dissector() -> CardIndex {
    card_index("6702fcdb-0b06-4b17-966a-3c5e033c3341")
}

fn activate_dissector(
    engine: &mut Engine<RegistryLookup>,
    p0: PlayerId,
    p1: PlayerId,
    x: u32,
) {
    activate(engine, p0, thought_dissector(), 0);
    let mut saw_player_target = false;
    for _ in 0..8 {
        match engine.pending().clone() {
            Pending::Priority { .. } => break,
            Pending::ChooseNumber { min, .. } => {
                assert_eq!(min, 0, "X can be 0 or more");
                engine.apply(p0, PlayerAction::ChooseNumber(x)).unwrap();
            }
            Pending::ChooseTargets {
                player,
                player_options,
                min,
                max,
                ..
            } => {
                assert_eq!(player, p0);
                assert_eq!((min, max), (1, 1));
                assert!(player_options.contains(&p1));
                assert!(
                    !player_options.contains(&p0),
                    "target opponent excludes controller"
                );
                saw_player_target = true;
                engine
                    .apply(
                        p0,
                        PlayerAction::ChooseTargets {
                            objects: vec![],
                            players: vec![p1],
                        },
                    )
                    .unwrap();
            }
            other => panic!("unexpected pending state while activating: {other:?}"),
        }
    }
    assert!(saw_player_target, "expected target opponent prompt");
}

#[test]
fn thought_dissector_puts_revealed_artifact_under_your_control_and_sacrifices_self() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[thought_dissector(), forest(), forest(), forest()])
        .hand(1, &[island(), ornithopter(), forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Push deepest first so top of P1's library is [forest, ornithopter, island].
    let bottom_island = hand_to_library_top(&mut engine, p1, island());
    let hit_thopter = hand_to_library_top(&mut engine, p1, ornithopter());
    let top_forest = hand_to_library_top(&mut engine, p1, forest());
    let lib_before = library_size(&engine, p1);

    tap_all_mana(&mut engine, p0);
    activate_dissector(&mut engine, p0, p1, 3);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        on_battlefield(&engine, p0, ornithopter()),
        Some(hit_thopter),
        "revealed artifact enters battlefield under your control"
    );
    assert!(on_battlefield(&engine, p1, ornithopter()).is_none());
    assert!(on_battlefield(&engine, p0, thought_dissector()).is_none());
    assert!(in_graveyard(&engine, p0, thought_dissector()).is_some());
    assert_eq!(in_graveyard(&engine, p1, forest()), Some(top_forest));
    assert_eq!(library_size(&engine, p1), lib_before - 2);
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Library(p1))
            .contains(&bottom_island)
    );
}

#[test]
fn thought_dissector_stays_when_no_artifact_is_revealed_within_x() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[thought_dissector(), forest(), forest()])
        .hand(1, &[ornithopter(), island(), forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let buried_thopter = hand_to_library_top(&mut engine, p1, ornithopter());
    let second_island = hand_to_library_top(&mut engine, p1, island());
    let top_forest = hand_to_library_top(&mut engine, p1, forest());
    let lib_before = library_size(&engine, p1);

    tap_all_mana(&mut engine, p0);
    activate_dissector(&mut engine, p0, p1, 2);
    pass_until(&mut engine, stack_is_empty);

    let dissector = on_battlefield(&engine, p0, thought_dissector()).unwrap();
    assert!(is_tapped(&engine, dissector));
    assert!(in_graveyard(&engine, p0, thought_dissector()).is_none());
    assert!(on_battlefield(&engine, p0, ornithopter()).is_none());
    assert_eq!(in_graveyard(&engine, p1, forest()), Some(top_forest));
    assert_eq!(in_graveyard(&engine, p1, island()), Some(second_island));
    assert_eq!(library_size(&engine, p1), lib_before - 2);
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Library(p1))
            .contains(&buried_thopter)
    );
}
