//! `cards/creatures/mrd/wanderguard_sentry.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn wanderguard_sentry() -> CardIndex {
    card_index("cd02e276-3c2d-4177-aa60-294a31bae0db")
}

/// Wanderguard Sentry ({4}{U} 3/3 Drone):
/// "When this creature enters, look at target opponent's hand."
#[test]
fn wanderguard_sentry_looks_at_target_opponents_hand_on_etb() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[wanderguard_sentry()],
        &[mountain(), grizzly_bears()],
    );
    let mtn = in_hand(&e, lk::P1, mountain()).unwrap();
    let bears = in_hand(&e, lk::P1, grizzly_bears()).unwrap();

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 4)],
    );
    cast_with_floating(&mut e, lk::P0, wanderguard_sentry());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[], &[lk::P1]);
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::LookAtHand,
                ..
            }
        )
    });

    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = e.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!(player, lk::P0);
    assert_eq!((min, max), (0, 0));
    assert!(options.contains(&mtn));
    assert!(options.contains(&bears));

    e.apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    lk::settle(&mut e);

    let sentry = lk::obj(&e, lk::P0, wanderguard_sentry());
    assert_eq!(pt(&e, sentry), (3, 3));
}
