//! `crates/cards/sets/2004/src/chk/harsh_deceiver.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn harsh_deceiver() -> CardIndex {
    card_index("d83bf132-e67e-4af0-b236-4f7a32fa3dec")
}

/// Harsh Deceiver ({3}{W} 1/4 Spirit):
/// "{1}: Look at the top card of your library."
/// "{2}: Reveal the top card of your library. If it's a land card, untap this
/// creature and it gets +1/+1 until end of turn. Activate only once each turn."
#[test]
fn harsh_deceiver_peeks_and_untaps_with_pump_on_land_once_per_turn() {
    // Backing library is all Plains (land cards).
    let mut e = Duel::new(SEED, plains())
        .battlefield(0, &[harsh_deceiver()])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, lk::P0);

    let deceiver = lk::obj(&e, lk::P0, harsh_deceiver());

    // Ability 0: {1}: Look at the top card of your library.
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
    activate(&mut e, lk::P0, harsh_deceiver(), 0);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        prompt,
        ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!(player, lk::P0);
    assert_eq!(prompt, ChoicePrompt::LookAtLibrary);
    assert_eq!((min, max), (0, 0));
    assert_eq!(options.len(), 1);
    e.apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    lk::settle(&mut e);

    // Attack to tap Harsh Deceiver, then reveal top land in SecondMain.
    lk::attack(&mut e, &[deceiver]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert!(lk::tapped(&e, deceiver));

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 4)]);
    lk::use_ability(&mut e, lk::P0, harsh_deceiver(), 1, &[], &[]);

    assert!(
        !lk::tapped(&e, deceiver),
        "land reveal untaps Harsh Deceiver"
    );
    assert_eq!(
        pt(&e, deceiver),
        (2, 5),
        "land reveal pumps +1/+1 until EOT"
    );
    assert!(
        !lk::offered(&e, harsh_deceiver(), lk::P0, 1),
        "ability 1 can be activated only once each turn"
    );

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, deceiver), (1, 4), "pump expires at end of turn");
}

#[test]
fn harsh_deceiver_does_not_untap_or_pump_on_nonland() {
    // Backing library is all Grizzly Bears (nonland cards).
    let mut e = Duel::new(SEED, index::GRIZZLY_BEARS)
        .battlefield(0, &[harsh_deceiver()])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, lk::P0);

    let deceiver = lk::obj(&e, lk::P0, harsh_deceiver());
    lk::attack(&mut e, &[deceiver]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert!(lk::tapped(&e, deceiver));

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 2)]);
    lk::use_ability(&mut e, lk::P0, harsh_deceiver(), 1, &[], &[]);

    assert!(lk::tapped(&e, deceiver), "nonland leaves it tapped");
    assert_eq!(pt(&e, deceiver), (1, 4), "nonland gives no pump");
}
