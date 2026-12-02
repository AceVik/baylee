//! `Kiora's Dismissal` — `{U}` instant with strive `{U}`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn kioras_dismissal() -> CardIndex {
    card_index("6f866b14-dcdd-4c7d-b935-6db431d83b86")
}

/// Oracle: "Strive — This spell costs {U} more to cast for each target beyond the first.
/// Return any number of target enchantments to their owners' hands."
#[test]
fn kioras_dismissal_bounces_multiple_enchantments_with_strive() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .hand(0, &[kioras_dismissal()])
        .battlefield(0, &[island(), island()])
        .battlefield(
            1,
            &[
                index::GLORIOUS_ANTHEM,
                rhystic_study(),
                index::GRIZZLY_BEARS,
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let anthem = on_battlefield(&engine, p1, index::GLORIOUS_ANTHEM).unwrap();
    let study = on_battlefield(&engine, p1, rhystic_study()).unwrap();
    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, kioras_dismissal());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected target choice, got {:?}", engine.pending());
    };
    assert!(options.contains(&anthem));
    assert!(options.contains(&study));
    assert!(!options.contains(&bears));

    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![anthem, study],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_hand(&engine, p1, index::GLORIOUS_ANTHEM).is_some());
    assert!(in_hand(&engine, p1, rhystic_study()).is_some());
    assert!(on_battlefield(&engine, p1, index::GRIZZLY_BEARS).is_some());
}
