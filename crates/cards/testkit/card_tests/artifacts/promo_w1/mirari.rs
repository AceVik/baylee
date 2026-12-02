#[allow(clippy::wildcard_imports)]
use super::*;

fn mirari() -> CardIndex {
    card_index("8f6a2fce-719e-4745-80d3-aabce5c9bafa")
}

#[test]
fn mirari_pays_three_to_copy_and_retarget_or_declines_without_copying() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                mirari(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .hand(0, &[lightning_bolt(), lightning_bolt(), ornithopter()])
        .battlefield(1, &[gray_ogre(), mountain()])
        .hand(1, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ogre = on_battlefield(&engine, p1, gray_ogre()).unwrap();
    let mut mountains = all_on_battlefield(&engine, p0, mountain());

    // 1) Cast Lightning Bolt targeting Gray Ogre; pay {3} to Mirari and retarget copy to P1.
    for _ in 0..4 {
        let m = mountains.pop().unwrap();
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: m })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, lightning_bolt());
    let _ = aim_at(&mut engine, p0, ogre);
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                player,
                prompt: YesNoPrompt::PayTax { mana: 3 },
                ..
            } if *player == p0
        )
    });
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();

    // Retarget the copy to opponent P1 while original still targets Gray Ogre.
    assert!(matches!(engine.pending(), Pending::ChooseTargets { .. }));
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

    assert!(in_graveyard(&engine, p1, gray_ogre()).is_some());
    assert_eq!(legends_kit::life(&engine, p1), 17);

    // 2) Cast second Lightning Bolt targeting P1, decline Mirari {3} -> only 3 damage dealt.
    for _ in 0..4 {
        let m = mountains.pop().unwrap();
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: m })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, lightning_bolt());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                player,
                prompt: YesNoPrompt::PayTax { mana: 3 },
                ..
            } if *player == p0
        )
    });
    engine.apply(p0, PlayerAction::YesNo(false)).unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(legends_kit::life(&engine, p1), 14);
    assert_eq!(legends_kit::pool_total(&engine, p0), 3);

    // 3) Casting a creature does not trigger Mirari.
    cast_with_floating(&mut engine, p0, ornithopter());
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, ornithopter()).is_some());

    // 4) Opponent casting an instant does not trigger P0's Mirari.
    reach_their_main_phase(&mut engine, p1);
    cast_from_hand(&mut engine, p1, lightning_bolt());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p0],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(legends_kit::life(&engine, p0), 17);
}
