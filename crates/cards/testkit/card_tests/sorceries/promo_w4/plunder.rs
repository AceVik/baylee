//! `cards/sorceries/promo_w4/plunder.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "8a515f67-f868-494b-8bd7-de63fe14477b"
fn plunder() -> CardIndex {
    card_index("8a515f67-f868-494b-8bd7-de63fe14477b")
}

/// `Plunder` (`{4}{R}`, Suspend 4—`{1}{R}`): destroys target artifact or land
/// (excluding creatures) when cast from hand or after four suspend upkeeps.
#[test]
fn plunder_destroys_artifact_or_land_from_hand_and_suspend() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);

    // Case 1: cast from hand for {4}{R}; verify creatures are excluded.
    let mut cast = Duel::new(SEED, mountain())
        .at_revision(baylee_core::preset::RULES_REVISION)
        .battlefield(
            0,
            &[mountain(), mountain(), mountain(), mountain(), mountain()],
        )
        .battlefield(1, &[sol_ring(), plains(), index::GRIZZLY_BEARS])
        .hand(0, &[plunder()])
        .start();
    keep_mulligans(&mut cast);
    reach_main_phase(&mut cast, p0);

    let ring = on_battlefield(&cast, p1, sol_ring()).unwrap();
    let p1_plains = on_battlefield(&cast, p1, plains()).unwrap();
    let bears = on_battlefield(&cast, p1, index::GRIZZLY_BEARS).unwrap();

    cast_from_hand(&mut cast, p0, plunder());
    let Pending::ChooseTargets { options, .. } = cast.pending().clone() else {
        panic!(
            "expected target choice for Plunder, got {:?}",
            cast.pending()
        );
    };
    assert!(options.contains(&ring) && options.contains(&p1_plains));
    assert!(
        !options.contains(&bears),
        "nonartifact creatures cannot be targeted by Plunder"
    );
    cast.apply(
        p0,
        PlayerAction::ChooseTargets {
            objects: vec![ring],
            players: vec![],
        },
    )
    .unwrap();
    pass_until(&mut cast, stack_is_empty);

    assert!(in_graveyard(&cast, p1, sol_ring()).is_some());

    // Case 2: suspend for {1}{R} with 4 time counters -> destroys P1's Plains on turn 9.
    let mut susp = Duel::new(SEED, mountain())
        .at_revision(baylee_core::preset::RULES_REVISION)
        .battlefield(0, &[mountain(), mountain()])
        .battlefield(1, &[plains()])
        .hand(0, &[plunder()])
        .start();
    keep_mulligans(&mut susp);
    reach_main_phase(&mut susp, p0);

    let card = in_hand(&susp, p0, plunder()).unwrap();
    let s_plains = on_battlefield(&susp, p1, plains()).unwrap();
    tap_all_mana(&mut susp, p0);
    susp.apply(p0, PlayerAction::Suspend { card }).unwrap();
    assert_eq!(susp.state().object(card).unwrap().zone, Zone::Exile);
    assert_eq!(counters_on(&susp, card, CounterKind::Time), 4);
    for _ in 0..3 {
        assert!(walk_to_own_main(&mut susp, p1));
        assert!(walk_to_own_main(&mut susp, p0));
    }

    accept_free_cast(&mut susp, p0);
    pass_until(&mut susp, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    assert_eq!(
        susp.state().turn.number,
        9,
        "casts on P0's fourth upkeep after suspension"
    );
    aim_at(&mut susp, p0, s_plains);
    pass_until(&mut susp, stack_is_empty);

    assert!(in_graveyard(&susp, p1, plains()).is_some());
    assert_eq!(susp.state().object(card).unwrap().zone, Zone::Graveyard);
}
