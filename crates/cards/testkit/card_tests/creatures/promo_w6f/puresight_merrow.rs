//! `cards/creatures/promo_w6f/puresight_merrow.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn puresight_merrow() -> CardIndex {
    card_index("012c665c-24b1-49d6-b575-2b4ee1c3a833")
}

/// Puresight Merrow ({W/U}{W/U} 2/2 Merfolk Wizard):
/// "{W/U}, {Q}: Look at the top card of your library. You may exile that card."
#[test]
fn puresight_merrow_untaps_to_look_at_top_card_and_may_exile_or_leave_it() {
    // Exile the top card.
    let mut e = lk::game(SEED, &[puresight_merrow()], &[], &[lightning_bolt()], &[]);
    let merrow = lk::obj(&e, lk::P0, puresight_merrow());
    let top_bolt = hand_to_library_top(&mut e, lk::P0, lightning_bolt());
    assert_eq!(pt(&e, merrow), (2, 2));

    // Cannot pay {Q} while untapped.
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    assert!(!lk::offered(&e, puresight_merrow(), lk::P0, 0));

    // Attack to tap it, then activate {W/U}, {Q} in second main.
    let _ = lk::attack(&mut e, &[merrow]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert!(lk::tapped(&e, merrow));

    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    assert!(lk::offered(&e, puresight_merrow(), lk::P0, 0));
    activate(&mut e, lk::P0, puresight_merrow(), 0);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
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
    assert_eq!((min, max), (0, 1));
    assert_eq!(options, vec![top_bolt]);
    e.apply(
        player,
        PlayerAction::ChooseObjects {
            objects: vec![top_bolt],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert!(!lk::tapped(&e, merrow));
    assert_eq!(lk::zone_of(&e, top_bolt), Zone::Exile);

    // Choose not to exile: card stays on top of library.
    let mut e2 = lk::game(SEED, &[puresight_merrow()], &[], &[lightning_bolt()], &[]);
    let merrow2 = lk::obj(&e2, lk::P0, puresight_merrow());
    let top_bolt2 = hand_to_library_top(&mut e2, lk::P0, lightning_bolt());
    let _ = lk::attack(&mut e2, &[merrow2]);
    lk::block(&mut e2, &[]);
    lk::through_combat(&mut e2);
    lk::float(&mut e2, lk::P0, &[(ManaColor::Blue, 1)]);
    activate(&mut e2, lk::P0, puresight_merrow(), 0);
    pass_until(&mut e2, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e2.apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    lk::settle(&mut e2);

    assert!(!lk::tapped(&e2, merrow2));
    assert_eq!(lk::zone_of(&e2, top_bolt2), Zone::Library);
}
