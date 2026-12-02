#[allow(clippy::wildcard_imports)]
use super::*;

fn voidmage_husher() -> CardIndex {
    card_index("cdb1f944-a5ac-4683-a4eb-eebb82feea8d")
}

#[test]
fn voidmage_husher_counters_activated_ability_and_bounces_on_spell_cast() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[island(), island(), island(), island(), island()])
        .battlefield(1, &[prodigal_sorcerer()])
        .hand(0, &[voidmage_husher(), unsummon()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    let prodigal = on_battlefield(&engine, p1, prodigal_sorcerer()).expect("Prodigal out");
    activate(&mut engine, p1, prodigal_sorcerer(), 0);
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p0],
            },
        )
        .unwrap();
    engine.apply(p1, PlayerAction::PassPriority).unwrap();

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, voidmage_husher());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseTargets for ETB counter ability");
    };
    assert_eq!(options.len(), 1);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: options,
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().players[0].life, 20);
    assert!(on_battlefield(&engine, p0, voidmage_husher()).is_some());

    cast_with_floating(&mut engine, p0, unsummon());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![prodigal],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::MayDo,
                ..
            }
        )
    });
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_hand(&engine, p0, voidmage_husher()).is_some());
    assert!(in_hand(&engine, p1, prodigal_sorcerer()).is_some());
}
