//! The host removes a seated player before the game: what the host may ask
//! for, and what the removed player's client makes of the next list. And the
//! room that is gone altogether, with the gateway that kept it.

#[allow(clippy::wildcard_imports)] // this module's own vocabulary
use super::*;
use crate::i18n::Phrase;

/// The table as the reader of the list has it, who sits on `mine` if
/// anywhere.
fn table(mine: Option<u32>, removed: Option<u64>) -> GameSummary {
    let people = ["Ava#0001", "Bruno#0002", "Clio#0003"];
    let seats = (0..).zip(people).map(|(seat, name)| {
        let here = seat == 0 || seat == 2 || mine == Some(seat);
        GameSeat {
            seat,
            taken: here,
            player: here.then(|| name.to_owned()),
            you: mine == Some(seat),
            host: seat == 0,
            removable: mine == Some(0) && here && seat > 0,
            ..GameSeat::default()
        }
    });
    GameSummary {
        id: "g1".into(),
        name: "Evening".into(),
        state: "waiting".into(),
        yours: mine == Some(0),
        seats: seats.collect(),
        removed,
        ..GameSummary::default()
    }
}

fn listed(lobby: &mut Lobby, table: GameSummary) -> Option<LobbyRequest> {
    lobby.apply(LobbyEvent::Games(GameListing::of(vec![table])))
}

fn sits(lobby: &mut Lobby, seat: u32) {
    lobby.apply(LobbyEvent::Seated(SeatHandover {
        game_id: "g1".into(),
        seat,
        seat_token: "st".into(),
        local: false,
    }));
    listed(lobby, table(Some(seat), None));
    if lobby.busy() {
        // What a host's room asks for beside the list.
        lobby.apply(LobbyEvent::HostedProfiles(Vec::new()));
    }
    assert!(lobby.awaiting().is_some());
}

#[test]
fn a_removed_player_is_told_once_and_is_back_in_the_lobby() {
    let mut lobby = seated_lobby();
    sits(&mut lobby, 1);
    // The whole list again: the last one was this table's.
    let next = listed(&mut lobby, table(None, Some(7)));
    assert_eq!(next, Some(LobbyRequest::ListGames(lobby.query())));
    assert_eq!(lobby.awaiting(), None);
    assert_eq!(*lobby.screen(), Screen::Table);
    let said = Phrase::RemovedFromTable.fill(lobby.lang(), &["Evening"]);
    assert_eq!(lobby.status(), said);
    assert_eq!(lobby.tone(), Tone::Refusal);
    assert!(!lobby.status_quiet(), "it is news to them");
    // and it stands after the list it asked for, which starts nothing anew
    assert_eq!(listed(&mut lobby, table(None, Some(7))), None);
    assert_eq!(lobby.status(), said);
}

#[test]
fn a_chair_that_is_merely_gone_is_no_removal() {
    let mut lobby = seated_lobby();
    sits(&mut lobby, 1);
    // A list written before they sat down.
    listed(&mut lobby, table(None, None));
    assert!(lobby.awaiting().is_some());
    assert_ne!(
        lobby.status(),
        Phrase::RemovedFromTable.fill(lobby.lang(), &["Evening"])
    );
}

/// A gateway that restarted has none of its waiting rooms, and says so only
/// by not listing them.
#[test]
fn a_room_the_gateway_no_longer_knows_is_said_to_be_gone() {
    let mut lobby = seated_lobby();
    sits(&mut lobby, 0);
    let nothing = || LobbyEvent::Games(GameListing::of(Vec::new()));
    let gone = Phrase::ReturnTableGone.text(lobby.lang());

    // It may be a list from before they sat down: asked for again.
    let again = lobby.apply(nothing());
    assert_eq!(again, Some(LobbyRequest::ListGames(lobby.query())));
    assert!(lobby.awaiting().is_some(), "one list alone says nothing");
    assert_eq!(lobby.games().len(), 1, "and the room stays up meanwhile");
    assert_ne!(lobby.status(), gone);
    listed(&mut lobby, table(Some(0), None));

    // Missing once more is a first time again; missing twice is gone.
    lobby.apply(nothing());
    assert!(lobby.awaiting().is_some());
    let next = lobby.apply(nothing());
    assert_eq!(lobby.awaiting(), None);
    assert_eq!(next, Some(LobbyRequest::ListGames(lobby.query())));
    assert_eq!(*lobby.screen(), Screen::Table);
    assert_eq!(lobby.status(), gone);
    assert_eq!(lobby.tone(), Tone::Refusal);
    lobby.apply(nothing());
    assert_eq!(lobby.status(), gone, "said once, and it stands");
}

/// The feed may show the room closed before the answer to leaving it comes.
#[test]
fn a_room_the_player_leaves_is_not_reported_as_gone() {
    let mut lobby = seated_lobby();
    sits(&mut lobby, 0);
    let gone = Phrase::ReturnTableGone.text(lobby.lang());
    assert!(lobby.leave_table("g1").is_some());
    for _ in 0..3 {
        let next = lobby.apply(LobbyEvent::Games(GameListing::of(Vec::new())));
        assert_eq!(next, None, "nothing is asked while the leaving is out");
        assert_ne!(lobby.status(), gone);
    }
    lobby.apply(LobbyEvent::Left);
    assert_eq!(lobby.awaiting(), None);
    lobby.apply(LobbyEvent::Games(GameListing::of(Vec::new())));
    assert_ne!(lobby.status(), gone);

    // A leaving that failed proves nothing either way: the list counts again.
    sits(&mut lobby, 0);
    assert!(lobby.leave_table("g1").is_some());
    lobby.apply(LobbyEvent::Failed("no".into()));
    lobby.apply(LobbyEvent::Games(GameListing::of(Vec::new())));
    lobby.apply(LobbyEvent::Games(GameListing::of(Vec::new())));
    assert_eq!(lobby.awaiting(), None);
    assert_eq!(lobby.status(), gone);
}

/// A search leaves out the player's own table, and proves nothing by it.
#[test]
fn a_search_does_not_take_the_room_away() {
    let mut lobby = seated_lobby();
    sits(&mut lobby, 0);
    lobby.set_field(Field::Search, "somebody else");
    for _ in 0..3 {
        lobby.apply(LobbyEvent::Games(GameListing::of(Vec::new())));
    }
    assert!(lobby.awaiting().is_some());
    assert_eq!(lobby.games().len(), 1);
}

#[test]
fn an_old_word_about_a_removal_does_not_take_the_new_seat() {
    let mut lobby = seated_lobby();
    sits(&mut lobby, 1);
    listed(&mut lobby, table(None, Some(7)));
    listed(&mut lobby, table(None, Some(7)));
    sits(&mut lobby, 1);
    // on its way since before they sat down again
    listed(&mut lobby, table(None, Some(7)));
    assert!(lobby.awaiting().is_some(), "they have the seat");
    // removed once more
    listed(&mut lobby, table(None, Some(9)));
    assert_eq!(lobby.awaiting(), None);
}

#[test]
fn the_host_removes_whom_they_see_and_nobody_else() {
    let mut lobby = seated_lobby();
    sits(&mut lobby, 0);
    for (seat, player) in [(0, "Ava#0001"), (1, "Bruno#0002"), (2, "Bruno#0002")] {
        assert_eq!(lobby.remove_player("g1", seat, player), None, "{player}");
    }
    assert_eq!(
        lobby.remove_player("g1", 2, "Clio#0003"),
        Some(LobbyRequest::RemovePlayer {
            game_id: "g1".into(),
            seat: 2,
            player: "Clio#0003".into(),
        })
    );
    assert_eq!(
        lobby.remove_player("g1", 2, "Clio#0003"),
        None,
        "one at a time"
    );
    assert_eq!(
        lobby.apply(LobbyEvent::Moved),
        Some(LobbyRequest::ListGames(lobby.query()))
    );
}

/// An older gateway has never heard of it, and a guest is given nothing.
#[test]
fn nobody_is_removable_without_the_gateways_word() {
    let old = r#"{"seat":1,"taken":true,"player":"Bruno#0002"}"#;
    let old: GameSeat = serde_json::from_str(old).unwrap();
    assert!(!old.removable);
    let old: GameSummary =
        serde_json::from_str(r#"{"id":"g1","state":"waiting","seats":[]}"#).unwrap();
    assert_eq!(old.removed, None);
    let mut lobby = seated_lobby();
    sits(&mut lobby, 1);
    assert_eq!(lobby.remove_player("g1", 2, "Clio#0003"), None);
}
