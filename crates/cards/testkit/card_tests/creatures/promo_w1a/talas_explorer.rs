//! `cards/creatures/promo_w1a/talas_explorer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn talas_explorer() -> CardIndex {
    card_index("da359465-f823-4989-9acd-249a2a1f3f17")
}

/// Talas Explorer ({1}{U} 1/1 Human Pirate Scout, Flying):
/// "When this creature enters, look at target opponent's hand."
#[test]
fn talas_explorer_targets_only_an_opponent_and_looks_at_their_hand() {
    let mut e = lk::game(
        SEED,
        &[island(), island()],
        &[],
        &[talas_explorer(), mountain()],
        &[forest(), sol_ring()],
    );
    let p1_hand = e.state().zones.list(ZoneLocation::Hand(lk::P1)).clone();

    cast_from_hand(&mut e, lk::P0, talas_explorer());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets {
        player,
        player_options,
        ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!(player, lk::P0);
    assert_eq!(
        player_options,
        vec![lk::P1],
        "\"target opponent\" offers only opponents, not the controller"
    );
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
        unreachable!()
    };
    assert_eq!(player, lk::P0);
    assert_eq!(options, p1_hand);
    assert_eq!((min, max), (0, 0));
    e.apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    lk::settle(&mut e);

    let scout = lk::obj(&e, lk::P0, talas_explorer());
    assert_eq!(pt(&e, scout), (1, 1));
    assert!(keywords(&e, scout).contains(KeywordSet::FLYING));
    assert_eq!(*e.state().zones.list(ZoneLocation::Hand(lk::P1)), p1_hand);
}
