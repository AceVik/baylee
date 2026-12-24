use super::*;
use crate::lobby::{Lobby, LobbyQuery};
use baylee_protocol::execution::{Identity, Variant};
use std::collections::HashMap;

fn names() -> Names {
    Names::from(HashMap::from(
        ["host", "one", "two", "far"].map(|id| (id.to_owned(), format!("{id}#0000"))),
    ))
}

/// A waiting room: its host, two players, an AI and an open chair.
fn room() -> LobbyGame {
    let mut game = LobbyGame::blank("g1".into(), 0);
    game.host = Some("host".into());
    game.seats = (0..5).map(LobbySeat::open).collect();
    for (seat, who) in ["host", "one", "two"].into_iter().enumerate() {
        let seq = game.claim_seq();
        let chair = &mut game.seats[seat];
        chair.account_id = Some(who.into());
        chair.seat_token_hash = Some("token".into());
        chair.said_ready = true;
        chair.team = Some(1);
        chair.joined_seq = Some(seq);
    }
    game.seats[3].kind = SeatKind::Ai;
    game
}

fn remove(game: &mut LobbyGame, by: &str, seat: usize, who: &str) -> Result<String, NotRemoved> {
    game.remove_player(by, seat, who, &names(), 9)
}

fn row(game: LobbyGame, me: &str) -> serde_json::Value {
    let mut lobby = Lobby::default();
    lobby.games.insert(game.id.clone(), game);
    let (rows, _) = lobby.page_for(me, &names(), &LobbyQuery::default());
    rows[0].clone()
}

#[test]
fn the_chair_is_free_again_and_everybody_else_stays_as_they_were() {
    let mut game = room();
    assert_eq!(remove(&mut game, "host", 1, "one#0000"), Ok("one".into()));
    let chair = &game.seats[1];
    assert!(chair.account_id.is_none() && chair.seat_token_hash.is_none());
    assert_eq!(chair.team, Some(1), "the side is the table's");
    assert!(game.hosted_by("host") && game.state == LobbyState::Waiting);
    assert_eq!(game.seats[2].account_id.as_deref(), Some("two"));
    assert!(game.seats[2].said_ready);
}

#[test]
fn only_the_host_and_only_somebody_else_who_sits_there() {
    let mut game = room();
    for (by, seat, who, why) in [
        ("two", 1, "one#0000", NotRemoved::NotTheHost),
        ("far", 1, "one#0000", NotRemoved::NotTheHost),
        ("host", 0, "host#0000", NotRemoved::Yourself),
        ("host", 3, "one#0000", NotRemoved::Nobody),
        ("host", 4, "one#0000", NotRemoved::Nobody),
        ("host", 5, "one#0000", NotRemoved::NoSuchSeat),
        ("host", usize::MAX, "one#0000", NotRemoved::NoSuchSeat),
        // The chair changed hands since the host read the listing.
        ("host", 1, "two#0000", NotRemoved::SomebodyElse),
        ("host", 1, "", NotRemoved::SomebodyElse),
    ] {
        assert_eq!(remove(&mut game, by, seat, who), Err(why), "{by} {seat}");
    }
    let sitting = |game: &LobbyGame| game.seats.iter().filter(|s| s.account_id.is_some()).count();
    assert_eq!(sitting(&game), 3, "nobody went");

    // A name the gateway cannot read is nobody's name.
    let nameless = Names::default();
    assert_eq!(
        game.remove_player("host", 1, "", &nameless, 9),
        Err(NotRemoved::SomebodyElse)
    );
    assert_eq!(sitting(&game), 3);
}

#[test]
fn not_once_it_started_and_not_where_the_host_does_not_choose_who_plays() {
    type Make = fn(&mut LobbyGame);
    let kinds: [(&str, Make, NotRemoved); 5] = [
        (
            "playing",
            |g| g.state = LobbyState::Playing,
            NotRemoved::Started,
        ),
        ("over", |g| g.state = LobbyState::Over, NotRemoved::Started),
        (
            "a challenge",
            |g| g.challenge = Some([1; 16]),
            NotRemoved::Fixed,
        ),
        (
            "the Tower",
            |g| {
                g.execution = Some(Identity::native(
                    Variant::Tower,
                    baylee_build::short(),
                    baylee_build::COMMIT,
                    u32::from(baylee_core::preset::AIProfile::GENERATION),
                ));
            },
            NotRemoved::Fixed,
        ),
        (
            "read back after a restart",
            |g| g.kept = crate::lobby::Kept::Restored,
            NotRemoved::Fixed,
        ),
    ];
    for (what, make, why) in kinds {
        let mut game = room();
        make(&mut game);
        assert_eq!(remove(&mut game, "host", 1, "one#0000"), Err(why), "{what}");
        assert_eq!(game.seats[1].account_id.as_deref(), Some("one"), "{what}");
        assert!(!game.removable(&game.seats[1]), "{what}");
    }
    // Ranked games have no host at all.
    let mut game = room();
    game.host = None;
    assert_eq!(
        remove(&mut game, "host", 1, "one#0000"),
        Err(NotRemoved::NotTheHost)
    );
    assert!(!game.removable(&game.seats[1]));
}

#[test]
fn a_reserved_chair_of_the_next_table_can_be_taken_back_too() {
    let mut over = room();
    over.state = LobbyState::Over;
    let mut game = LobbyGame::rematch_of(&over, "g2".into(), 5);
    assert!(game.seats[1].seat_token_hash.is_none(), "not claimed yet");
    assert_eq!(remove(&mut game, "host", 1, "one#0000"), Ok("one".into()));
    assert!(game.seats[1].account_id.is_none());
}

#[test]
fn only_the_host_reads_which_chairs_and_only_the_removed_player_that_they_were() {
    let removable = |row: &serde_json::Value| -> Vec<bool> {
        row["seats"]
            .as_array()
            .unwrap()
            .iter()
            .map(|chair| chair["removable"] == true)
            .collect()
    };
    assert_eq!(
        removable(&row(room(), "host")),
        [false, true, true, false, false]
    );
    for me in ["one", "far"] {
        assert_eq!(removable(&row(room(), me)), [false; 5], "{me}");
    }

    let gone = || {
        let mut game = room();
        remove(&mut game, "host", 1, "one#0000").unwrap();
        game
    };
    assert!(row(gone(), "one")["removed"].is_u64());
    for me in ["host", "two", "far"] {
        assert!(row(gone(), me).get("removed").is_none(), "{me}");
    }
    // Still theirs to read when the table starts before they heard of it.
    let mut started = gone();
    started.state = LobbyState::Playing;
    assert!(row(started, "one")["removed"].is_u64());
}

#[test]
fn a_later_removal_has_a_higher_number_and_sitting_down_takes_the_note_back() {
    let mut game = room();
    remove(&mut game, "host", 1, "one#0000").unwrap();
    let first = game.removals.of("one").unwrap();
    game.removals.forget("one");
    assert_eq!(game.removals.of("one"), None);
    game.seats[4].account_id = Some("one".into());
    remove(&mut game, "host", 4, "one#0000").unwrap();
    assert!(game.removals.of("one").unwrap() > first);
}

#[test]
fn a_room_remembers_so_many_and_no_more() {
    let mut removals = Removals::default();
    for n in 0..100 {
        removals.note(format!("a{n}"), n);
    }
    assert_eq!(removals.0.len(), REMEMBERED);
    assert_eq!(removals.of("a99"), Some(99));
    assert_eq!(removals.of("a0"), None);
}

#[test]
fn a_deleted_account_leaves_no_note() {
    let mut game = room();
    remove(&mut game, "host", 1, "one#0000").unwrap();
    let mut lobby = Lobby::default();
    lobby.games.insert("g1".into(), game);
    lobby.forget_account("one", 10);
    assert_eq!(lobby.games["g1"].removals.of("one"), None);
}
