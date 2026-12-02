//! Behavioral tests for Razorfin Abolisher.

#[allow(clippy::wildcard_imports)]
use super::*;

fn razorfin_abolisher() -> CardIndex {
    card_index("38a2ded4-77c5-4d2b-b411-7dca8108aa02")
}

fn noxious_hatchling() -> CardIndex {
    card_index("36072943-7823-434d-b898-f0a2c4e00af2")
}

#[test]
fn razorfin_abolisher_bounces_only_creatures_with_counters() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[razorfin_abolisher(), island(), island()])
        .battlefield(1, &[gray_ogre(), swamp(), swamp(), swamp(), swamp()])
        .hand(1, &[noxious_hatchling()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Turn 2: Opponent casts Noxious Hatchling so it sits on board with 4 -1/-1 counters.
    reach_their_main_phase(&mut engine, p1);
    cast_from_hand(&mut engine, p1, noxious_hatchling());
    pass_until(&mut engine, stack_is_empty);

    pass_until(&mut engine, |e| {
        e.state().turn.number >= 3
            && e.state().turn.phase == Phase::FirstMain
            && e.state().turn.active == p0
            && matches!(e.pending(), Pending::Priority { .. })
    });

    let opp_hatch = on_battlefield(&engine, p1, noxious_hatchling()).expect("hatchling on board");
    let opp_ogre = on_battlefield(&engine, p1, gray_ogre()).expect("ogre without counters");

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, razorfin_abolisher(), 0);
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected target choice");
    };
    assert!(options.contains(&opp_hatch));
    assert!(!options.contains(&opp_ogre), "ogre has no counters");

    aim_at(&mut engine, p0, opp_hatch);
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p1, noxious_hatchling()).is_none());
    assert!(in_hand(&engine, p1, noxious_hatchling()).is_some());
}
