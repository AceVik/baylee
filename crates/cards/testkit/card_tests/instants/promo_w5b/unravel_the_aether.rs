//! `Unravel the Aether` — `{1}{G}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn unravel_the_aether() -> CardIndex {
    card_index("128e0bd1-ed1d-4f53-8dae-83ee95f6fa2a")
}

/// Oracle: "Choose target artifact or enchantment. Its owner shuffles it into their library."
#[test]
fn unravel_the_aether_shuffles_artifact_or_enchantment_into_owners_library() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .hand(0, &[unravel_the_aether()])
        .battlefield(0, &[forest(), forest()])
        .battlefield(
            1,
            &[sol_ring(), index::GLORIOUS_ANTHEM, index::GRIZZLY_BEARS],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ring = on_battlefield(&engine, p1, sol_ring()).unwrap();
    let anthem = on_battlefield(&engine, p1, index::GLORIOUS_ANTHEM).unwrap();
    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let lib_before = library_size(&engine, p1);

    cast_from_hand(&mut engine, p0, unravel_the_aether());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected target choice, got {:?}", engine.pending());
    };
    assert!(options.contains(&ring));
    assert!(options.contains(&anthem));
    assert!(!options.contains(&bears));

    aim_at(&mut engine, p0, ring);
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p1, sol_ring()).is_none());
    assert!(in_graveyard(&engine, p1, sol_ring()).is_none());
    assert_eq!(partials_w1b_kit::zone_of(&engine, ring), Zone::Library);
    assert_eq!(library_size(&engine, p1), lib_before + 1);
    assert!(on_battlefield(&engine, p1, index::GLORIOUS_ANTHEM).is_some());
}
