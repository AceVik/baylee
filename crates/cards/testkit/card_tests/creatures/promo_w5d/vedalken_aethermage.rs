#[allow(clippy::wildcard_imports)]
use super::*;

fn vedalken_aethermage() -> CardIndex {
    card_index("271b37b6-b60b-4687-bd82-ecacf3b66cb3")
}

fn sidewinder_sliver() -> CardIndex {
    card_index("de8ccd32-f537-4a11-8dc4-e48836a0b139")
}

#[test]
fn vedalken_aethermage_wizardcycling_tutors_wizard_card() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[island(), island(), island()])
        .hand(0, &[vedalken_aethermage(), prodigal_sorcerer(), forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let non_wizard = hand_to_library_top(&mut engine, p0, forest());
    let wizard = hand_to_library_top(&mut engine, p0, prodigal_sorcerer());

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, vedalken_aethermage(), 0);
    let Pending::ChooseCards {
        options, prompt, ..
    } = engine.pending().clone()
    else {
        panic!("expected SearchLibrary ChooseCards for Wizardcycling");
    };
    assert_eq!(prompt, ChoicePrompt::SearchLibrary);
    assert!(options.contains(&wizard) && !options.contains(&non_wizard));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![wizard],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, vedalken_aethermage()).is_some());
    assert!(in_hand(&engine, p0, prodigal_sorcerer()).is_some());
}

#[test]
fn vedalken_aethermage_flashes_in_to_bounce_target_sliver() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[island(), island()])
        .battlefield(1, &[sidewinder_sliver()])
        .hand(0, &[vedalken_aethermage()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    let sliver = on_battlefield(&engine, p1, sidewinder_sliver()).expect("Sliver out");
    engine.apply(p1, PlayerAction::PassPriority).unwrap();

    cast_from_hand(&mut engine, p0, vedalken_aethermage());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseTargets for ETB Sliver bounce");
    };
    assert!(options.contains(&sliver));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![sliver],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, vedalken_aethermage()).is_some());
    assert!(in_hand(&engine, p1, sidewinder_sliver()).is_some());
}
