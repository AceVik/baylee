use super::*;
use baylee_engine::choice::{ArrangePlace, ArrangePrompt};

#[test]
fn library_orders_round_trip_through_the_policy() {
    let deck = crate::housedeck::HouseDeck::named("victory").unwrap();
    let preset = crate::selfplay::table_for(
        42,
        &[&deck, &deck],
        &[baylee_core::preset::AIProfile::STEADY; 2],
        &[],
    );
    let session = baylee_gamehost::Session::new(&preset).unwrap();
    let view = session.observe_view(PlayerId::new(0));
    let (a, b) = (view.hand[0].id, view.hand[1].id);
    let check = |piles, ordered| {
        let pending = Pending::Arrange {
            player: view.seat,
            cards: vec![a, b],
            piles,
            prompt: ArrangePrompt::Order,
        };
        let state = encode_state4(&view, Some(&pending), None, &[]);
        let candidates = encode_candidates4(&state, &view, &pending);
        let action = PlayerAction::Arrange { piles: ordered };
        let label = encode_executed_action4(&candidates, &pending, &action).expect("order label");
        assert_eq!(
            decode_action4(&candidates, &view, &pending, &label),
            Some(action)
        );
    };
    for place in [ArrangePlace::LibraryTop, ArrangePlace::LibraryBottom] {
        let pile = ArrangePile::all_of(place, 2);
        check(vec![pile], vec![vec![a, b]]);
        check(vec![pile], vec![vec![b, a]]);
    }
    check(
        vec![
            ArrangePile::up_to(ArrangePlace::LibraryTop, 2),
            ArrangePile::up_to(ArrangePlace::LibraryBottom, 2),
        ],
        vec![vec![b], vec![a]],
    );
}
