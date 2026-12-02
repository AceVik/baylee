#[allow(clippy::wildcard_imports)]
use super::*;

fn battered_golem() -> CardIndex {
    card_index("066dfefd-eef5-4c81-8e8a-310bac01674f")
}

#[test]
fn battered_golem_stays_tapped_at_untap_and_untaps_optionally_on_artifact_entry() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[battered_golem()])
        .hand(0, &[ornithopter()])
        .hand(1, &[ornithopter()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let golem = on_battlefield(&engine, p0, battered_golem()).unwrap();
    let _ = attack_and_collect_blocks(&mut engine, golem, p1);
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    assert!(is_tapped(&engine, golem));
    assert_eq!(legends_kit::life(&engine, p1), 17);

    // Opponent casts Ornithopter -> triggers "you may untap"; declining leaves Golem tapped.
    reach_their_main_phase(&mut engine, p1);
    cast_from_hand(&mut engine, p1, ornithopter());
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::YesNo { player, .. } if *player == p0),
    );
    engine.apply(p0, PlayerAction::YesNo(false)).unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(is_tapped(&engine, golem), "declining keeps Golem tapped");

    // On P0's own next main phase, Golem did NOT untap during the untap step.
    assert!(walk_to_own_main(&mut engine, p0));
    assert!(
        is_tapped(&engine, golem),
        "does not untap during controller's untap step"
    );

    // P0 casts Ornithopter -> accepting "you may untap" untaps Battered Golem.
    cast_from_hand(&mut engine, p0, ornithopter());
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::YesNo { player, .. } if *player == p0),
    );
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(
        !is_tapped(&engine, golem),
        "accepting untaps Battered Golem when an artifact enters"
    );
}
