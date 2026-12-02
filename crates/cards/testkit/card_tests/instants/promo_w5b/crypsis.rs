//! `Crypsis` — `{1}{U}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn crypsis() -> CardIndex {
    card_index("6077e650-32f9-4954-8286-9c8a3f3227ae")
}

/// Oracle: "Target creature you control gains protection from creatures your opponents control until end of turn. Untap it."
#[test]
fn crypsis_untaps_your_creature_and_grants_protection_from_opponent_creatures() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .hand(0, &[crypsis()])
        .battlefield(0, &[island(), island(), index::HILL_GIANT])
        .battlefield(1, &[index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let giant = on_battlefield(&engine, p0, index::HILL_GIANT).unwrap();
    let opp_bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();

    partials_w1b_kit::declare_attack(&mut engine, &[giant], p1);
    assert!(is_tapped(&engine, giant));

    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );
    cast_from_hand(&mut engine, p0, crypsis());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected target choice, got {:?}", engine.pending());
    };
    assert_eq!(options, vec![giant]);
    assert!(!options.contains(&opp_bears));
    aim_at(&mut engine, p0, giant);
    pass_until(&mut engine, stack_is_empty);

    assert!(!is_tapped(&engine, giant), "Crypsis untapped the attacker");

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    assert!(
        engine
            .apply(
                p1,
                PlayerAction::DeclareBlockers {
                    blockers: vec![(opp_bears, giant)],
                },
            )
            .is_err(),
        "opponent's Bear cannot block creature with protection from opponents' creatures"
    );
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| e.state().turn.phase == Phase::SecondMain);
    assert_eq!(life_of(&engine, p1), 17);

    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);
    partials_w1b_kit::declare_attack(&mut engine, &[giant], p1);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(opp_bears, giant)],
            },
        )
        .expect("protection wore off so Bear can block next turn");
}
