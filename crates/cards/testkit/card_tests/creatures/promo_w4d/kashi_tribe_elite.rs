#[allow(clippy::wildcard_imports)]
use super::*;

fn kashi_tribe_elite() -> CardIndex {
    card_index("dac9bbfc-62e9-42a9-8ad6-2530ba47b990")
}

fn sosuke_son_of_seshiro() -> CardIndex {
    card_index("54856e0f-3264-4f56-a7e0-0160a7b07e3d")
}

#[test]
fn kashi_tribe_elite_grants_legendary_snake_shroud_and_freezes_damaged_blocker() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[kashi_tribe_elite(), sosuke_son_of_seshiro()])
        .battlefield(1, &[gray_ogre(), mountain()])
        .hand(1, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elite = on_battlefield(&engine, p0, kashi_tribe_elite()).expect("Elite out");
    let sosuke = on_battlefield(&engine, p0, sosuke_son_of_seshiro()).expect("Sosuke out");
    let ogre = on_battlefield(&engine, p1, gray_ogre()).expect("Ogre out");
    assert_eq!(pt(&engine, elite), (3, 3));
    assert!(keywords(&engine, sosuke).contains(KeywordSet::SHROUD));
    assert!(!keywords(&engine, elite).contains(KeywordSet::SHROUD));

    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    cast_from_hand(&mut engine, p1, lightning_bolt());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseTargets");
    };
    assert!(
        !options.contains(&sosuke) && options.contains(&elite),
        "Legendary Snake has shroud while nonlegendary Snake does not: {options:?}"
    );
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![ogre],
                players: vec![],
            },
        )
        .unwrap();
    // Lightning Bolt resolves cleanly on Ogre.
    pass_until(&mut engine, stack_is_empty);
}

#[test]
fn kashi_tribe_elite_taps_damaged_creature_and_keeps_it_tapped_past_next_untap() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[kashi_tribe_elite()])
        .battlefield(1, &[baylee_core::generated::index::AZURE_DRAKE])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elite = on_battlefield(&engine, p0, kashi_tribe_elite()).expect("Elite out");
    let bear =
        on_battlefield(&engine, p1, baylee_core::generated::index::AZURE_DRAKE).expect("Giant out");

    let offered = attack_and_collect_blocks(&mut engine, elite, p1);
    assert!(offered.iter().any(|b| b.blocker == bear));
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(bear, elite)],
            },
        )
        .unwrap();

    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert!(on_battlefield(&engine, p0, kashi_tribe_elite()).is_some());
    assert!(on_battlefield(&engine, p1, baylee_core::generated::index::AZURE_DRAKE).is_some());
    assert!(
        is_tapped(&engine, bear),
        "combat damage trigger tapped Bear"
    );

    reach_their_main_phase(&mut engine, p1);
    assert!(
        is_tapped(&engine, bear),
        "Bear does not untap during controller's next untap step"
    );
}
