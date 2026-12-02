#[allow(clippy::wildcard_imports)]
use super::*;

fn chilling_shade() -> CardIndex {
    card_index("1bbcfbad-c4c5-4818-b73c-26d83f7fa22c")
}

fn snow_covered_swamp() -> CardIndex {
    card_index("d8239a86-7184-4005-ba1e-2dddcd756c47")
}

#[test]
fn chilling_shade_stacks_snow_pumps_and_rejects_nonsnow_mana() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(
            0,
            &[
                chilling_shade(),
                snow_covered_swamp(),
                snow_covered_swamp(),
                swamp(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let shade = on_battlefield(&engine, p0, chilling_shade()).expect("Chilling Shade out");
    assert!(keywords(&engine, shade).contains(KeywordSet::FLYING));
    assert_eq!(pt(&engine, shade), (1, 1));

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, chilling_shade(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, shade), (2, 2));

    activate(&mut engine, p0, chilling_shade(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, shade), (3, 3));

    assert_eq!(engine.state().players[0].mana_pool.total(), 1);
    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        panic!("expected priority");
    };
    assert!(
        !legal
            .abilities
            .iter()
            .any(|(id, idx)| *id == shade && *idx == 0),
        "remaining non-snow Swamp mana must not pay {{S}}"
    );

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, shade), (1, 1));
}
