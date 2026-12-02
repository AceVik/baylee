#[allow(clippy::wildcard_imports)]
use super::*;

fn kitsune_dawnblade() -> CardIndex {
    card_index("cd954a2a-5799-4c65-af8a-47adb1ce5e91")
}

#[test]
fn kitsune_dawnblade_taps_on_etb_and_gets_bushido_in_combat() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[plains(), plains(), plains(), plains(), plains()])
        .battlefield(1, &[grizzly_bears(), grizzly_bears()])
        .hand(0, &[kitsune_dawnblade()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let drakes: Vec<ObjectId> = engine
        .state()
        .battlefield_seen()
        .filter(|&id| {
            engine.state().object(id).is_some_and(|o| {
                o.controller == p1 && o.card.is_some_and(|c| c.index == grizzly_bears())
            })
        })
        .collect();
    assert_eq!(drakes.len(), 2);

    cast_from_hand(&mut engine, p0, kitsune_dawnblade());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![drakes[0]],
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

    assert!(is_tapped(&engine, drakes[0]));
    assert!(!is_tapped(&engine, drakes[1]));

    // Advance to p1's turn, attack with untapped Wind Drake, block with Dawnblade (3/4).
    reach_their_main_phase(&mut engine, p1);
    let dawnblade = on_battlefield(&engine, p0, kitsune_dawnblade()).expect("Dawnblade out");
    let offered = attack_and_collect_blocks(&mut engine, drakes[1], p0);
    assert!(offered.iter().any(|b| b.blocker == dawnblade));
    engine
        .apply(
            p0,
            PlayerAction::DeclareBlockers {
                blockers: vec![(dawnblade, drakes[1])],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });

    assert_eq!(
        pt(&engine, dawnblade),
        (3, 4),
        "Bushido 1 granted +1/+1 UEOET"
    );
    assert!(in_graveyard(&engine, p1, grizzly_bears()).is_some());
}
