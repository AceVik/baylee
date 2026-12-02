//! Behavioral tests for Nettle Sentinel.

#[allow(clippy::wildcard_imports)]
use super::*;

fn nettle_sentinel() -> CardIndex {
    card_index("5c367b7d-3cb4-45db-b836-dad953efce15")
}

#[test]
fn nettle_sentinel_stays_tapped_during_untap_and_untaps_on_green_spell() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[nettle_sentinel(), forest()])
        .hand(0, &[giant_growth()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let sentinel = on_battlefield(&engine, p0, nettle_sentinel()).expect("sentinel on board");
    assert_eq!(pt(&engine, sentinel), (2, 2));

    let _ = attack_and_collect_blocks(&mut engine, sentinel, p1);
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert!(is_tapped(&engine, sentinel));

    // Advance through p0's next untap step: Sentinel does not untap normally.
    pass_until(&mut engine, |e| {
        e.state().turn.number >= 3
            && e.state().turn.phase == Phase::FirstMain
            && e.state().turn.active == p0
            && matches!(e.pending(), Pending::Priority { .. })
    });
    assert!(is_tapped(&engine, sentinel));

    // Casting a green spell lets you untap Nettle Sentinel.
    cast_from_hand(&mut engine, p0, giant_growth());
    aim_at(&mut engine, p0, sentinel);
    pass_until(&mut engine, stack_is_empty);

    assert!(!is_tapped(&engine, sentinel));
}
