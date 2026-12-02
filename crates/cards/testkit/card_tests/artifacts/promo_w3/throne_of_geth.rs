#[allow(clippy::wildcard_imports)]
use super::*;

fn throne_of_geth() -> CardIndex {
    card_index("5a5f39ab-21b4-415f-aa1f-d8fad420d372")
}

fn pentad_prism() -> CardIndex {
    card_index("72e8d67a-41e6-4074-bcbd-b54ead995237")
}

fn decimator_web() -> CardIndex {
    card_index("eeabf42a-b1ac-4579-b82a-aabf9052ec20")
}

#[test]
fn throne_of_geth_sacrifices_artifact_to_proliferate_permanents_and_poison() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                throne_of_geth(),
                decimator_web(),
                ornithopter(),
                plains(),
                island(),
                forest(),
                forest(),
            ],
        )
        .hand(0, &[pentad_prism()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Cast Pentad Prism with {W}{U} -> 2 charge counters; activate Decimator Web ({4}) -> 1 poison on P1.
    let p0_plains = on_battlefield(&engine, p0, plains()).unwrap();
    let p0_island = on_battlefield(&engine, p0, island()).unwrap();
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: p0_plains })
        .unwrap();
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: p0_island })
        .unwrap();
    cast_with_floating(&mut engine, p0, pentad_prism());
    pass_until(&mut engine, stack_is_empty);

    let prism = on_battlefield(&engine, p0, pentad_prism()).unwrap();
    let thopter = on_battlefield(&engine, p0, ornithopter()).unwrap();
    assert_eq!(counters_on(&engine, prism, CounterKind::Charge), 2);

    assert!(walk_to_own_main(&mut engine, p0));
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, decimator_web(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[1].poison, 1);

    // Activate Throne of Geth: sacrifice Ornithopter -> proliferate Pentad Prism and P1's poison.
    activate(&mut engine, p0, throne_of_geth(), 0);
    assert!(matches!(engine.pending(), Pending::ChooseCards { .. }));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![thopter],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::Proliferate,
                ..
            }
        )
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![prism],
            },
        )
        .unwrap();
    assert!(matches!(
        engine.pending(),
        Pending::YesNo {
            prompt: YesNoPrompt::ProliferatePlayer { player },
            ..
        } if *player == p1
    ));
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, ornithopter()).is_some());
    assert_eq!(counters_on(&engine, prism, CounterKind::Charge), 3);
    assert_eq!(engine.state().players[1].poison, 2);
}
