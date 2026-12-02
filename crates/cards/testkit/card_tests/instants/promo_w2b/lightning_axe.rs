//! `cards/instants/promo_w2b/lightning_axe.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn lightning_axe() -> CardIndex {
    card_index("81b90905-fbc0-426a-a084-c3300533abb4")
}

#[test]
fn lightning_axe_yes_branch_discards_a_card_to_deal_five() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::EXALTED_ANGEL],
        &[lightning_axe(), forest()],
        &[],
    );
    let angel = lk::obj(&engine, lk::P1, index::EXALTED_ANGEL);
    let fodder = in_hand(&engine, lk::P0, forest()).unwrap();

    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 6)]);
    cast_with_floating(&mut engine, lk::P0, lightning_axe());
    lk::aim(&mut engine, &[angel], &[]);
    assert!(matches!(
        engine.pending(),
        Pending::YesNo {
            prompt: YesNoPrompt::ChooseFirstCostBranch { index: 0 },
            ..
        }
    ));
    engine.apply(lk::P0, PlayerAction::YesNo(true)).unwrap();
    engine
        .apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: vec![fodder],
            },
        )
        .unwrap();
    lk::settle(&mut engine);

    assert!(in_graveyard(&engine, lk::P0, forest()).is_some());
    assert_eq!(lk::pool_total(&engine, lk::P0), 5, "only {{R}} spent");
    assert!(in_graveyard(&engine, lk::P1, index::EXALTED_ANGEL).is_some());
}

#[test]
fn lightning_axe_no_branch_pays_five_without_discarding() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::EXALTED_ANGEL],
        &[lightning_axe(), forest()],
        &[],
    );
    let angel = lk::obj(&engine, lk::P1, index::EXALTED_ANGEL);

    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 6)]);
    cast_with_floating(&mut engine, lk::P0, lightning_axe());
    lk::aim(&mut engine, &[angel], &[]);
    assert!(matches!(
        engine.pending(),
        Pending::YesNo {
            prompt: YesNoPrompt::ChooseFirstCostBranch { index: 0 },
            ..
        }
    ));
    engine.apply(lk::P0, PlayerAction::YesNo(false)).unwrap();
    lk::settle(&mut engine);

    assert!(in_hand(&engine, lk::P0, forest()).is_some());
    assert_eq!(lk::pool_total(&engine, lk::P0), 0, "{{5}}{{R}} spent");
    assert!(in_graveyard(&engine, lk::P1, index::EXALTED_ANGEL).is_some());
}
