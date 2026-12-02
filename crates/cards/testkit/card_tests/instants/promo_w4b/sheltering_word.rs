//! `Sheltering Word` — `{1}{G}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn sheltering_word() -> CardIndex {
    card_index("77aaaad5-7960-453d-b024-6dacbca3d606")
}

/// Oracle: "Target creature you control gains hexproof until end of turn. You gain life equal to that creature's toughness."
#[test]
fn sheltering_word_grants_hexproof_and_gains_life_equal_to_toughness() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .hand(0, &[sheltering_word()])
        .hand(1, &[lightning_bolt()])
        .battlefield(0, &[forest(), forest(), index::AZURE_DRAKE])
        .battlefield(1, &[mountain(), index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let drake = on_battlefield(&engine, p0, index::AZURE_DRAKE).unwrap();
    let opp_bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();

    cast_from_hand(&mut engine, p0, sheltering_word());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected target choice, got {:?}", engine.pending());
    };
    assert_eq!(options, vec![drake], "only creatures you control");
    assert!(!options.contains(&opp_bears));

    aim_at(&mut engine, p0, drake);
    pass_until(&mut engine, stack_is_empty);

    assert!(keywords(&engine, drake).contains(KeywordSet::HEXPROOF));
    assert_eq!(life_of(&engine, p0), 24, "gained 4 life from 2/4 Drake");

    // Opponent cannot target the hexproof Drake with Lightning Bolt.
    partials_w1b_kit::let_the_engine_step(&mut engine);
    let p1_mtn = on_battlefield(&engine, p1, mountain()).unwrap();
    engine
        .apply(p1, PlayerAction::ActivateManaAbility { source: p1_mtn })
        .unwrap();
    cast_with_floating(&mut engine, p1, lightning_bolt());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected Bolt target choice, got {:?}", engine.pending());
    };
    assert!(
        !options.contains(&drake),
        "hexproof Drake cannot be targeted by opponent's spell"
    );
    assert!(
        engine
            .apply(
                p1,
                PlayerAction::ChooseTargets {
                    objects: vec![drake],
                    players: vec![],
                },
            )
            .is_err()
    );
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);
    assert!(!keywords(&engine, drake).contains(KeywordSet::HEXPROOF));
}
