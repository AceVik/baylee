//! `cards/creatures/promo_w1a/argothian_wurm.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn argothian_wurm() -> CardIndex {
    card_index("f8aa1893-60e5-439e-9316-872a9f6b6c94")
}

/// Argothian Wurm ({3}{G} 6/6 Wurm, Trample):
/// "When this creature enters, any player may sacrifice a land of their choice.
/// If a player does, put this creature on top of its owner's library."
#[test]
fn argothian_wurm_goes_to_library_top_when_opponent_sacrifices_a_land() {
    let mut e = lk::game(SEED, &[forest()], &[island()], &[argothian_wurm()], &[]);
    let their_island = lk::obj(&e, lk::P1, island());

    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 4)]);
    cast_with_floating(&mut e, lk::P0, argothian_wurm());

    // APNAP: active player P0 is asked first and declines; P1 accepts and sacrifices Island.
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    assert!(matches!(e.pending(), Pending::YesNo { player, .. } if *player == lk::P0));
    lk::yes_no(&mut e, false);

    assert!(matches!(e.pending(), Pending::YesNo { player, .. } if *player == lk::P1));
    lk::yes_no(&mut e, true);

    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        prompt,
        ..
    } = e.pending().clone()
    else {
        panic!("expected land sacrifice choice, got {:?}", e.pending());
    };
    assert_eq!(player, lk::P1);
    assert_eq!((min, max), (1, 1));
    assert_eq!(prompt, ChoicePrompt::CostSacrifice);
    assert_eq!(options, vec![their_island]);
    e.apply(
        lk::P1,
        PlayerAction::ChooseObjects {
            objects: vec![their_island],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert!(in_graveyard(&e, lk::P1, island()).is_some());
    assert!(on_battlefield(&e, lk::P0, argothian_wurm()).is_none());
    let top = *e
        .state()
        .zones
        .list(ZoneLocation::Library(lk::P0))
        .last()
        .expect("library has a top card");
    assert_eq!(
        e.state().object(top).and_then(|o| o.card).map(|c| c.index),
        Some(argothian_wurm()),
        "Argothian Wurm was placed on top of its owner's library"
    );
}

#[test]
fn argothian_wurm_stays_on_battlefield_when_no_player_sacrifices_a_land() {
    let mut e = lk::game(SEED, &[forest()], &[island()], &[argothian_wurm()], &[]);

    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 4)]);
    cast_with_floating(&mut e, lk::P0, argothian_wurm());
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, false);
    lk::yes_no(&mut e, false);
    lk::settle(&mut e);

    let wurm = lk::obj(&e, lk::P0, argothian_wurm());
    assert_eq!(pt(&e, wurm), (6, 6));
    assert!(keywords(&e, wurm).contains(KeywordSet::TRAMPLE));
    assert!(on_battlefield(&e, lk::P0, forest()).is_some());
    assert!(on_battlefield(&e, lk::P1, island()).is_some());
}
