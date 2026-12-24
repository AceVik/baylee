//! An administrator closes a table that is not being played: what the clients
//! of whoever sat there make of the next list.

#[allow(clippy::wildcard_imports)] // this module's own vocabulary
use super::*;
use crate::i18n::Phrase;

fn listing(ids: &[&str], closed: &[(&str, &str)]) -> GameListing {
    let games = ids.iter().map(|id| GameSummary {
        id: (*id).into(),
        name: "Evening".into(),
        state: "waiting".into(),
        ..GameSummary::default()
    });
    let mut listing = GameListing::of(games.collect());
    listing.closed = closed
        .iter()
        .map(|(id, name)| ClosedTable {
            id: (*id).into(),
            name: (*name).into(),
            reason: "maintenance".into(),
        })
        .collect();
    listing
}

fn sits(lobby: &mut Lobby) {
    lobby.apply(LobbyEvent::Seated(SeatHandover {
        game_id: "g1".into(),
        seat: 1,
        seat_token: "st".into(),
        local: false,
    }));
    lobby.apply(LobbyEvent::Games(listing(&["g1"], &[])));
    assert!(lobby.awaiting().is_some());
}

fn said(lobby: &Lobby, table: &str) -> String {
    Phrase::TableClosedByAdmin.fill(lobby.lang(), &[table, "maintenance"])
}

/// The table is in no list any more, so the note is all there is; without it
/// the client would wait at a table that is gone.
#[test]
fn whoever_waited_at_a_closed_table_is_told_why_and_back_in_the_lobby() {
    let mut lobby = seated_lobby();
    sits(&mut lobby);
    // The room had no name of its own at the gateway: the list's was read.
    let next = lobby.apply(LobbyEvent::Games(listing(&[], &[("g1", "")])));
    assert_eq!(next, Some(LobbyRequest::ListGames(lobby.query())));
    assert_eq!(lobby.awaiting(), None);
    assert_eq!(*lobby.screen(), Screen::Table);
    assert_eq!(lobby.status(), said(&lobby, "Evening"));
    assert!(!lobby.status_quiet(), "it is news to them");
    lobby.clear_status();
    let again = lobby.apply(LobbyEvent::Games(listing(&[], &[("g1", "")])));
    assert_eq!(again, None);
    assert_eq!(lobby.status(), "", "once is enough");
}

/// While a search is typed the own table is kept in the list although the
/// answer does not name it. A closed one is not.
#[test]
fn a_search_does_not_keep_a_closed_table() {
    let mut lobby = seated_lobby();
    sits(&mut lobby);
    lobby.set_field(Field::Search, "something else");
    lobby.apply(LobbyEvent::Games(listing(&[], &[("g1", "Evening")])));
    assert_eq!(lobby.awaiting(), None);
    assert!(lobby.games().is_empty());
}

/// A draft is no table this client waits at, and the chair may have been given
/// after the list was written.
#[test]
fn a_draft_is_told_of_as_well_and_a_late_chair_is_given_up() {
    let mut lobby = seated_lobby();
    let closed = [("d1", "Friday"), ("g1", "Evening")];
    assert_eq!(
        lobby.apply(LobbyEvent::Games(listing(&[], &closed[..1]))),
        None
    );
    assert_eq!(lobby.status(), said(&lobby, "Friday"));
    lobby.apply(LobbyEvent::Games(listing(&[], &closed)));
    assert_eq!(lobby.status(), said(&lobby, "Evening"), "only the new one");
    lobby.apply(LobbyEvent::Seated(SeatHandover {
        game_id: "g1".into(),
        seat: 1,
        seat_token: "st".into(),
        local: false,
    }));
    lobby.apply(LobbyEvent::Games(listing(&[], &closed)));
    assert_eq!(lobby.awaiting(), None);
}

/// An older gateway says nothing of it.
#[test]
fn a_list_without_the_note_reads_as_before() {
    let old: GameListing = serde_json::from_str(r#"{"games":[]}"#).unwrap();
    assert!(old.closed.is_empty());
}
