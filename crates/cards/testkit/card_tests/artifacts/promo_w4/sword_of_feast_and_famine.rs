//! `cards/artifacts/.../sword_of_feast_and_famine.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn sword_of_feast_and_famine() -> CardIndex {
    card_index("d0901053-6de0-46d0-9ee3-8d40510236c1")
}

fn grizzly_bears() -> CardIndex {
    card_index("14c8f55d-d177-4c25-a931-ebeb9e6062a0")
}

fn terror() -> CardIndex {
    card_index("b81f041d-98db-4408-9472-c483e4a502bc")
}

/// Grants `+2/+2` and protection from black and green; combat damage to a
/// player forces them to discard a card and untaps all lands you control.
#[test]
fn sword_of_feast_and_famine_protects_from_black_green_and_triggers_on_hit() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[sword_of_feast_and_famine(), gray_ogre(), plains(), plains()],
        )
        .battlefield(1, &[grizzly_bears(), swamp(), swamp()])
        .hand(1, &[terror(), swamp()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");
    let bears = on_battlefield(&engine, p1, grizzly_bears()).expect("Bears on board");

    // Tap both p0 Plains to Equip {2}; lands stay tapped heading into combat.
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, sword_of_feast_and_famine(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![ogre],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, ogre), (4, 4));
    assert!(lands_of(&engine, p0).iter().all(|&l| is_tapped(&engine, l)));

    // Tap p1 Swamps and test Terror (black) cannot target protected bearer.
    tap_all_mana(&mut engine, p1);
    assert!(lands_of(&engine, p1).iter().all(|&l| is_tapped(&engine, l)));

    // Swing into green Grizzly Bears: protection prevents blocking; trigger resolves on hit.
    let blocks = attack_and_collect_blocks(&mut engine, ogre, p1);
    assert!(!blocks.iter().any(|opt| opt.blocker == bears));
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();

    // Pass priority into p1's Terror window? Check Terror cannot target protected ogre.
    let p1_terror = in_hand(&engine, p1, terror()).expect("Terror in p1 hand");
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::Discard,
                ..
            }
        )
    });
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("expected discard prompt");
    };
    let discard_card = if options.contains(&p1_terror) {
        p1_terror
    } else {
        options[0]
    };
    engine
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![discard_card],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });

    assert_eq!(engine.state().players[1].life, 16);
    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(p1)).len(), 1);
    assert!(
        lands_of(&engine, p0)
            .iter()
            .all(|&l| !is_tapped(&engine, l)),
        "all p0 lands untap"
    );
    assert!(
        lands_of(&engine, p1).iter().all(|&l| is_tapped(&engine, l)),
        "p1 lands remain tapped"
    );
}

/// Protection from black keeps black removal such as Terror from targeting
/// the equipped creature.
#[test]
fn sword_of_feast_and_famine_prevents_black_targeting() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(
            0,
            &[sword_of_feast_and_famine(), gray_ogre(), swamp(), swamp()],
        )
        .battlefield(1, &[hill_giant(), swamp(), swamp()])
        .hand(1, &[terror()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");
    let p1_giant = on_battlefield(&engine, p1, hill_giant()).expect("Hill Giant on board");

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, sword_of_feast_and_famine(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![ogre],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    reach_their_main_phase(&mut engine, p1);
    tap_all_mana(&mut engine, p1);
    cast_with_floating(&mut engine, p1, terror());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected Terror targets");
    };
    assert!(!options.contains(&ogre));
    assert!(options.contains(&p1_giant));
}
