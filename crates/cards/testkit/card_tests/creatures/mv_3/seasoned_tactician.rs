//! `cards/creatures/mv_3/seasoned_tactician.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn seasoned_tactician() -> CardIndex {
    card_index("d7c2f27c-8c82-4283-a17d-f979ee636542")
}

/// Seasoned Tactician needs four cards in the library even with enough mana.
#[test]
fn seasoned_tactician_cannot_pay_with_only_three_library_cards() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[seasoned_tactician(), plains(), plains(), plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);
    let tactician = on_battlefield(&engine, p0, seasoned_tactician()).unwrap();
    let library_before = library_size(&engine, p0);
    seed_graveyard(&mut engine, p0, library_before - 3);

    tap_all_mana(&mut engine, p0);
    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        panic!("priority, got {:?}", engine.pending())
    };
    assert!(
        !legal
            .abilities
            .iter()
            .any(|(source, _)| *source == tactician),
        "the {{3}} ability is not offered"
    );
    assert!(
        engine
            .apply(
                p0,
                PlayerAction::ActivateAbility {
                    source: tactician,
                    ability_index: 0,
                },
            )
            .is_err()
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Library(p0)).len(),
        3,
        "nothing is exiled from the library"
    );
}
