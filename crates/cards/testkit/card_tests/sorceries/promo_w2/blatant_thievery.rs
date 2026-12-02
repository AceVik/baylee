//! `Blatant Thievery` (`ONS`), played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn blatant_thievery() -> CardIndex {
    card_index("8bb51dd2-cc62-48ea-ae8e-52351073a8c9")
}

/// `Blatant Thievery` targets a permanent controlled by each opponent (never
/// your own permanents) and permanently changes its controller to you.
#[test]
fn blatant_thievery_permanently_steals_opponents_permanent() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[
                island(),
                island(),
                island(),
                island(),
                island(),
                island(),
                island(),
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(1, &[sol_ring(), index::HILL_GIANT])
        .hand(0, &[blatant_thievery()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let own_bear = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let opp_giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();
    let opp_ring = on_battlefield(&engine, p1, sol_ring()).unwrap();

    cast_from_hand(&mut engine, p0, blatant_thievery());
    let Pending::ChooseTargets {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected ChooseTargets, got {:?}", engine.pending());
    };
    assert_eq!((player, min, max), (p0, 1, 1));
    assert!(options.contains(&opp_giant) && options.contains(&opp_ring));
    assert!(
        !options.contains(&own_bear),
        "must only target permanents controlled by opponents"
    );

    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![opp_giant],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert_eq!(engine.state().object(opp_giant).unwrap().controller, p0);
    assert_eq!(engine.state().object(opp_ring).unwrap().controller, p1);

    // Control change is indefinite and persists into the opponent's turn.
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(engine.state().object(opp_giant).unwrap().controller, p0);
}
