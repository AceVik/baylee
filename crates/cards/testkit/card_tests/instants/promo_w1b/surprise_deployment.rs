//! `cards/instants/promo_w1b/surprise_deployment.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn surprise_deployment() -> CardIndex {
    card_index("61a1748c-e772-4338-9edd-720cd5d2fc12")
}

#[test]
fn surprise_deployment_combat_only_puts_nonwhite_creature_and_returns_at_end_step() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[
            surprise_deployment(),
            grizzly_bears(),
            white_knight(),
            sol_ring(),
        ],
        &[],
    );
    let bears = in_hand(&engine, lk::P0, grizzly_bears()).unwrap();
    let knight = in_hand(&engine, lk::P0, white_knight()).unwrap();
    let ring = in_hand(&engine, lk::P0, sol_ring()).unwrap();

    // Cannot be cast during FirstMain.
    lk::float(&mut engine, lk::P0, &[(ManaColor::White, 4)]);
    assert!(!lk::castable(&engine, lk::P0, surprise_deployment()));

    // Legal during combat.
    lk::to_step(&mut engine, lk::P0, Step::CombatBegin);
    lk::float(&mut engine, lk::P0, &[(ManaColor::White, 4)]);
    assert!(lk::castable(&engine, lk::P0, surprise_deployment()));
    cast_with_floating(&mut engine, lk::P0, surprise_deployment());

    loop {
        pass_until(&mut engine, |e| {
            !matches!(e.pending(), Pending::Priority { .. }) || stack_is_empty(e)
        });
        match engine.pending().clone() {
            Pending::YesNo { .. } => lk::yes_no(&mut engine, true),
            Pending::ChooseCards { options, .. } => {
                assert!(options.contains(&bears));
                assert!(!options.contains(&knight), "white creature excluded");
                assert!(!options.contains(&ring), "noncreature excluded");
                engine
                    .apply(
                        lk::P0,
                        PlayerAction::ChooseObjects {
                            objects: vec![bears],
                        },
                    )
                    .unwrap();
            }
            _ => break,
        }
    }

    assert!(on_battlefield(&engine, lk::P0, grizzly_bears()).is_some());

    // Remains on battlefield during SecondMain, cannot cast another Surprise Deployment then.
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0)
    });
    assert!(on_battlefield(&engine, lk::P0, grizzly_bears()).is_some());

    // End step delayed trigger returns Grizzly Bears to hand.
    reach_their_main_phase(&mut engine, lk::P1);
    assert!(on_battlefield(&engine, lk::P0, grizzly_bears()).is_none());
    assert!(in_hand(&engine, lk::P0, grizzly_bears()).is_some());
}
