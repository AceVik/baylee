//! Behavioral tests for Flickerwisp.

#[allow(clippy::wildcard_imports)]
use super::*;

fn flickerwisp() -> CardIndex {
    card_index("b23a3d30-6b8e-4aad-890f-db0c3af43ace")
}

#[test]
fn flickerwisp_exiles_another_permanent_and_returns_it_at_next_end_step() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[plains(), plains(), plains()])
        .battlefield(1, &[llanowar_elves()])
        .hand(0, &[flickerwisp()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let opp_elf = on_battlefield(&engine, p1, llanowar_elves()).expect("opp elf on board");
    cast_from_hand(&mut engine, p0, flickerwisp());

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let wisp = on_battlefield(&engine, p0, flickerwisp()).expect("wisp resolved");
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected ETB target choice");
    };
    assert!(options.contains(&opp_elf));
    assert!(!options.contains(&wisp), "cannot target itself");
    aim_at(&mut engine, p0, opp_elf);
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p1, llanowar_elves()).is_none());
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(p1))
            .iter()
            .any(|id| engine
                .state()
                .object(*id)
                .is_some_and(|o| o.card.is_some_and(|c| c.index == llanowar_elves())))
    );

    // Delayed trigger fires at Turn 1 End step and returns Elf under owner p1's control.
    pass_until(&mut engine, |e| e.state().turn.number >= 2);
    assert!(on_battlefield(&engine, p1, llanowar_elves()).is_some());
    assert!(on_battlefield(&engine, p0, llanowar_elves()).is_none());
}
