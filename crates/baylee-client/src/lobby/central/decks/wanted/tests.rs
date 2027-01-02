use std::collections::BTreeMap;

use baylee_client_core::lobby::{
    DeckSummary, LobbyEvent,
    shelf::portrait::{Portrait, Style},
};
use uuid::Uuid;

use super::*;
use crate::lobby::central::{self, Handle};

fn deck(missing: &[u32]) -> DeckSummary {
    DeckSummary {
        id: Uuid::now_v7().to_string(),
        missing: missing.to_vec(),
        style: Some(Style::Unclear),
        ..DeckSummary::default()
    }
}

/// Signed in at Central and at a gateway, with these decks on the shelf and
/// listed by Central.
fn shelf(decks: Vec<DeckSummary>) -> (LobbyState, Handle) {
    let mut state = LobbyState::default();
    let handle = Handle::unavailable_for_test();
    central::restored_for_test(&mut state, Vec::new());
    state.central.as_mut().unwrap().handle = Some(handle.clone());
    state.gateway = "https://gateway.example.invalid/".to_owned();
    let _ = state.lobby.apply(LobbyEvent::LoggedIn {
        token: "a token".to_owned(),
        username: None,
    });
    list(&handle, &decks);
    let _ = state.lobby.apply(LobbyEvent::Decks(decks));
    (state, handle)
}

fn list(handle: &Handle, decks: &[DeckSummary]) {
    let heads = decks
        .iter()
        .map(|deck| (super::super::id(&deck.id).unwrap(), 1));
    handle.listed.replace(heads.collect::<BTreeMap<_, _>>());
}

#[test]
fn the_gateway_is_told_the_cards_and_nothing_else() {
    let (state, _) = shelf(vec![deck(&[9, 4]), deck(&[4])]);
    let cards = Wanted::default()
        .due(&state, &Backfill::default(), 1.0)
        .expect("a list");
    assert_eq!(cards, [4, 9]);
    let sent = request(&state, &cards).expect("a request");
    assert_eq!(sent.method, ehttp::Method::PUT);
    assert_eq!(sent.url, "https://gateway.example.invalid/cards/wanted");
    assert_eq!(sent.body, br#"{"cards":[4,9]}"#);
    assert_eq!(sent.headers.get("Authorization"), Some("Bearer a token"));
}

#[test]
fn it_is_told_once_and_again_for_another_gateway() {
    let (mut state, _) = shelf(vec![deck(&[9])]);
    let mut wanted = Wanted::default();
    let nothing = Backfill::default();
    assert_eq!(wanted.due(&state, &nothing, 1.0), Some(vec![9]));
    assert_eq!(wanted.due(&state, &nothing, 2.0), None);
    state.gateway_epoch += 1;
    assert_eq!(wanted.due(&state, &nothing, 3.0), Some(vec![9]));
}

#[test]
fn a_shelf_that_is_still_coming_is_not_told() {
    let nothing = Backfill::default();
    let due = |state: &LobbyState| Wanted::default().due(state, &nothing, 1.0);
    // Central's list is known here, and the rows are still those before it.
    let (state, handle) = shelf(vec![deck(&[9])]);
    let more = [state.lobby.decks()[0].clone(), deck(&[4])];
    list(&handle, &more);
    assert_eq!(due(&state), None);
    // A deck nobody has read yet.
    let (state, _) = shelf(vec![
        deck(&[9]),
        DeckSummary {
            style: None,
            ..deck(&[])
        },
    ]);
    assert_eq!(due(&state), None);
    // No list has come: an empty shelf is not a shelf without cards.
    let (mut state, _) = shelf(Vec::new());
    assert_eq!(due(&state), Some(vec![]));
    state.central.as_mut().unwrap().handle = Some(Handle::unavailable_for_test());
    assert_eq!(due(&state), None);
}

#[test]
fn without_an_account_or_a_gateway_nothing_is_told() {
    let nothing = Backfill::default();
    let due = |state: &LobbyState| Wanted::default().due(state, &nothing, 1.0);
    let (mut state, _) = shelf(vec![deck(&[9])]);
    assert!(due(&state).is_some());
    state.central.as_mut().unwrap().handle = None;
    assert_eq!(due(&state), None, "an account of this gateway alone");
    let (mut state, _) = shelf(vec![deck(&[9])]);
    state.lobby.sign_out();
    assert_eq!(due(&state), None, "at Central, and at no gateway");
}

/// The shelf knows every card a deck waits for, not only those it has room for.
#[test]
fn a_portrait_names_every_missing_card() {
    let rows: Vec<String> = baylee_cards::pool::every_row()
        .iter()
        .filter(|card| !baylee_cards::plays(baylee_core::ids::CardIndex::new(card.index)))
        .take(20)
        .map(|card| format!("1 {}", card.english_name))
        .collect();
    let mut row = deck(&[]);
    Portrait::of("freeform", &rows, &[], &[]).apply(&mut row);
    assert_eq!(row.missing.len(), 20);
}
