//! Glass Casket behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn glass_casket() -> CardIndex {
    card_index("d9167046-7908-4d16-8cc1-3eb02d1ba547")
}

fn grizzly_bears() -> CardIndex {
    card_index("14c8f55d-d177-4c25-a931-ebeb9e6062a0")
}

#[test]
fn glass_casket_exiles_opponent_mv3_or_less_creature_until_it_leaves() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[plains(), plains(), grizzly_bears()])
        .battlefield(1, &[grizzly_bears(), hill_giant(), plains(), plains()])
        .hand(0, &[glass_casket()])
        .hand(1, &[disenchant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let own_bear = on_battlefield(&engine, p0, grizzly_bears()).expect("P0 Bear on board");
    let opp_bear = on_battlefield(&engine, p1, grizzly_bears()).expect("P1 Bear on board");
    let opp_giant = on_battlefield(&engine, p1, hill_giant()).expect("P1 Hill Giant on board");

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, glass_casket());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });

    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseTargets, got {:?}", engine.pending());
    };
    assert!(options.contains(&opp_bear));
    assert!(!options.contains(&opp_giant), "mana value 4 excluded");
    assert!(!options.contains(&own_bear), "your own creature excluded");

    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![opp_bear],
                players: Vec::new(),
            },
        )
        .expect("exile P1 Bear");
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().object(opp_bear).unwrap().zone, Zone::Exile);

    // P1 casts Disenchant on Glass Casket -> Bear returns to P1's battlefield.
    engine
        .apply(p0, PlayerAction::PassPriority)
        .expect("pass priority");
    let casket = on_battlefield(&engine, p0, glass_casket()).expect("Casket on board");
    tap_all_mana(&mut engine, p1);
    cast_with_floating(&mut engine, p1, disenchant());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![casket],
                players: Vec::new(),
            },
        )
        .expect("Disenchant Casket");
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, glass_casket()).is_none());
    assert!(on_battlefield(&engine, p1, grizzly_bears()).is_some());
}
