//! `Churning Eddy` (`TOR`), played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn churning_eddy() -> CardIndex {
    card_index("774e53b2-5aec-43e1-b4fe-8812b8430401")
}

/// `Churning Eddy` requires both a target creature and a target land (cannot be
/// cast without both) and returns both to their owners' hands.
#[test]
fn churning_eddy_bounces_target_creature_and_target_land() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));

    // No creatures on battlefield -> Churning Eddy is not castable.
    let mut no_creature = Duel::new(SEED, island())
        .battlefield(0, &[island(); 4])
        .battlefield(1, &[forest()])
        .hand(0, &[churning_eddy()])
        .start();
    keep_mulligans(&mut no_creature);
    reach_main_phase(&mut no_creature, p0);
    tap_all_mana(&mut no_creature, p0);
    let eddy_unplayable = in_hand(&no_creature, p0, churning_eddy()).unwrap();
    assert!(
        !priority_offer(&no_creature)
            .castable
            .contains(&eddy_unplayable),
        "cannot cast Churning Eddy without a legal creature target"
    );

    // With both a creature and a land -> bounces both to their owners' hands.
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[island(); 4])
        .battlefield(1, &[index::GRIZZLY_BEARS, forest()])
        .hand(0, &[churning_eddy()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bear = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let land = on_battlefield(&engine, p1, forest()).unwrap();

    cast_from_hand(&mut engine, p0, churning_eddy());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!(
            "expected creature target prompt, got {:?}",
            engine.pending()
        );
    };
    assert!(options.contains(&bear) && !options.contains(&land));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bear],
                players: vec![],
            },
        )
        .unwrap();

    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected land target prompt, got {:?}", engine.pending());
    };
    assert!(options.contains(&land) && !options.contains(&bear));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![land],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert_eq!(engine.state().object(bear).unwrap().zone, Zone::Hand);
    assert_eq!(engine.state().object(land).unwrap().zone, Zone::Hand);
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Hand(p1))
            .contains(&bear)
    );
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Hand(p1))
            .contains(&land)
    );
}
