//! `cards/sorceries/promo_w4/temporal_eddy.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "3a35e772-2547-41a3-a2a2-125b48c23aa5"
fn temporal_eddy() -> CardIndex {
    card_index("3a35e772-2547-41a3-a2a2-125b48c23aa5")
}

/// `Temporal Eddy` (`{2}{U}{U}`): puts target creature or land (excluding
/// noncreature artifacts) on top of its owner's library so they draw it next.
#[test]
fn temporal_eddy_puts_target_creature_or_land_on_top_of_owners_library() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[island(), island(), island(), island()])
        .battlefield(1, &[index::GRIZZLY_BEARS, plains(), sol_ring()])
        .hand(0, &[temporal_eddy()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p1_bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let p1_plains = on_battlefield(&engine, p1, plains()).unwrap();
    let p1_ring = on_battlefield(&engine, p1, sol_ring()).unwrap();

    cast_from_hand(&mut engine, p0, temporal_eddy());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected target choice, got {:?}", engine.pending());
    };
    assert!(options.contains(&p1_bears) && options.contains(&p1_plains));
    assert!(
        !options.contains(&p1_ring),
        "noncreature artifact Sol Ring cannot be targeted by Temporal Eddy"
    );

    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![p1_bears],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().object(p1_bears).unwrap().zone, Zone::Library);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Library(p1)).last(),
        Some(&p1_bears),
        "Grizzly Bears sits on top of P1's library"
    );

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(
        engine.state().object(p1_bears).unwrap().zone,
        Zone::Hand,
        "P1 drew the tucked Grizzly Bears on their draw step"
    );
}
