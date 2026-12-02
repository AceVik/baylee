//! `cards/artifacts/.../scroll_of_griselbrand.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn scroll_of_griselbrand() -> CardIndex {
    card_index("c961373a-be0e-467c-92e0-33a0c953736a")
}

fn dread_cacodemon() -> CardIndex {
    card_index("1d34e78e-4fe9-44e1-88d3-a98fd64555a9")
}

/// `{1}`, Sacrifice makes target opponent discard a card and lose 3 life only if
/// you control a Demon.
#[test]
fn scroll_of_griselbrand_discards_and_drains_three_only_with_your_demon() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);

    // Without your Demon (even though p1 has one): p1 discards 1, loses 0 life.
    let mut without_demon = Duel::new(SEED, swamp())
        .battlefield(0, &[scroll_of_griselbrand(), swamp()])
        .battlefield(1, &[dread_cacodemon()])
        .hand(1, &[swamp(), swamp()])
        .start();
    keep_mulligans(&mut without_demon);
    reach_main_phase(&mut without_demon, p0);

    let p1_hand_before = without_demon
        .state()
        .zones
        .list(ZoneLocation::Hand(p1))
        .len();
    tap_all_mana(&mut without_demon, p0);
    activate(&mut without_demon, p0, scroll_of_griselbrand(), 0);
    without_demon
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut without_demon, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::Discard,
                ..
            }
        )
    });
    let Pending::ChooseCards { options, .. } = without_demon.pending().clone() else {
        panic!("expected discard prompt");
    };
    without_demon
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![options[0]],
            },
        )
        .unwrap();
    pass_until(&mut without_demon, stack_is_empty);

    assert_eq!(
        without_demon
            .state()
            .zones
            .list(ZoneLocation::Hand(p1))
            .len(),
        p1_hand_before - 1
    );
    assert_eq!(without_demon.state().players[1].life, 20);

    // Controlling a Demon makes target opponent lose 3 life too.
    let mut with_demon = Duel::new(SEED, swamp())
        .battlefield(0, &[scroll_of_griselbrand(), dread_cacodemon(), swamp()])
        .hand(1, &[swamp(), swamp()])
        .start();
    keep_mulligans(&mut with_demon);
    reach_main_phase(&mut with_demon, p0);

    tap_all_mana(&mut with_demon, p0);
    activate(&mut with_demon, p0, scroll_of_griselbrand(), 0);
    with_demon
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut with_demon, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::Discard,
                ..
            }
        )
    });
    let Pending::ChooseCards { options, .. } = with_demon.pending().clone() else {
        panic!("expected discard prompt");
    };
    with_demon
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![options[0]],
            },
        )
        .unwrap();
    pass_until(&mut with_demon, stack_is_empty);

    assert_eq!(with_demon.state().players[1].life, 17);
}
