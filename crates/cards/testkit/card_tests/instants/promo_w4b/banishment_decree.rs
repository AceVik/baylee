//! `Banishment Decree` — `{3}{W}{W}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn banishment_decree() -> CardIndex {
    card_index("567b676b-54f3-44c7-8654-4d2b0262ea12")
}

/// Oracle: "Put target artifact, creature, or enchantment on top of its
/// owner's library."
#[test]
fn banishment_decree_puts_artifact_creature_or_enchantment_on_top_and_excludes_lands() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[banishment_decree(), banishment_decree()])
        .battlefield(0, &[plains(), plains(), plains(), plains(), plains()])
        .battlefield(
            1,
            &[
                sol_ring(),
                index::GRIZZLY_BEARS,
                index::GLORIOUS_ANTHEM,
                forest(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ring = on_battlefield(&engine, p1, sol_ring()).unwrap();
    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let anthem = on_battlefield(&engine, p1, index::GLORIOUS_ANTHEM).unwrap();
    let land = on_battlefield(&engine, p1, forest()).unwrap();
    let lib_before = library_size(&engine, p1);

    cast_from_hand(&mut engine, p0, banishment_decree());
    let options = aim_at(&mut engine, p0, anthem);
    assert!(options.contains(&ring));
    assert!(options.contains(&bears));
    assert!(options.contains(&anthem));
    assert!(!options.contains(&land), "lands cannot be targeted");
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(partials_w1b_kit::zone_of(&engine, anthem), Zone::Library);
    assert_eq!(library_size(&engine, p1), lib_before + 1);
    assert_eq!(
        *partials_w1b_kit::library_of(&engine, p1).last().unwrap(),
        anthem
    );

    // Second cast after untap puts artifact Sol Ring on top above Glorious Anthem.
    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);
    cast_from_hand(&mut engine, p0, banishment_decree());
    aim_at(&mut engine, p0, ring);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(partials_w1b_kit::zone_of(&engine, ring), Zone::Library);
    assert_eq!(
        *partials_w1b_kit::library_of(&engine, p1).last().unwrap(),
        ring
    );
}
