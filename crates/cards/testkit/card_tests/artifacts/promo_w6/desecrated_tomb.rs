//! Desecrated Tomb behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn desecrated_tomb() -> CardIndex {
    card_index("07ff619a-21ee-44b6-b666-ceab4a78096a")
}

fn crook_of_condemnation() -> CardIndex {
    card_index("afc8df6d-7291-400e-b768-0c0c3e3fdc32")
}

fn sanitarium_skeleton() -> CardIndex {
    card_index("d09b0648-e324-4a16-b78c-d1849177c04f")
}

#[test]
fn desecrated_tomb_creates_one_bat_per_leave_event_only_for_your_creatures() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(
            0,
            &[
                desecrated_tomb(),
                crook_of_condemnation(),
                swamp(),
                swamp(),
                swamp(),
                swamp(),
            ],
        )
        .hand(0, &[sanitarium_skeleton(), llanowar_elves(), ornithopter()])
        .hand(1, &[hill_giant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let _ = hand_to_graveyard(&mut engine, p0, sanitarium_skeleton());
    let _ = hand_to_graveyard(&mut engine, p0, llanowar_elves());
    let _ = hand_to_graveyard(&mut engine, p0, ornithopter());
    let opp_giant = hand_to_graveyard(&mut engine, p1, hill_giant());

    // Opponents' creature leaving their graveyard does not trigger your Tomb.
    let one_swamp = on_battlefield(&engine, p0, swamp()).expect("a Swamp");
    tap_mana_where(&mut engine, p0, |id| id == one_swamp);
    activate(&mut engine, p0, crook_of_condemnation(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![opp_giant],
                players: Vec::new(),
            },
        )
        .expect("exile opponent creature");
    pass_until(&mut engine, stack_is_empty);
    assert!(tokens_of(&engine, p0).is_empty());

    // Returning your Sanitarium Skeleton from graveyard to hand creates 1 Bat token.
    assert!(walk_to_own_main(&mut engine, p0));
    let three_swamps: Vec<ObjectId> = all_on_battlefield(&engine, p0, swamp())
        .into_iter()
        .take(3)
        .collect();
    tap_mana_where(&mut engine, p0, |id| three_swamps.contains(&id));
    activate(&mut engine, p0, sanitarium_skeleton(), 0);
    pass_until(&mut engine, stack_is_empty);

    let bats = tokens_of(&engine, p0);
    assert_eq!(bats.len(), 1);
    let bat = engine.state().object(bats[0]).expect("Bat token");
    assert_eq!(pt(&engine, bats[0]), (1, 1));
    assert!(keywords(&engine, bats[0]).contains(KeywordSet::FLYING));
    assert_eq!(
        bat.characteristics().colors,
        baylee_core::color::ColorSet::from_slice(&[baylee_core::color::Color::Black])
    );
    assert!(
        bat.characteristics()
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::BAT)
    );

    // Two creature cards leaving your graveyard at once create only one additional Bat.
    let last_swamp: Vec<ObjectId> = all_on_battlefield(&engine, p0, swamp())
        .into_iter()
        .filter(|id| !is_tapped(&engine, *id))
        .take(1)
        .collect();
    tap_mana_where(&mut engine, p0, |id| last_swamp.contains(&id));
    activate(&mut engine, p0, crook_of_condemnation(), 1);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(tokens_of(&engine, p0).len(), 2);
}
