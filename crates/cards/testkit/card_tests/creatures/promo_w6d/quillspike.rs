//! Behavioral tests for Quillspike.

#[allow(clippy::wildcard_imports)]
use super::*;

fn quillspike() -> CardIndex {
    card_index("b8c748ed-7ba2-4f92-a9de-5080382c2fc2")
}

fn noxious_hatchling() -> CardIndex {
    card_index("36072943-7823-434d-b898-f0a2c4e00af2")
}

#[test]
fn quillspike_removes_minus_counter_from_your_creature_only_for_plus_three() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(
            0,
            &[quillspike(), forest(), swamp(), swamp(), swamp(), swamp()],
        )
        .battlefield(1, &[forest(), forest(), forest(), forest()])
        .hand(0, &[noxious_hatchling()])
        .hand(1, &[noxious_hatchling()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Cast p0's Noxious Hatchling (enters with 4 -1/-1 counters) using the 4 Swamps.
    for land in all_on_battlefield(&engine, p0, swamp()) {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: land })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, noxious_hatchling());
    pass_until(&mut engine, stack_is_empty);

    // Opponent casts their own Noxious Hatchling on Turn 2.
    reach_their_main_phase(&mut engine, p1);
    cast_from_hand(&mut engine, p1, noxious_hatchling());
    pass_until(&mut engine, stack_is_empty);

    // On p0's Turn 3, Quillspike removes 1 -1/-1 counter from p0's Hatchling (never p1's).
    pass_until(&mut engine, |e| {
        e.state().turn.number >= 3
            && e.state().turn.phase == Phase::FirstMain
            && e.state().turn.active == p0
            && matches!(e.pending(), Pending::Priority { .. })
    });

    let spike = on_battlefield(&engine, p0, quillspike()).expect("quillspike on board");
    let own_hatch = on_battlefield(&engine, p0, noxious_hatchling()).expect("own hatchling");
    let opp_hatch = on_battlefield(&engine, p1, noxious_hatchling()).expect("opp hatchling");

    let fst = on_battlefield(&engine, p0, forest()).expect("forest on board");
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: fst })
        .unwrap();
    activate(&mut engine, p0, quillspike(), 0);
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("expected counter removal choice");
    };
    assert!(options.contains(&own_hatch));
    assert!(!options.contains(&opp_hatch), "cannot pay from opponent");

    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![own_hatch],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(counters_on(&engine, own_hatch, CounterKind::M1M1), 3);
    assert_eq!(pt(&engine, spike), (4, 4));

    pass_until(&mut engine, |e| e.state().turn.number >= 4);
    assert_eq!(pt(&engine, spike), (1, 1));
}
