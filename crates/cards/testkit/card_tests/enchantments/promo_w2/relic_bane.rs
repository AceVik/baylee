//! `cards/2003/src/mrd/relic_bane.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn relic_bane() -> CardIndex {
    card_index("3609d300-af9f-4ddf-ad0e-8bebeca15a04")
}

/// `Relic Bane` ({1}{B}{B}, Enchantment — Aura):
/// Enchants only an artifact; grants enchanted artifact's controller
/// "At the beginning of your upkeep, you lose 2 life."
#[test]
fn relic_bane_enchants_artifact_only_and_drains_controllers_upkeep() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(), swamp(), swamp()])
        .battlefield(1, &[sol_ring(), grizzly_bears()])
        .hand(0, &[relic_bane()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ring = on_battlefield(&engine, p1, sol_ring()).unwrap();
    let bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();

    cast_from_hand(&mut engine, p0, relic_bane());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&ring));
    assert!(
        !options.contains(&bears),
        "non-artifact creature is excluded"
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![ring],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // P1's upkeep: P1 (controller of Sol Ring) loses 2 life; P0 stays at 20.
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(life_of(&engine, p1), 18);
    assert_eq!(life_of(&engine, p0), 20);

    reach_their_main_phase(&mut engine, p0);
    assert_eq!(life_of(&engine, p0), 20);
}
