//! Several decks for an AI's chair: the table's sets are read once for each
//! change the list shows, an older gateway is asked once, and another
//! session asks again.

#[allow(clippy::wildcard_imports)] // this module's own vocabulary
use super::*;

/// A room of this player's with one AI in it, which plays `deck`.
fn listing(deck: &str) -> LobbyEvent {
    LobbyEvent::Games(GameListing {
        games: vec![GameSummary {
            id: "g1".into(),
            state: "waiting".into(),
            yours: true,
            seats: vec![
                GameSeat {
                    seat: 0,
                    you: true,
                    taken: true,
                    deck: "Allytifact".into(),
                    ..GameSeat::default()
                },
                GameSeat {
                    seat: 1,
                    kind: SeatKind::Ai,
                    deck: deck.into(),
                    ..GameSeat::default()
                },
            ],
            ..GameSummary::default()
        }],
        total: 1,
        ..GameListing::default()
    })
}

/// Offline, so nothing else is asked as the room opens.
fn room() -> Lobby {
    let mut lobby = offline_lobby();
    assert!(lobby.host(GameMode::Open).is_some());
    lobby.apply(LobbyEvent::Seated(SeatHandover {
        game_id: "g1".into(),
        seat: 0,
        seat_token: String::new(),
        local: true,
    }));
    lobby.apply(listing("Victory"));
    lobby
}

fn asks(lobby: &mut Lobby) -> bool {
    match lobby.read_chair_decks() {
        None => false,
        Some(LobbyRequest::LoadChairDecks { game_id }) => {
            assert_eq!(game_id, "g1");
            true
        }
        Some(other) => panic!("another question: {other:?}"),
    }
}

fn table(names: &[&str]) -> LobbyEvent {
    LobbyEvent::ChairDecks(Reading::Table(TableDecks {
        chairs: vec![ChairDecks {
            seat: 1,
            decks: names
                .iter()
                .map(|name| ListedDeck {
                    deck_id: Some(format!("id-{name}")),
                    format: "commander".into(),
                    name: (*name).into(),
                })
                .collect(),
        }],
        max: 5,
        illegal: vec![ShelfVerdict {
            deck_id: "shelf-1".into(),
            legality: DeckLegality {
                standing: "illegal".into(),
                ..DeckLegality::default()
            },
        }],
    }))
}

#[test]
fn the_sets_are_read_when_the_room_opens_and_after_each_change_of_a_line() {
    let mut lobby = room();
    assert_eq!(lobby.several_decks(), Support::Unknown);
    assert!(asks(&mut lobby));
    assert!(lobby.refreshing(), "it is asked quietly");
    assert!(!asks(&mut lobby), "one question at a time");
    lobby.apply(table(&[]));
    assert_eq!(lobby.several_decks(), Support::Yes);
    assert_eq!(lobby.most_decks(), 5);
    lobby.apply(listing("Victory"));
    assert!(!asks(&mut lobby), "nothing changed");

    lobby.apply(listing("Elves / Goblins"));
    assert!(asks(&mut lobby));
    lobby.apply(table(&["Elves", "Goblins"]));
    assert_eq!(lobby.chair_decks("g1", 1).len(), 2);
    assert!(lobby.chair_decks("g1", 0).is_empty());
    assert!(lobby.chair_decks("another room", 1).is_empty());
}

#[test]
fn a_set_just_sent_is_read_again_though_its_line_reads_the_same() {
    let mut lobby = room();
    lobby.apply(listing("Elves / Elves"));
    assert!(asks(&mut lobby));
    lobby.apply(table(&["Elves", "Elves"]));
    let ids = vec!["d1".to_string(), "h1".to_string()];
    assert_eq!(
        lobby.set_chair_decks("g1", 1, ids.clone()),
        Some(LobbyRequest::SetChairDecks {
            game_id: "g1".into(),
            seat: 1,
            decks: ids,
        })
    );
    assert_eq!(
        lobby.set_chair_decks("g1", 1, Vec::new()),
        None,
        "one at a time"
    );
    lobby.apply(LobbyEvent::Moved);
    lobby.apply(listing("Elves / Elves"));
    assert!(asks(&mut lobby));
}

#[test]
fn a_gateway_that_does_not_know_the_question_is_asked_again_with_the_next_change() {
    let mut lobby = room();
    assert!(asks(&mut lobby));
    lobby.apply(LobbyEvent::ChairDecks(Reading::Unsupported));
    assert_eq!(lobby.several_decks(), Support::No);
    assert!(!asks(&mut lobby), "no loop of questions");
    // The empty 404 was a proxy's: the gateway behind it knows sets.
    lobby.apply(listing("Elves"));
    assert!(asks(&mut lobby));
    lobby.apply(table(&["Elves"]));
    assert_eq!(lobby.several_decks(), Support::Yes);
    // Decks it answers with one are not read again before the room changes.
    assert!(lobby.set_chair_decks("g1", 1, Vec::new()).is_some());
    lobby.apply(LobbyEvent::ChairDecks(Reading::Unsupported));
    assert_eq!(lobby.several_decks(), Support::No);
    assert!(!asks(&mut lobby));
    // The next room starts without that.
    lobby.leave_chair_decks();
    assert_eq!(lobby.several_decks(), Support::Unknown);
    assert!(asks(&mut lobby));
    lobby.apply(LobbyEvent::ChairDecks(Reading::Unsupported));
    // Another gateway may know it.
    lobby.sign_out();
    assert_eq!(lobby.several_decks(), Support::Unknown);
}

#[test]
fn an_answer_that_did_not_come_waits_for_the_next_change() {
    let mut lobby = room();
    assert!(asks(&mut lobby));
    lobby.apply(LobbyEvent::ChairDecks(Reading::Unread));
    assert_eq!(lobby.several_decks(), Support::Unknown);
    assert!(!asks(&mut lobby), "no loop of questions");
    lobby.apply(listing("Elves"));
    assert!(asks(&mut lobby));
}

/// Whoever sent a chair its decks learns once whether the table took them,
/// also when the feed speaks in between.
#[test]
fn a_choice_is_told_once_whether_the_table_took_it() {
    let mut lobby = room();
    assert!(asks(&mut lobby));
    lobby.apply(table(&[]));
    let shelf = |id: &str| {
        lobby
            .shelf_deck_illegal(id)
            .is_some_and(DeckLegality::illegal)
    };
    assert!(shelf("shelf-1"));
    assert!(!shelf("shelf-2"));
    let two = || vec!["a".to_string(), "b".to_string()];

    assert!(lobby.set_chair_decks("g1", 1, two()).is_some());
    lobby.watch_choice(false);
    lobby.apply(listing("Victory"));
    assert_eq!(lobby.choice_ended(), None, "the feed is no answer");
    lobby.apply(LobbyEvent::Moved);
    assert_eq!(lobby.choice_ended(), Some(true));
    assert_eq!(lobby.choice_ended(), None);

    lobby.apply(listing("a / b"));
    assert!(lobby.set_chair_decks("g1", 1, two()).is_some());
    lobby.watch_choice(false);
    lobby.apply(LobbyEvent::Failed("no".into()));
    assert_eq!(lobby.choice_ended(), Some(false));
    assert_eq!(lobby.status(), "no", "the player pressed for it");
}

/// Decks an AI brings from its last table are nobody's press: where this
/// table refuses them, nothing is said and no sheet opens.
#[test]
fn decks_nobody_pressed_for_are_refused_without_a_word() {
    let refusals = [
        LobbyEvent::Failed("no".into()),
        LobbyEvent::DeckRefused(baylee_cardtext::DeckRefusal::default()),
    ];
    for refusal in refusals {
        let mut lobby = room();
        assert!(asks(&mut lobby));
        lobby.apply(table(&[]));
        assert!(lobby.set_chair_decks("g1", 1, vec!["a".into()]).is_some());
        lobby.watch_choice(true);
        lobby.apply(refusal);
        assert_eq!(lobby.choice_ended(), Some(false));
        assert!(!lobby.busy());
        assert_eq!(lobby.status(), "");
        assert!(lobby.refusal().is_none());
    }
}

/// Every local table has the same id: the last one's decks are not the next
/// one's, though its chairs read the same.
#[test]
fn a_table_that_was_left_is_not_the_next_ones() {
    let mut lobby = room();
    assert!(asks(&mut lobby));
    lobby.apply(table(&["Elves", "Goblins"]));
    assert_eq!(lobby.chair_decks("g1", 1).len(), 2);
    lobby.leave_chair_decks();
    assert!(lobby.chair_decks("g1", 1).is_empty());
    assert_eq!(lobby.several_decks(), Support::Yes, "the same server");
    assert!(asks(&mut lobby));
}
