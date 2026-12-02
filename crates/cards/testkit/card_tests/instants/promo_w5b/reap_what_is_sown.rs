//! `Reap What Is Sown` — `{1}{G}{W}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn reap_what_is_sown() -> CardIndex {
    card_index("dd6cec11-5c66-4f0e-a12f-9b483a09a777")
}

/// Oracle: "Put a +1/+1 counter on each of up to three target creatures."
#[test]
fn reap_what_is_sown_places_permanent_counters_on_up_to_three_creatures() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[reap_what_is_sown()])
        .battlefield(
            0,
            &[
                forest(),
                plains(),
                plains(),
                index::GRIZZLY_BEARS,
                index::ELITE_VANGUARD,
            ],
        )
        .battlefield(1, &[index::LLANOWAR_ELVES])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let vanguard = on_battlefield(&engine, p0, index::ELITE_VANGUARD).unwrap();
    let elves = on_battlefield(&engine, p1, index::LLANOWAR_ELVES).unwrap();

    cast_from_hand(&mut engine, p0, reap_what_is_sown());
    let Pending::ChooseTargets { min, max, .. } = engine.pending().clone() else {
        panic!("expected target choice, got {:?}", engine.pending());
    };
    assert_eq!((min, max), (0, 3));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bears, vanguard, elves],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    for (id, expected_pt) in [(bears, (3, 3)), (vanguard, (3, 2)), (elves, (2, 2))] {
        assert_eq!(pt(&engine, id), expected_pt);
        assert_eq!(
            engine
                .state()
                .object(id)
                .unwrap()
                .counters
                .get(CounterKind::P1P1),
            1
        );
    }

    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);
    assert_eq!(pt(&engine, bears), (3, 3));
}
