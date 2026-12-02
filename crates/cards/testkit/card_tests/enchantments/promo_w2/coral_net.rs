//! `cards/2002/src/tor/coral_net.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn coral_net() -> CardIndex {
    card_index("20b8911e-6701-485c-ac62-2b3cc79ec288")
}

/// `Coral Net` ({U}, Enchantment — Aura):
/// Enchants only a green or white creature; enchanted creature's upkeep
/// trigger sacrifices it unless its controller discards a card.
#[test]
fn coral_net_enchants_green_or_white_and_requires_discard_at_upkeep() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[island()])
        .battlefield(1, &[grizzly_bears(), gray_ogre()])
        .hand(0, &[coral_net()])
        .hand(1, &[forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    let ogre = on_battlefield(&engine, p1, gray_ogre()).unwrap();
    let p1_forest = in_hand(&engine, p1, forest()).unwrap();

    cast_from_hand(&mut engine, p0, coral_net());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&bears));
    assert!(!options.contains(&ogre), "red creature cannot be enchanted");
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![bears],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // P1's Turn 1 upkeep: accepts MayDo and discards Forest -> Grizzly Bears survives.
    pass_until(&mut engine, |e| {
        e.state().turn.active == p1
            && matches!(
                e.pending(),
                Pending::YesNo {
                    player,
                    prompt: YesNoPrompt::MayDo,
                    ..
                } if *player == p1
            )
    });
    engine.apply(p1, PlayerAction::YesNo(true)).unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == p1),
    );
    engine
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![p1_forest],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p1, forest()).is_some());
    assert!(on_battlefield(&engine, p1, grizzly_bears()).is_some());

    // P1's Turn 2 upkeep: declines MayDo -> Grizzly Bears is sacrificed and Coral Net falls off.
    pass_until(&mut engine, |e| {
        e.state().turn.active == p1
            && matches!(
                e.pending(),
                Pending::YesNo {
                    player,
                    prompt: YesNoPrompt::MayDo,
                    ..
                } if *player == p1
            )
    });
    engine.apply(p1, PlayerAction::YesNo(false)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, grizzly_bears()).is_some());
    assert!(in_graveyard(&engine, p0, coral_net()).is_some());
}
