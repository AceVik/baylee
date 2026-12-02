//! `Soul Manipulation` — `{1}{U}{B}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn soul_manipulation() -> CardIndex {
    card_index("419c2ae1-fec7-4c27-a7a0-99f777abb4de")
}

/// Oracle: "Choose one or both —
/// • Counter target creature spell.
/// • Return target creature card from your graveyard to your hand."
#[test]
fn soul_manipulation_can_counter_creature_raise_dead_or_do_both() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .hand(0, &[soul_manipulation(), index::HILL_GIANT])
        .hand(1, &[index::GRIZZLY_BEARS])
        .battlefield(0, &[island(), swamp(), island()])
        .battlefield(1, &[forest(), forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Put Hill Giant into P0's graveyard so both modes have legal targets on P1's turn.
    let giant = in_hand(&engine, p0, index::HILL_GIANT).unwrap();
    bury(&mut engine, &[giant]);

    reach_their_main_phase(&mut engine, p1);
    cast_from_hand(&mut engine, p1, index::GRIZZLY_BEARS);
    let bears_spell = on_stack(&engine, index::GRIZZLY_BEARS).unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );

    // Choose both modes (bitmask 3): first target is creature spell, second is graveyard card.
    cast_from_hand(&mut engine, p0, soul_manipulation());
    let offered = choose_modes(&mut engine, p0, 3);
    assert!(offered.iter().any(|o| o.kind == CastModeKind::Modes(1)));
    assert!(offered.iter().any(|o| o.kind == CastModeKind::Modes(2)));
    assert!(offered.iter().any(|o| o.kind == CastModeKind::Modes(3)));

    aim_at(&mut engine, p0, bears_spell);
    aim_at(&mut engine, p0, giant);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        partials_w1b_kit::zone_of(&engine, bears_spell),
        Zone::Graveyard,
        "Grizzly Bears spell was countered"
    );
    assert_eq!(
        partials_w1b_kit::zone_of(&engine, giant),
        Zone::Hand,
        "Hill Giant was returned from P0's graveyard to P0's hand"
    );
}

/// Mode 1 alone counters a creature spell without requiring a creature card in graveyard.
#[test]
fn soul_manipulation_single_mode_counter_and_noncreature_rejection() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .hand(0, &[soul_manipulation()])
        .hand(1, &[index::SHOCK, index::GRIZZLY_BEARS])
        .battlefield(0, &[island(), swamp(), island()])
        .battlefield(1, &[mountain(), forest(), forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    // Cast Shock AND Grizzly Bears on stack? Or cast Shock first: P0 can't target Shock with Soul Manipulation!
    cast_from_hand(&mut engine, p1, index::SHOCK);
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p0],
            },
        )
        .unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );
    let sm = in_hand(&engine, p0, soul_manipulation()).unwrap();
    let Pending::Priority { legal, .. } = engine.pending() else {
        panic!("expected p0 priority");
    };
    assert!(
        !legal.castable.contains(&sm),
        "with only noncreature Shock on stack and empty graveyard, Soul Manipulation has no legal mode"
    );
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p0), 18);

    // Now P1 casts Grizzly Bears -> Mode 1 is castable and counters it.
    cast_from_hand(&mut engine, p1, index::GRIZZLY_BEARS);
    let bears_spell = on_stack(&engine, index::GRIZZLY_BEARS).unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );
    cast_from_hand(&mut engine, p0, soul_manipulation());
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        choose_modes(&mut engine, p0, 1);
    }
    aim_at(&mut engine, p0, bears_spell);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        partials_w1b_kit::zone_of(&engine, bears_spell),
        Zone::Graveyard
    );
    assert!(on_battlefield(&engine, p1, index::GRIZZLY_BEARS).is_none());
}
