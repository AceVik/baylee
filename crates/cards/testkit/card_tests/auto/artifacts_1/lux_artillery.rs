use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index::{CATHODION, FOREST, SKYREACH_MANTA, SOL_RING, VAMPIRE_HEXMAGE};

#[test]
fn lux_artillery_grants_an_additional_sunburst_instance_for_each_copy() {
    let artillery = card_index("cbd76b22-d04e-48e7-bcab-c7f5466d67d8");
    let p0 = lk::P0;
    let mut engine = lk::game(SEED, &[artillery, artillery], &[], &[SKYREACH_MANTA], &[]);
    lk::float(
        &mut engine,
        p0,
        &[
            (ManaColor::White, 1),
            (ManaColor::Blue, 1),
            (ManaColor::Colorless, 3),
        ],
    );
    cast_with_floating(&mut engine, p0, SKYREACH_MANTA);
    lk::settle(&mut engine);
    let manta = lk::obj(&engine, p0, SKYREACH_MANTA);
    assert_eq!(pt(&engine, manta), (6, 6));
}

#[test]
fn lux_artillery_counts_a_mixed_permanent_once_and_rechecks_at_resolution() {
    let artillery = card_index("cbd76b22-d04e-48e7-bcab-c7f5466d67d8");
    let (p0, p1) = (lk::P0, lk::P1);
    for (count, remove) in [(29, false), (30, true), (30, false)] {
        let mut engine = lk::game(
            SEED,
            &[artillery, CATHODION, SOL_RING, FOREST],
            &[VAMPIRE_HEXMAGE],
            &[],
            &[],
        );
        let both = lk::obj(&engine, p0, CATHODION);
        let ring = lk::obj(&engine, p0, SOL_RING);
        let land = lk::obj(&engine, p0, FOREST);
        let opponent = lk::obj(&engine, p1, VAMPIRE_HEXMAGE);
        let state = engine.dev_state_mut(p0).unwrap();
        for (id, kind, n) in [
            (both, CounterKind::Charge, 15),
            (both, CounterKind::Shield, 10),
            (ring, CounterKind::Charge, count - 25),
            (land, CounterKind::Time, 6),
            (opponent, CounterKind::P1P1, 5),
        ] {
            state.object_mut(id).unwrap().counters.set(kind, n);
        }
        state.invalidate_projections();
        engine.refresh_offer();
        lk::to_step(&mut engine, p0, Step::End);
        assert_eq!(stack_is_empty(&engine), count == 29);
        if remove {
            engine.apply(p0, PlayerAction::PassPriority).unwrap();
            lk::use_ability(&mut engine, p1, VAMPIRE_HEXMAGE, 0, &[ring], &[]);
            assert!(in_graveyard(&engine, p1, VAMPIRE_HEXMAGE).is_some());
        }
        lk::settle(&mut engine);
        assert_eq!(
            lk::life(&engine, p1),
            if count == 30 && !remove { 10 } else { 20 }
        );
    }
}
