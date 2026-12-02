//! `Smash to Smithereens` — `{1}{R}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn smash_to_smithereens() -> CardIndex {
    card_index("e0583f29-c344-4b56-b0dc-bef1089a95c7")
}

/// Oracle: "Destroy target artifact. Smash to Smithereens deals 3 damage to that
/// artifact's controller."
#[test]
fn smash_to_smithereens_destroys_artifact_and_deals_three_to_its_controller() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .hand(0, &[smash_to_smithereens(), smash_to_smithereens()])
        .battlefield(0, &[mountain(), mountain(), mountain(), mountain()])
        .battlefield(
            1,
            &[sol_ring(), index::DARKSTEEL_CITADEL, index::GRIZZLY_BEARS],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ring = on_battlefield(&engine, p1, sol_ring()).unwrap();
    let citadel = on_battlefield(&engine, p1, index::DARKSTEEL_CITADEL).unwrap();
    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();

    // Target P1's Sol Ring: destroyed and P1 takes 3 damage.
    cast_from_hand(&mut engine, p0, smash_to_smithereens());
    let options = aim_at(&mut engine, p0, ring);
    assert!(options.contains(&ring));
    assert!(options.contains(&citadel));
    assert!(!options.contains(&bears), "non-artifact excluded");
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(partials_w1b_kit::zone_of(&engine, ring), Zone::Graveyard);
    assert_eq!(life_of(&engine, p1), 17);
    assert_eq!(life_of(&engine, p0), 20);

    // Target P1's indestructible Darksteel Citadel: survives, yet P1 still takes 3 damage.
    cast_from_hand(&mut engine, p0, smash_to_smithereens());
    aim_at(&mut engine, p0, citadel);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        partials_w1b_kit::zone_of(&engine, citadel),
        Zone::Battlefield
    );
    assert_eq!(life_of(&engine, p1), 14);
}
