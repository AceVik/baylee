//! How a room is named, and how many one account may keep waiting.

use super::*;

#[test]
fn create_cannot_drop_a_special_game_type_before_configuration() {
    for body in [
        r#"{"game_type":"Star","seats":5}"#,
        r#"{"mode":"ai","setup":{"game_type":"Star"}}"#,
    ] {
        let error = serde_json::from_str::<CreateGameBody>(body).err().unwrap();
        assert!(error.to_string().contains("game type"));
    }
    assert!(
        serde_json::from_str::<CreateGameBody>(r#"{"mode":"open","seats":5,"extra":true}"#).is_ok()
    );
}

fn waiting(lobby: &mut lobby::Lobby, id: &str, host: &str, state: LobbyState) {
    let mut game = LobbyGame::blank(id.into(), 0);
    game.host = Some(host.into());
    game.state = state;
    lobby.games.insert(id.into(), game);
}

#[test]
fn an_account_keeps_only_so_many_rooms_waiting() {
    let settings = Settings::new(crate::settings::Given::default());
    let mut lobby = lobby::Lobby::default();
    for n in 0..WAITING_ROOMS - 1 {
        waiting(&mut lobby, &format!("w{n}"), "host", LobbyState::Waiting);
    }
    // What is played, over or another's counts for nobody here.
    waiting(&mut lobby, "p", "host", LobbyState::Playing);
    waiting(&mut lobby, "o", "host", LobbyState::Over);
    waiting(&mut lobby, "x", "other", LobbyState::Waiting);
    assert!(room_for_a_room(&settings, &lobby, "host").is_ok());
    waiting(&mut lobby, "last", "host", LobbyState::Waiting);
    let (status, _) = room_for_a_room(&settings, &lobby, "host").expect_err("full");
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert!(room_for_a_room(&settings, &lobby, "other").is_ok());
}

#[test]
fn ai_players_are_counted_over_all_tables_of_a_host() {
    let settings = Settings::new(crate::settings::Given::default());
    let most = settings.most(Limit::AiSeatsAPlayer);
    let mut lobby = lobby::Lobby::default();
    let mut seated = 0;
    for (n, state) in [LobbyState::Waiting, LobbyState::Playing, LobbyState::Over]
        .into_iter()
        .enumerate()
    {
        waiting(&mut lobby, &n.to_string(), "host", state);
        let game = lobby.games.get_mut(&n.to_string()).expect("just made");
        game.seats = (0..7).map(lobby::LobbySeat::open).collect();
        for seat in &mut game.seats {
            seat.kind = lobby::SeatKind::Ai;
        }
        seated += if state == LobbyState::Over { 0 } else { 7 };
    }
    assert!(ai_players(&settings, &lobby, "host", most - seated).is_ok());
    let more = ai_players(&settings, &lobby, "host", most - seated + 1);
    let (status, _) = more.expect_err("one too many");
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert!(ai_players(&settings, &lobby, "other", most).is_ok());
    assert!(place_here(&settings, &lobby).is_ok());
}

#[test]
fn a_listed_name_is_one_plain_line_of_at_most_sixty_characters() {
    assert_eq!(listed_name("Friday night"), "Friday night");
    assert_eq!(listed_name("a\nb\r\tc\0d\u{85}e"), "abcde");
    assert_eq!(listed_name("\u{202e}evil\u{2066}x\u{2069}"), "evilx");
    assert_eq!(listed_name(&"ä".repeat(61)), "ä".repeat(60));
    // What is dropped does not count against the length.
    let padded = format!("{}{}", "\u{202e}".repeat(100), "a".repeat(60));
    assert_eq!(listed_name(&padded), "a".repeat(60));
}
