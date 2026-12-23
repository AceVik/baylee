//! Whom the door of an unseen watcher lets in: which games, and how many at
//! once.

use super::*;
use crate::lobby::{Delegate, LobbyGame, LobbySeat};

const ADMIN: &str = "admin";

/// A running game of two strangers on an engine of today.
fn running() -> LobbyGame {
    let mut game = LobbyGame::blank("unseen-fixture".into(), 0);
    game.state = LobbyState::Playing;
    game.allow_spectators = false;
    game.engine = Some(tokio::sync::mpsc::unbounded_channel().0);
    game.engine_link = baylee_protocol::ENGINE_LINK;
    let mut seat = LobbySeat::open(0);
    seat.account_id = Some("player".into());
    game.seats = vec![seat, LobbySeat::open(1)];
    game
}

#[test]
fn a_running_game_of_others_is_followed_even_when_closed_to_spectators() {
    assert_eq!(barred(&running(), ADMIN), None);
}

#[test]
fn what_is_not_followed_says_why() {
    let why = |change: &dyn Fn(&mut LobbyGame)| {
        let mut game = running();
        change(&mut game);
        barred(&game, ADMIN)
    };
    assert_eq!(
        why(&|game| game.state = LobbyState::Waiting),
        Some(Barred::NotPlaying)
    );
    assert_eq!(why(&|game| game.engine = None), Some(Barred::Starting));
    // An engine of before would count them among the spectators.
    for link in 0..LINK {
        assert_eq!(
            why(&|game| game.engine_link = link),
            Some(Barred::BeforeUpdate)
        );
    }
    assert_eq!(
        why(&|game| game.challenge = Some([1; 16])),
        Some(Barred::OwnRules)
    );
    let sits = |game: &mut LobbyGame| game.seats[1].account_id = Some(ADMIN.into());
    assert_eq!(why(&sits), Some(Barred::Seated));
    // Out of the game and still at the table.
    assert_eq!(
        why(&|game| {
            sits(game);
            game.seats[1].participation_ended = true;
        }),
        Some(Barred::Seated)
    );
    // A model that plays for them sits there for them.
    assert_eq!(
        why(&|game| {
            game.seats[1].delegate = Some(Delegate {
                mcp: false,
                by: ADMIN.into(),
                name: "LLM-test".into(),
                ready: true,
                reported: false,
            });
        }),
        Some(Barred::Seated)
    );
}

#[test]
fn there_is_room_for_two_at_a_game_two_of_one_and_eight_in_all() {
    let mut lobby = lobby::Lobby::default();
    for n in 0..9 {
        lobby.games.insert(format!("g{n}"), running());
    }
    let refused = |lobby: &lobby::Lobby, game: &str, account: &str| {
        room(lobby, game, account).err().map(|(status, _)| status)
    };
    let full = Some(StatusCode::TOO_MANY_REQUESTS);
    let follow = |lobby: &mut lobby::Lobby, game: &str, account: &str| {
        let game = lobby.games.get_mut(game).expect("a game");
        game.unseen.push(account.into());
    };
    assert_eq!(refused(&lobby, "none", ADMIN), Some(StatusCode::NOT_FOUND));
    follow(&mut lobby, "g0", ADMIN);
    assert_eq!(refused(&lobby, "g1", ADMIN), None);
    follow(&mut lobby, "g1", ADMIN);
    assert_eq!(refused(&lobby, "g2", ADMIN), full, "two of one");
    assert_eq!(refused(&lobby, "g0", "second"), None);
    follow(&mut lobby, "g0", "second");
    assert_eq!(refused(&lobby, "g0", "third"), full, "two at a game");
    for n in 2..7 {
        follow(&mut lobby, &format!("g{n}"), &format!("other-{n}"));
    }
    assert_eq!(refused(&lobby, "g8", "ninth"), full, "eight in all");
}
