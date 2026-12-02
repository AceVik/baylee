//! `crates/cards/sets/1997/src/por/withering_gaze.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn withering_gaze() -> CardIndex {
    card_index("9225016d-adfd-43c6-99cd-d41a7e0d35d6")
}

/// Withering Gaze ({2}{U}) makes target opponent publicly reveal their hand
/// and draws one card for each Forest and green card in it (counting a card
/// that is both a Forest and green, such as Dryad Arbor, only once).
#[test]
fn withering_gaze_reveals_opponents_hand_and_draws_for_each_forest_or_green_card() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(4047, plains())
        .battlefield(0, &[island(); 3])
        .hand(0, &[withering_gaze()])
        .hand(
            1,
            &[
                forest(),
                index::GRIZZLY_BEARS,
                index::DRYAD_ARBOR,
                mountain(),
                sol_ring(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p1_hand_before = engine.state().zones.list(ZoneLocation::Hand(p1)).clone();
    let lib_before = library_size(&engine, p0);
    let journal_before = engine.state().journal.len();

    cast_from_hand(&mut engine, p0, withering_gaze());
    let Pending::ChoosePlayer { player, options } = engine.pending().clone() else {
        panic!(
            "expected target opponent choice, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(player, p0);
    assert_eq!(options, vec![p1], "Withering Gaze targets an opponent");
    engine.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();

    pass_until(&mut engine, |e| at_rest(e, p0));

    // Forest (+1) + Grizzly Bears (+1) + Dryad Arbor (+1, not +2) = 3 cards drawn.
    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(p0)).len(), 3);
    assert_eq!(library_size(&engine, p0), lib_before - 3);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p1)),
        &p1_hand_before,
        "opponent keeps their revealed hand intact"
    );
    assert!(
        engine.state().journal.entries()[journal_before..]
            .iter()
            .any(|e| matches!(
                &e.event,
                GameEvent::Revealed { player, cards }
                    if *player == p1 && cards.len() == p1_hand_before.len()
            )),
        "target opponent's hand must be publicly revealed"
    );
    assert!(in_graveyard(&engine, p0, withering_gaze()).is_some());
}
