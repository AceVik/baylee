//! Behavioral test for `cards/enchantments/mv_3/oblivion_ring.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn oblivion_ring() -> CardIndex {
    card_index("bd9b9772-f5f9-4c6b-913e-7193bea5d0a7")
}

#[test]
fn oblivion_ring_exiles_nonland_permanent_until_it_leaves_the_battlefield() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[plains(), plains(), plains()])
        .hand(0, &[oblivion_ring()])
        .battlefield(1, &[forest(), forest(), grizzly_bears()])
        .hand(1, &[naturalize()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let opp_land = on_battlefield(&engine, p1, forest()).unwrap();
    let opp_bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();

    cast_from_hand(&mut engine, p0, oblivion_ring());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let ring = on_battlefield(&engine, p0, oblivion_ring()).unwrap();
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected Oblivion Ring ETB target prompt");
    };
    assert!(options.contains(&opp_bears));
    assert!(!options.contains(&opp_land), "cannot exile lands");
    assert!(
        !options.contains(&ring),
        "Filter::Another excludes Oblivion Ring itself"
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![opp_bears],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p1, grizzly_bears()).is_none());
    assert!(in_exile(&engine, p1, grizzly_bears()).is_some());

    // Opponent destroys Oblivion Ring with Naturalize -> Grizzly Bears returns under P1's control.
    next_turn_main(&mut engine, p1);
    cast_from_hand(&mut engine, p1, naturalize());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![ring],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, oblivion_ring()).is_some());
    assert!(on_battlefield(&engine, p1, grizzly_bears()).is_some());
    assert!(in_exile(&engine, p1, grizzly_bears()).is_none());
}
