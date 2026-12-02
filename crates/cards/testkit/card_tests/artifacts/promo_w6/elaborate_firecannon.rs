//! Elaborate Firecannon behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn elaborate_firecannon() -> CardIndex {
    card_index("6e61ae7b-f2e8-421c-870b-a48c08d07503")
}

#[test]
fn elaborate_firecannon_pings_stays_tapped_and_untaps_on_upkeep_discard() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                elaborate_firecannon(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .hand(0, &[mountain(), forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let cannon = on_battlefield(&engine, p0, elaborate_firecannon()).expect("Cannon on board");
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, elaborate_firecannon(), 1);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: Vec::new(),
                players: vec![p1],
            },
        )
        .expect("target opponent");
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().players[1].life, 18);
    assert!(is_tapped(&engine, cannon));

    // Next own upkeep: Cannon did not untap during untap step; decline discard first -> stays tapped.
    pass_until(&mut engine, |e| {
        e.state().turn.active == p0
            && e.state().turn.step == Step::Upkeep
            && matches!(e.pending(), Pending::ChooseCards { .. })
    });
    assert!(
        is_tapped(&engine, cannon),
        "must not untap during untap step"
    );
    engine
        .apply(p0, PlayerAction::ChooseObjects { objects: vec![] })
        .expect("decline upkeep discard");
    pass_until(&mut engine, stack_is_empty);
    assert!(
        is_tapped(&engine, cannon),
        "declining discard leaves Cannon tapped"
    );

    // Following own upkeep: discard a card -> Cannon untaps.
    pass_until(&mut engine, |e| {
        e.state().turn.active == p0
            && e.state().turn.step == Step::Upkeep
            && matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let discard_choice = match engine.pending().clone() {
        Pending::ChooseCards { options, .. } => options[0],
        other => panic!("expected ChooseCards for discard, got {other:?}"),
    };
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![discard_choice],
            },
        )
        .expect("discard card to untap");
    pass_until(&mut engine, stack_is_empty);
    assert!(!is_tapped(&engine, cannon), "discarding untaps Cannon");
}
