//! `Consign to Dust` — `{2}{G}` instant with strive `{2}{G}`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn consign_to_dust() -> CardIndex {
    card_index("8ac493f2-9519-44d7-b6ac-8c020ad2cede")
}

/// Oracle: "Strive — This spell costs {2}{G} more to cast for each target beyond the first.
/// Destroy any number of target artifacts and/or enchantments."
#[test]
fn consign_to_dust_destroys_artifact_and_enchantment_with_strive() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .hand(0, &[consign_to_dust()])
        .battlefield(
            0,
            &[forest(), forest(), forest(), forest(), forest(), forest()],
        )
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

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, consign_to_dust());
    let Pending::ChooseTargets { min, options, .. } = engine.pending().clone() else {
        panic!("expected target choice, got {:?}", engine.pending());
    };
    assert_eq!(min, 0);
    assert!(options.contains(&ring));
    assert!(options.contains(&anthem));
    assert!(!options.contains(&bears));

    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![ring, anthem],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, sol_ring()).is_some());
    assert!(in_graveyard(&engine, p1, index::GLORIOUS_ANTHEM).is_some());
    assert!(on_battlefield(&engine, p1, index::GRIZZLY_BEARS).is_some());
}
