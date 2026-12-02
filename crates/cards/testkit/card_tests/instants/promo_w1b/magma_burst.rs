//! `cards/instants/promo_w1b/magma_burst.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn magma_burst() -> CardIndex {
    card_index("f5af6d60-decd-4e04-8841-da2d3000a405")
}

#[test]
fn magma_burst_unkicked_deals_three_to_single_target_and_keeps_lands() {
    let mut engine = lk::game(
        SEED,
        &[mountain(), mountain()],
        &[index::HILL_GIANT],
        &[magma_burst()],
        &[],
    );
    let giant = lk::obj(&engine, lk::P1, index::HILL_GIANT);

    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 4)]);
    cast_with_floating(&mut engine, lk::P0, magma_burst());
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let normal = choose_cast_kind(&engine, CastModeKind::Normal);
        engine
            .apply(lk::P0, PlayerAction::ChooseMode(normal))
            .unwrap();
    }
    lk::aim(&mut engine, &[giant], &[]);
    lk::settle(&mut engine);

    assert_eq!(all_on_battlefield(&engine, lk::P0, mountain()).len(), 2);
    assert!(in_graveyard(&engine, lk::P1, index::HILL_GIANT).is_some());
}

#[test]
fn magma_burst_kicked_sacrifices_two_lands_and_deals_three_to_two_targets() {
    let mut engine = lk::game(
        SEED,
        &[mountain(), mountain(), forest()],
        &[index::HILL_GIANT],
        &[magma_burst()],
        &[],
    );
    let giant = lk::obj(&engine, lk::P1, index::HILL_GIANT);

    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 4)]);
    cast_with_floating(&mut engine, lk::P0, magma_burst());
    let kicked = choose_cast_kind(&engine, CastModeKind::Kicked);
    engine
        .apply(lk::P0, PlayerAction::ChooseMode(kicked))
        .unwrap();

    for _ in 0..8 {
        match engine.pending().clone() {
            Pending::ChooseTargets { min, max, .. } => {
                assert_eq!((min, max), (2, 2));
                lk::aim(&mut engine, &[giant], &[lk::P1]);
            }
            Pending::ChooseCards { options, min, .. } => {
                let count = usize::from(min.max(1)).min(options.len());
                engine
                    .apply(
                        lk::P0,
                        PlayerAction::ChooseObjects {
                            objects: options[..count].to_vec(),
                        },
                    )
                    .unwrap();
            }
            _ => break,
        }
    }
    lk::settle(&mut engine);

    assert!(in_graveyard(&engine, lk::P1, index::HILL_GIANT).is_some());
    assert_eq!(lk::life(&engine, lk::P1), 17);
    let remaining_lands = all_on_battlefield(&engine, lk::P0, mountain()).len()
        + all_on_battlefield(&engine, lk::P0, forest()).len();
    assert_eq!(remaining_lands, 1, "two of three lands sacrificed");
}
