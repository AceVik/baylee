//! `cards/instants/promo_w1b/metamorphose.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

fn metamorphose() -> CardIndex {
    card_index("77d6c141-5670-4120-9346-dc2fdcb66e50")
}

#[test]
fn metamorphose_tucks_opponents_permanent_and_lets_them_put_permanent_card_from_hand() {
    let mut engine = lk::game(
        SEED,
        &[grizzly_bears()],
        &[index::CRAW_WURM],
        &[metamorphose()],
        &[sol_ring(), shock(), forest()],
    );
    let my_bears = lk::obj(&engine, lk::P0, grizzly_bears());
    let wurm = lk::obj(&engine, lk::P1, index::CRAW_WURM);
    let p1_ring = in_hand(&engine, lk::P1, sol_ring()).unwrap();
    let p1_shock = in_hand(&engine, lk::P1, shock()).unwrap();
    let p1_forest = in_hand(&engine, lk::P1, forest()).unwrap();

    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut engine, lk::P0, metamorphose());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected opponent permanent target choice");
    };
    assert!(options.contains(&wurm));
    assert!(
        !options.contains(&my_bears),
        "own permanent cannot be targeted"
    );
    lk::aim(&mut engine, &[wurm], &[]);

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!(player, lk::P1);
    assert_eq!((min, max), (0, 1));
    assert!(options.contains(&p1_ring) && options.contains(&p1_forest));
    assert!(!options.contains(&p1_shock), "instant card excluded");

    engine
        .apply(
            lk::P1,
            PlayerAction::ChooseObjects {
                objects: vec![p1_ring],
            },
        )
        .unwrap();
    lk::settle(&mut engine);

    assert_eq!(kit::library_of(&engine, lk::P1).last(), Some(&wurm));
    assert_eq!(on_battlefield(&engine, lk::P1, sol_ring()), Some(p1_ring));
}

#[test]
fn metamorphose_opponent_may_decline_putting_permanent_onto_battlefield() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[grizzly_bears()],
        &[metamorphose()],
        &[forest()],
    );
    let bears = lk::obj(&engine, lk::P1, grizzly_bears());

    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut engine, lk::P0, metamorphose());
    lk::aim(&mut engine, &[bears], &[]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { player, .. } = engine.pending().clone() else {
        unreachable!();
    };
    assert_eq!(player, lk::P1);
    engine
        .apply(lk::P1, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    lk::settle(&mut engine);

    assert_eq!(kit::library_of(&engine, lk::P1).last(), Some(&bears));
    assert!(in_hand(&engine, lk::P1, forest()).is_some());
    assert!(on_battlefield(&engine, lk::P1, forest()).is_none());
}
