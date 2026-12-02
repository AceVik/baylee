//! `cards/sets/2024-q3/src/mb2/gobland.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn gobland() -> CardIndex {
    card_index("74900080-80a6-4fd8-9557-5f773c0e4bec")
}

#[test]
fn gobland_has_summoning_sickness_cannot_block_and_next_turn_taps_or_attacks() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(6_270, forest())
        .battlefield(1, &[gray_ogre()])
        .hand(0, &[gobland()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ogre = on_battlefield(&engine, p1, gray_ogre()).expect("ogre deployed");
    let card = play_land(&mut engine, p0, gobland());
    assert!(!entered_tapped(&engine, card));
    assert_eq!(pt(&engine, card), (2, 1));
    assert!(keywords(&engine, card).contains(KeywordSet::CANT_BLOCK));

    let chars = engine.state().object(card).unwrap().characteristics();
    assert!(chars.types.contains(TypeSet::LAND));
    assert!(chars.types.contains(TypeSet::CREATURE));
    assert!(chars.colors.contains(baylee_core::color::Color::Red));
    assert!(
        chars
            .subtypes
            .contains(baylee_core::generated::subtypes::land::MOUNTAIN)
    );
    assert!(
        chars
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::GOBLIN)
    );

    // Summoning sickness keeps its intrinsic mana ability offline on entry turn.
    assert!(!priority_offer(&engine).mana_abilities.contains(&card));

    // Cannot block during opponent's combat.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p1),
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(ogre, Defender::Player(p0))],
            },
        )
        .unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseBlockers { player, .. } if *player == p0),
    );
    let Pending::ChooseBlockers { blockers, .. } = engine.pending().clone() else {
        unreachable!("stopped on ChooseBlockers")
    };
    assert!(!blockers.iter().any(|option| option.blocker == card));
    engine
        .apply(p0, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();

    // Next own turn: summoning sickness clears, so it can tap for {R}.
    cross_into_the_next_own_main(&mut engine, p0);
    assert!(priority_offer(&engine).mana_abilities.contains(&card));
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: card })
        .unwrap();
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Red),
        1
    );
    assert!(is_tapped(&engine, card));

    // One turn later, untaps and attacks for 2 combat damage.
    cross_into_the_next_own_main(&mut engine, p0);
    let p1_life_before = engine.state().players[1].life;
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    let Pending::ChooseAttackers { attackers, .. } = engine.pending().clone() else {
        unreachable!("stopped on p0 ChooseAttackers")
    };
    assert!(attackers.contains(&card));
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(card, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseBlockers { player, .. } if *player == p1),
    );
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.active == p0 && matches!(e.state().turn.phase, Phase::SecondMain)
    });
    assert_eq!(engine.state().players[1].life, p1_life_before - 2);
}
