//! `Nature's Panoply` — `{G}` instant with strive `{2}{G}`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn natures_panoply() -> CardIndex {
    card_index("b3126751-27fe-42d3-a001-33ecee72b528")
}

/// Oracle: "Strive — This spell costs {2}{G} more to cast for each target beyond the first.
/// Choose any number of target creatures. Put a +1/+1 counter on each of them."
#[test]
fn natures_panoply_strives_permanent_plus_one_counters_onto_multiple_creatures() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .hand(0, &[natures_panoply()])
        .battlefield(
            0,
            &[
                forest(),
                forest(),
                forest(),
                forest(),
                index::GRIZZLY_BEARS,
                index::HILL_GIANT,
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let giant = on_battlefield(&engine, p0, index::HILL_GIANT).unwrap();

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, natures_panoply());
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

    assert_eq!(pt(&engine, bears), (3, 3));
    assert_eq!(pt(&engine, giant), (4, 4));
    assert_eq!(
        engine
            .state()
            .object(bears)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        1
    );
    assert_eq!(
        engine
            .state()
            .object(giant)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        1
    );

    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);
    assert_eq!(pt(&engine, bears), (3, 3));
    assert_eq!(pt(&engine, giant), (4, 4));
}
