//! `Retraction Helix` — `{U}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn retraction_helix() -> CardIndex {
    card_index("2707f9f4-2b80-47ac-af0a-99fc53af94bf")
}

/// Oracle: "Until end of turn, target creature gains \"{T}: Return target nonland permanent to its owner's hand.\""
#[test]
fn retraction_helix_grants_nonland_bounce_ability_only_until_eot() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .hand(0, &[retraction_helix()])
        .battlefield(0, &[island(), index::GRIZZLY_BEARS])
        .battlefield(1, &[island(), sol_ring()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);
    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let opp_island = on_battlefield(&engine, p1, island()).unwrap();
    let opp_ring = on_battlefield(&engine, p1, sol_ring()).unwrap();

    cast_from_hand(&mut engine, p0, retraction_helix());
    aim_at(&mut engine, p0, bears);
    pass_until(&mut engine, stack_is_empty);

    assert!(!partials_w1b_kit::offered(&engine, bears).is_empty());
    partials_w1b_kit::activate_object(&mut engine, p0, bears, 0);
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected bounce target choice, got {:?}", engine.pending());
    };
    assert!(options.contains(&opp_ring));
    assert!(!options.contains(&opp_island), "land excluded");
    aim_at(&mut engine, p0, opp_ring);
    pass_until(&mut engine, stack_is_empty);

    assert!(is_tapped(&engine, bears));
    assert!(in_hand(&engine, p1, sol_ring()).is_some());
    assert!(on_battlefield(&engine, p1, island()).is_some());

    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);
    assert!(partials_w1b_kit::offered(&engine, bears).is_empty());
}
