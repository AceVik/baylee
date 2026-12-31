//! A chair's set: what the table reads of it, and that a draw is one deck of
//! it, written and taken back whole.

use super::*;
use crate::lobby::{Delegate, LobbyState};
use std::collections::HashMap;

fn deck(id: &str, format: &str) -> Deck {
    Deck {
        id: id.into(),
        account_id: "host".into(),
        kind: "account".into(),
        name: format!("Deck {id}"),
        format: format.into(),
        description: None,
        origin: None,
        version: 1,
        cards: vec!["60 Forest".into()],
        sideboard: vec![],
        commanders: vec![],
        sleeve: None,
        playmat: None,
        updated_at: 0,
        offered: true,
    }
}

fn ai(seat: usize, ids: &[&str]) -> LobbySeat {
    let mut chair = LobbySeat::open(seat);
    chair.kind = SeatKind::Ai;
    chair.give_set(
        ids.iter()
            .map(|id| deck(id, "freeform"))
            .collect::<Vec<_>>(),
    );
    chair
}

fn table() -> LobbyGame {
    let mut game = LobbyGame::blank("table".into(), 1);
    game.seats = vec![ai(0, &[]), ai(1, &["a", "b", "c"]), ai(2, &["d", "e"])];
    game
}

fn dealt_ids(game: &LobbyGame) -> Vec<Option<String>> {
    game.seats
        .iter()
        .map(|seat| seat.deck.as_ref().map(|deck| deck.id.clone()))
        .collect()
}

#[test]
fn no_deck_and_one_deck_are_no_set() {
    let house = ai(0, &[]);
    assert_eq!(
        (house.deck_name.as_str(), house.assigned()),
        ("Victory", false)
    );
    let one = ai(0, &["a"]);
    assert!(one.pool.is_empty());
    assert_eq!(one.deck.as_ref().map(|deck| deck.id.as_str()), Some("a"));
    let mut open = LobbySeat::open(0);
    open.give_set(Vec::<Deck>::new());
    assert_eq!(open.deck_name, "");
}

#[test]
fn a_waiting_chair_with_a_set_has_no_deck_to_be_read() {
    let chair = ai(1, &["a", "b"]);
    assert!(chair.deck.is_none() && chair.assigned() && chair.ready());
    assert_eq!(chair.deck_name, "Deck a / Deck b");
    assert_eq!(chair.deck_format(), Some("freeform"));
    assert!(chair.mcp_deck_locked(), "the host chose it");
    let mut mixed = LobbySeat::open(1);
    mixed.give_set(vec![deck("a", "commander"), deck("b", "modern")]);
    assert_eq!(mixed.deck_format(), Some(FREEFORM));
    // The format would tell which of the two was drawn.
    mixed.deck = mixed.pool.first().map(|one| Deck::clone(&one.deck));
    assert_eq!(mixed.deck_format(), Some(FREEFORM));
}

#[test]
fn each_chair_with_a_set_is_dealt_the_deck_that_was_drawn_for_it() {
    let mut game = table();
    let mut asked = Vec::new();
    let draw = game.draw_decks(|count| {
        asked.push(count);
        count - 1
    });
    assert_eq!(asked, [3, 2], "one draw a set, over the whole of it");
    let seen = game.dealt(&draw, dealt_ids);
    assert_eq!(seen, [None, Some("c".into()), Some("e".into())]);
    assert_eq!(
        dealt_ids(&game),
        [None, None, None],
        "reading leaves no trace"
    );

    game.deal(&draw);
    game.state = LobbyState::Playing;
    assert_eq!(dealt_ids(&game), [None, Some("c".into()), Some("e".into())]);
    assert_eq!(game.seats[1].pool.len(), 3);
    assert_eq!(
        game.seats[1].deck_name, "Deck a / Deck b / Deck c",
        "the listing never says which"
    );
    game.undeal();
    assert_eq!(dealt_ids(&game), [None, None, None]);
}

#[test]
fn a_deck_taken_out_of_the_set_since_the_draw_is_not_dealt() {
    let mut game = table();
    let draw = game.draw_decks(|_| 0);
    game.seats[1].give_set(vec![deck("b", "freeform"), deck("c", "freeform")]);
    let seen = game.dealt(&draw, dealt_ids);
    assert_eq!(seen[1], None, "and never the one that took its place");
}

#[test]
fn the_next_table_has_the_set_and_no_draw() {
    let mut game = table();
    game.deal(&game.draw_decks(|_| 1));
    game.seats[2].kind = SeatKind::Human;
    game.seats[2].delegate = Some(Delegate {
        mcp: true,
        by: "host".into(),
        name: "MCP-P3".into(),
        ready: true,
        reported: false,
    });
    let next = LobbyGame::rematch_of(&game, "next".into(), 2);
    assert_eq!(dealt_ids(&next), [None, None, None]);
    assert_eq!(next.seats[1].pool.len(), 3);
    assert!(next.seats[1].ready());
    // The model is gone and its chair waits, with the host's decks on it.
    assert!(next.seats[2].delegate.is_none() && !next.seats[2].ready());
    assert_eq!(next.seats[2].deck_name, "Deck d / Deck e");
}

#[test]
fn a_deleted_owner_leaves_only_the_rooms_copies() {
    let mut game = table();
    game.seats[0] = ai(0, &["mirror"]);
    let mut other = deck("e", "freeform");
    other.account_id = "another".into();
    game.seats[2].give_set(vec![deck("d", "freeform"), other.clone()]);
    game.deal(&game.draw_decks(|_| 1));
    let mut lobby = crate::lobby::Lobby::default();
    lobby.games.insert(game.id.clone(), game);
    assert!(lobby.forget_account("host", 10));
    assert!(!lobby.forget_account("host", 11));
    let seats = &lobby.games["table"].seats;
    for seat in seats {
        for copy in seat
            .deck
            .iter()
            .chain(seat.pool.iter().map(|one| &*one.deck))
        {
            if copy.id != other.id {
                assert!(copy.account_id.is_empty());
                assert_eq!(copy.kind, crate::routes::SUBMITTED);
                assert_eq!(copy.cards, ["60 Forest"]);
            }
        }
    }
    assert_ne!(seats[0].deck.as_ref().unwrap().id, "mirror");
    assert_eq!(seats[1].deck.as_ref().unwrap(), &*seats[1].pool[1].deck);
    assert_eq!(seats[2].deck.as_ref(), Some(&other));
}

#[test]
fn a_rematch_plays_the_set_as_it_is_saved_now() {
    let mut game = table();
    let mut lent = deck("a", "freeform");
    lent.kind = crate::routes::SUBMITTED.into();
    game.seats[1].give_set(vec![lent, deck("b", "freeform"), deck("c", "freeform")]);
    let known: HashMap<String, Pooled> = ["a", "b"]
        .into_iter()
        .map(|id| {
            let mut now = deck(id, "freeform");
            now.name = format!("New {id}");
            (id.to_owned(), now.into())
        })
        .collect();
    game.refresh_decks(&known);
    // Lent, stored, and deleted since.
    assert_eq!(game.seats[1].deck_name, "Deck a / New b / Deck c");
}

/// What was bounded when it was named is bounded when it is played again: a
/// deck that grew past what a room may hold is played as it was.
#[test]
fn a_rematch_takes_no_deck_that_grew_past_the_rooms_bound() {
    let mut game = table();
    let grown = |id: &str, bytes: usize| {
        let mut now = deck(id, "freeform");
        now.name = format!("New {id}");
        now.description = Some("x".repeat(bytes));
        (id.to_owned(), now.into())
    };
    let known: HashMap<String, Pooled> = [
        grown("a", MAX_ROOM_TEXT / 2),
        grown("b", MAX_ROOM_TEXT / 2),
        grown("c", 10),
    ]
    .into();
    game.refresh_decks(&known);
    assert_eq!(game.seats[1].deck_name, "New a / Deck b / New c");
    let held: usize = game.seats.iter().map(LobbySeat::deck_text).sum();
    assert!(held <= MAX_ROOM_TEXT, "{held}");
}

#[test]
fn a_person_who_sits_down_has_no_set() {
    let mut chair = LobbySeat::open(1);
    chair.give_set(vec![deck("a", "freeform"), deck("b", "freeform")]);
    chair.drop_set();
    assert!(!chair.assigned() && chair.deck_name.is_empty());
    chair.give_deck("Mine".into(), deck("m", "freeform"));
    chair.drop_set();
    assert_eq!(chair.deck_name, "Mine", "a single deck stays");
}
