//! The local table's sets: what is told before the start, and that the start
//! deals one of them.

use super::super::{GameMode, GameQuery, Lang, LobbyRequest, ROOM};
use super::*;
use baylee_client_core::lobby::{GameSummary, Reading};

/// Three decks beside the built-in ones, so a set can be told apart from
/// what a chair brings by itself.
fn table() -> Offline {
    let mut offline = Offline::holding(&[
        ("a", "Forests", "Forest", ""),
        ("b", "Islands", "Island", ""),
        ("c", "Swamps", "Swamp", ""),
    ]);
    let own = offline.decks[0].id.clone();
    offline.perform(
        LobbyRequest::CreateGame {
            deck_id: own,
            mode: GameMode::Open,
            chairs: 3,
            name: "Table".into(),
            password: String::new(),
            clock: None,
            ai: None,
            spectators: false,
        },
        Lang::En,
    );
    offline
}

fn give(offline: &mut Offline, seat: u32, decks: &[&str]) -> LobbyEvent {
    offline.perform(
        LobbyRequest::SetChairDecks {
            game_id: ROOM.into(),
            seat,
            decks: decks.iter().map(ToString::to_string).collect(),
        },
        Lang::En,
    )
}

fn listed(offline: &mut Offline) -> GameSummary {
    let LobbyEvent::Games(listing) =
        offline.perform(LobbyRequest::ListGames(GameQuery::default()), Lang::En)
    else {
        panic!("a listing");
    };
    listing.games.into_iter().next().expect("the table")
}

fn told(offline: &mut Offline) -> TableDecks {
    let LobbyEvent::ChairDecks(Reading::Table(table)) = offline.perform(
        LobbyRequest::LoadChairDecks {
            game_id: ROOM.into(),
        },
        Lang::En,
    ) else {
        panic!("the table's decks");
    };
    table
}

#[test]
fn a_set_is_told_as_one_line_and_starts_as_one_of_its_decks() {
    let mut offline = table();
    assert!(told(&mut offline).chairs.is_empty(), "nobody chose yet");
    assert!(matches!(
        give(&mut offline, 1, &["a", "b", "c"]),
        LobbyEvent::Moved
    ));
    let waiting = listed(&mut offline);
    assert_eq!(waiting.seats[1].deck, "Forests / Islands / Swamps");
    assert_eq!(waiting.seats[1].format, "freeform");
    assert!(waiting.seats[1].ready && waiting.startable);
    let decks = told(&mut offline);
    assert_eq!(decks.max, decksets::MAX);
    assert_eq!(decks.chairs.len(), 1);
    assert_eq!(decks.chairs[0].seat, 1);
    let ids: Vec<_> = decks.chairs[0]
        .decks
        .iter()
        .filter_map(|deck| deck.deck_id.as_deref())
        .collect();
    assert_eq!(ids, ["a", "b", "c"]);

    assert!(matches!(offline.start(Lang::En), LobbyEvent::Moved));
    let drawn = offline.room.as_ref().unwrap().chairs[1].deck.clone();
    let drawn = drawn.expect("one deck was drawn");
    assert!(["a", "b", "c"].contains(&drawn.as_str()));
    let started = offline.take_started().expect("a game");
    let land = match drawn.as_str() {
        "a" => "Forest",
        "b" => "Island",
        _ => "Swamp",
    };
    let land = baylee_cards::decks::by_name(land).unwrap();
    assert_eq!(started.seats[1].deck.len(), 60);
    assert!(
        started.seats[1].deck.iter().all(|card| card.card == land),
        "the seat plays the deck that was drawn"
    );
    // The table goes on telling the set, not the draw.
    assert_eq!(
        listed(&mut offline).seats[1].deck,
        "Forests / Islands / Swamps"
    );
}

#[test]
fn every_deck_of_a_set_is_drawn_about_as_often_as_the_others() {
    let mut offline = table();
    give(&mut offline, 1, &["a", "b", "c"]);
    let chair = &offline.room.as_ref().unwrap().chairs[1];
    let mut drawn = std::collections::BTreeMap::<String, u32>::new();
    for _ in 0..6_000 {
        *drawn.entry(chair.draw().expect("a deck")).or_default() += 1;
    }
    assert_eq!(drawn.len(), 3);
    assert!(
        drawn.values().all(|count| (1_750..2_250).contains(count)),
        "{drawn:?}"
    );
}

#[test]
fn one_deck_is_fixed_none_is_the_chairs_own_and_a_single_choice_ends_the_set() {
    let mut offline = table();
    let own = listed(&mut offline).seats[1].deck.clone();
    give(&mut offline, 1, &["b"]);
    assert_eq!(listed(&mut offline).seats[1].deck, "Islands");
    give(&mut offline, 1, &["a", "b"]);
    offline.set_seat(1, None, None, Some("c".into()), None);
    assert_eq!(listed(&mut offline).seats[1].deck, "Swamps");
    assert_eq!(told(&mut offline).chairs[0].decks.len(), 1);
    give(&mut offline, 1, &[]);
    let back = listed(&mut offline);
    assert_eq!(back.seats[1].deck, own);
    assert!(!back.seats[1].mcp_deck_locked);
    assert!(told(&mut offline).chairs.is_empty());
}

#[test]
fn a_set_is_refused_for_the_players_chair_an_unknown_deck_and_a_deck_named_twice() {
    let mut offline = table();
    let before = listed(&mut offline);
    for (seat, decks) in [
        (0, &["a", "b"][..]),
        (9, &["a", "b"][..]),
        (1, &["a", "nobody's"][..]),
        (1, &["a", "b", "a"][..]),
        (1, &["a"; 13][..]),
    ] {
        assert!(
            matches!(give(&mut offline, seat, decks), LobbyEvent::Failed(_)),
            "{seat} {decks:?}"
        );
    }
    assert_eq!(listed(&mut offline), before);
}

#[test]
fn a_deleted_deck_leaves_the_set_and_the_last_one_left_is_a_fixed_deck() {
    let mut offline = table();
    give(&mut offline, 1, &["a", "b", "c"]);
    // The third chair brings "a" by itself and would be left without one.
    give(&mut offline, 2, &["b"]);
    offline.forget_deck("a");
    assert_eq!(listed(&mut offline).seats[1].deck, "Islands / Swamps");
    offline.forget_deck("c");
    let left = listed(&mut offline);
    assert_eq!(left.seats[1].deck, "Islands");
    assert!(left.seats[1].ready);
    assert!(matches!(offline.start(Lang::En), LobbyEvent::Moved));
}

#[test]
fn a_set_is_warned_of_what_any_of_its_decks_is() {
    let mut offline = table();
    for deck in &mut offline.decks {
        match deck.id.as_str() {
            "a" => deck.format = Some("standard".into()),
            "b" => {
                deck.format = Some("standard".into());
                deck.cards = vec!["59 Island".into()];
            }
            _ => {}
        }
    }
    let own = offline.decks[0].id.clone();
    for deck in &mut offline.decks {
        if deck.id == own {
            deck.format = Some("freeform".into());
        }
    }
    give(&mut offline, 1, &["a", "b"]);
    let warning = listed(&mut offline).seats[1]
        .deck_warning
        .clone()
        .expect("a deck of 59 cards");
    assert!(
        warning
            .problems
            .contains(&baylee_cardtext::Problem::TooFew { have: 59, need: 60 })
    );
}
