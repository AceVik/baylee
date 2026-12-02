//! `Aerial Formation` — `{U}` instant with strive `{2}{U}`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn aerial_formation() -> CardIndex {
    card_index("b0168b7e-a8b8-4ce3-af12-a43f3818b6a1")
}

/// Oracle: "Strive — This spell costs {2}{U} more to cast for each target beyond the first.
/// Any number of target creatures each get +1/+1 and gain flying until end of turn."
#[test]
fn aerial_formation_strives_across_two_targets_until_eot() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, island())
        .hand(0, &[aerial_formation()])
        .battlefield(
            0,
            &[
                island(),
                island(),
                island(),
                island(),
                index::GRIZZLY_BEARS,
                index::HILL_GIANT,
                index::ELITE_VANGUARD,
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let giant = on_battlefield(&engine, p0, index::HILL_GIANT).unwrap();
    let vanguard = on_battlefield(&engine, p0, index::ELITE_VANGUARD).unwrap();

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, aerial_formation());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bears, giant],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().players[0].mana_pool.total(), 0);
    assert_eq!(pt(&engine, bears), (3, 3));
    assert!(keywords(&engine, bears).contains(KeywordSet::FLYING));
    assert_eq!(pt(&engine, giant), (4, 4));
    assert!(keywords(&engine, giant).contains(KeywordSet::FLYING));
    assert_eq!(pt(&engine, vanguard), (2, 1));
    assert!(!keywords(&engine, vanguard).contains(KeywordSet::FLYING));

    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);
    assert_eq!(pt(&engine, bears), (2, 2));
    assert!(!keywords(&engine, bears).contains(KeywordSet::FLYING));
    assert_eq!(pt(&engine, giant), (3, 3));
    assert!(!keywords(&engine, giant).contains(KeywordSet::FLYING));
}
