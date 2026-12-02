//! `cards/sets/2001/src/ody/predict.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "72a7faa0-cb0c-4841-84f3-e340b19fe045"
fn predict() -> CardIndex {
    card_index("72a7faa0-cb0c-4841-84f3-e340b19fe045")
}

/// `Predict` ({1}{U}): names a card, mills target player 1 card, and draws two
/// cards if a card with the chosen name was milled this way.
#[test]
fn predict_draws_two_when_milled_card_matches_chosen_name() {
    let mut engine = lk::game(SEED, &[], &[], &[predict()], &[index::GRIZZLY_BEARS]);
    let top = hand_to_library_top(&mut engine, P1, index::GRIZZLY_BEARS);

    lk::float(&mut engine, P0, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut engine, P0, predict());
    match engine.pending().clone() {
        Pending::ChoosePlayer { options, .. } => {
            assert!(options.contains(&P0) && options.contains(&P1));
            engine.apply(P0, PlayerAction::ChoosePlayer(P1)).unwrap();
        }
        Pending::ChooseTargets { .. } => lk::aim(&mut engine, &[], &[P1]),
        other => panic!("expected target player prompt, got {other:?}"),
    }

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCardName { .. })
    });
    engine
        .apply(
            P0,
            PlayerAction::ChooseCardName {
                card: index::GRIZZLY_BEARS,
                face: 0,
            },
        )
        .unwrap();
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, top), Zone::Graveyard);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(P0)).len(),
        2,
        "matching the milled card's name draws two cards"
    );
}

/// When the milled card does not have the chosen name, `Predict` draws only one card.
#[test]
fn predict_draws_one_when_milled_card_does_not_match() {
    let mut engine = lk::game(SEED, &[], &[], &[predict()], &[index::HILL_GIANT]);
    let top = hand_to_library_top(&mut engine, P1, index::HILL_GIANT);

    lk::float(&mut engine, P0, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut engine, P0, predict());
    match engine.pending().clone() {
        Pending::ChoosePlayer { .. } => {
            engine.apply(P0, PlayerAction::ChoosePlayer(P1)).unwrap();
        }
        Pending::ChooseTargets { .. } => lk::aim(&mut engine, &[], &[P1]),
        other => panic!("expected target player prompt, got {other:?}"),
    }

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCardName { .. })
    });
    engine
        .apply(
            P0,
            PlayerAction::ChooseCardName {
                card: index::GRIZZLY_BEARS,
                face: 0,
            },
        )
        .unwrap();
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, top), Zone::Graveyard);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(P0)).len(),
        1,
        "missing the named card draws only one card"
    );
}
