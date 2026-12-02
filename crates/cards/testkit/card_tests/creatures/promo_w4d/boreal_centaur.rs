#[allow(clippy::wildcard_imports)]
use super::*;

fn boreal_centaur() -> CardIndex {
    card_index("2b548f9a-c160-427d-9bb4-1fe940f8ab28")
}

fn snow_covered_forest() -> CardIndex {
    card_index("5f0d3be8-e63e-4ade-ae58-6b0c14f2ce6d")
}

#[test]
fn boreal_centaur_requires_snow_mana_and_pumps_once_per_turn() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut no_snow = Duel::new(SEED, forest())
        .battlefield(0, &[boreal_centaur(), forest()])
        .start();
    keep_mulligans(&mut no_snow);
    reach_main_phase(&mut no_snow, p0);

    let no_snow_centaur =
        on_battlefield(&no_snow, p0, boreal_centaur()).expect("Boreal Centaur out");
    tap_all_mana(&mut no_snow, p0);
    let Pending::Priority { legal, .. } = no_snow.pending().clone() else {
        panic!("expected priority");
    };
    assert!(
        !legal
            .abilities
            .iter()
            .any(|(id, idx)| *id == no_snow_centaur && *idx == 0),
        "non-snow Forest must not satisfy {{S}}"
    );

    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                boreal_centaur(),
                snow_covered_forest(),
                snow_covered_forest(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let centaur = on_battlefield(&engine, p0, boreal_centaur()).expect("Centaur out");
    assert_eq!(pt(&engine, centaur), (2, 2));

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, boreal_centaur(), 0);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, centaur), (3, 3));
    assert_eq!(engine.state().players[0].mana_pool.total(), 1);
    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        panic!("expected priority");
    };
    assert!(
        !legal
            .abilities
            .iter()
            .any(|(id, idx)| *id == centaur && *idx == 0),
        "PerTurn(1) limit prevents second activation in the same turn"
    );

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, centaur), (2, 2));
}
