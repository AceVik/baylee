//! `cards/instants/promo_w1b/chain_of_vapor.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn chain_of_vapor() -> CardIndex {
    card_index("2167ac25-d042-4b48-b770-8b94acc1a965")
}

#[test]
fn chain_of_vapor_bounces_nonland_only_and_sacrificing_land_copies() {
    let mut engine = lk::game(
        SEED,
        &[sol_ring()],
        &[grizzly_bears(), forest()],
        &[chain_of_vapor()],
        &[],
    );
    let ring = lk::obj(&engine, lk::P0, sol_ring());
    let bears = lk::obj(&engine, lk::P1, grizzly_bears());
    let p1_forest = lk::obj(&engine, lk::P1, forest());

    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 1)]);
    cast_with_floating(&mut engine, lk::P0, chain_of_vapor());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected nonland permanent target choice");
    };
    assert!(options.contains(&bears) && options.contains(&ring));
    assert!(!options.contains(&p1_forest), "lands cannot be targeted");
    lk::aim(&mut engine, &[bears], &[]);

    loop {
        pass_until(&mut engine, |e| {
            !matches!(e.pending(), Pending::Priority { .. }) || stack_is_empty(e)
        });
        match engine.pending().clone() {
            Pending::ChooseCards { player, .. } => {
                let objs = if player == lk::P1 {
                    vec![p1_forest]
                } else {
                    vec![]
                };
                engine
                    .apply(player, PlayerAction::ChooseObjects { objects: objs })
                    .unwrap();
            }
            Pending::YesNo { player, .. } => {
                engine
                    .apply(player, PlayerAction::YesNo(player == lk::P1))
                    .unwrap();
            }
            Pending::ChooseTargets { player, .. } => {
                assert_eq!(player, lk::P1);
                lk::aim(&mut engine, &[ring], &[]);
            }
            _ => break,
        }
    }

    assert!(in_hand(&engine, lk::P1, grizzly_bears()).is_some());
    assert!(in_graveyard(&engine, lk::P1, forest()).is_some());
    assert!(in_hand(&engine, lk::P0, sol_ring()).is_some());
}

#[test]
fn chain_of_vapor_declining_land_sacrifice_stops_chain() {
    let mut engine = lk::game(
        SEED,
        &[sol_ring()],
        &[grizzly_bears(), forest()],
        &[chain_of_vapor()],
        &[],
    );
    let bears = lk::obj(&engine, lk::P1, grizzly_bears());

    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 1)]);
    cast_with_floating(&mut engine, lk::P0, chain_of_vapor());
    lk::aim(&mut engine, &[bears], &[]);

    loop {
        pass_until(&mut engine, |e| {
            !matches!(e.pending(), Pending::Priority { .. }) || stack_is_empty(e)
        });
        match engine.pending().clone() {
            Pending::ChooseCards { player, .. } => {
                engine
                    .apply(player, PlayerAction::ChooseObjects { objects: vec![] })
                    .unwrap();
            }
            Pending::YesNo { player, .. } => {
                engine.apply(player, PlayerAction::YesNo(false)).unwrap();
            }
            _ => break,
        }
    }

    assert!(in_hand(&engine, lk::P1, grizzly_bears()).is_some());
    assert!(on_battlefield(&engine, lk::P1, forest()).is_some());
    assert!(on_battlefield(&engine, lk::P0, sol_ring()).is_some());
}
