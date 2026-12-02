//! `cards/creatures/promo_w3/eternal_dragon.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn eternal_dragon() -> CardIndex {
    card_index("04d8615c-3883-4251-9790-1d8a4a40e142")
}

/// Eternal Dragon ({5}{W}{W} 5/5 Flying Dragon Spirit):
/// "{3}{W}{W}: Return this card from your graveyard to your hand. Activate only
/// during your upkeep."
/// "Plainscycling {2}"
#[test]
fn eternal_dragon_plainscycles_for_a_plains_from_library() {
    let mut e = Duel::new(SEED, plains())
        .hand(0, &[eternal_dragon()])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, lk::P0);

    let lib_before = library_size(&e, lk::P0);
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 2)]);
    activate(&mut e, lk::P0, eternal_dragon(), 0);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        prompt,
        ..
    } = e.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!(prompt, ChoicePrompt::SearchLibrary);
    assert!(!options.is_empty(), "library contains Plains to find");
    let found = options[0];
    e.apply(
        player,
        PlayerAction::ChooseObjects {
            objects: vec![found],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert!(in_graveyard(&e, lk::P0, eternal_dragon()).is_some());
    assert_eq!(lk::zone_of(&e, found), Zone::Hand);
    assert_eq!(library_size(&e, lk::P0), lib_before - 1);
}

#[test]
fn eternal_dragon_returns_from_graveyard_only_during_your_upkeep() {
    let mut e = Duel::new(SEED, plains())
        .battlefield(0, &[eternal_dragon()])
        .hand(0, &[eternal_dragon()])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, lk::P0);

    let bf_dragon = lk::obj(&e, lk::P0, eternal_dragon());
    assert_eq!(pt(&e, bf_dragon), (5, 5));
    assert!(keywords(&e, bf_dragon).contains(KeywordSet::FLYING));

    // Plainscycle the copy in hand to put an Eternal Dragon into the graveyard.
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 2)]);
    activate(&mut e, lk::P0, eternal_dragon(), 0);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player, options, ..
    } = e.pending().clone()
    else {
        unreachable!();
    };
    e.apply(
        player,
        PlayerAction::ChooseObjects {
            objects: vec![options[0]],
        },
    )
    .unwrap();
    lk::settle(&mut e);
    assert!(in_graveyard(&e, lk::P0, eternal_dragon()).is_some());

    // Not offered in your main phase.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 3), (ManaColor::White, 2)],
    );
    assert!(!lk::offered(&e, eternal_dragon(), lk::P0, 1));

    // Not offered during opponent's upkeep.
    pass_until(&mut e, |e| {
        e.state().turn.active == lk::P1
            && e.state().turn.step == Step::Upkeep
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0)
    });
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 3), (ManaColor::White, 2)],
    );
    assert!(!lk::offered(&e, eternal_dragon(), lk::P0, 1));

    // Offered during your next upkeep, and returns Eternal Dragon to hand.
    pass_until(&mut e, |e| {
        e.state().turn.active == lk::P0
            && e.state().turn.step == Step::Upkeep
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0)
    });
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 3), (ManaColor::White, 2)],
    );
    assert!(lk::offered(&e, eternal_dragon(), lk::P0, 1));
    lk::use_ability(&mut e, lk::P0, eternal_dragon(), 1, &[], &[]);

    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert!(in_graveyard(&e, lk::P0, eternal_dragon()).is_none());
    assert!(in_hand(&e, lk::P0, eternal_dragon()).is_some());
}
