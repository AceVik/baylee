//! What a `SeatHandover` is worth. A room is not started by being sat at — neither the one we opened nor the one we joined — so the screen turns `Seated` when the listing says the table is playing and not a page earlier, the exception being the house, which has nobody to wait for. The chair that outlived the client holding it is asked back for here as well, once however often the list is read, and so is the way out again: standing up, a rematch pressed on one side of the unseating and spent on the other, and a sign-out forgetting the table we were still waiting at. The requests that put us at a table are `rooms`, the account's own sign-out is `sign_in`, and how a refusal is *read* is `status`.

#[allow(clippy::wildcard_imports)] // this module's own vocabulary
use super::*;
// Named here and not in `lobby.rs`: only the end-of-game test builds a
// `GameResult`, and importing its two halves into the module itself would
// be two unused imports in every non-test build.
use baylee_engine::win::{EndReason, Victor};

#[test]
fn a_private_draft_match_takes_a_ticket_without_a_public_listing() {
    let mut lobby = seated_lobby();
    assert!(offline_lobby().draft_seat("game-3").is_none());
    assert!(lobby.draft_seat("../other").is_none());
    assert_eq!(
        lobby.draft_seat("game-3"),
        Some(LobbyRequest::TakeSeat {
            game_id: "game-3".into()
        })
    );
    assert!(lobby.draft_seat("game-3").is_none());
    let handover = SeatHandover {
        game_id: "game-3".into(),
        seat: 1,
        seat_token: "fresh".into(),
        local: false,
    };
    assert_eq!(lobby.apply(LobbyEvent::Seated(handover.clone())), None);
    assert_eq!(*lobby.screen(), Screen::Seated(handover));
    assert!(lobby.draft_seat("game-4").is_none());
}

#[test]
fn a_granted_seat_ends_on_the_seated_screen() {
    let mut lobby = seated_lobby();
    lobby.host(GameMode::Ai);
    let handover = SeatHandover {
        game_id: "g1".to_string(),
        seat: 0,
        seat_token: "st".to_string(),
        local: false,
    };
    assert_eq!(lobby.apply(LobbyEvent::Seated(handover.clone())), None);
    assert_eq!(*lobby.screen(), Screen::Seated(handover));
}

#[test]
fn a_table_we_cannot_reach_hands_the_lobby_back() {
    let mut lobby = seated_lobby();
    lobby.host(GameMode::Ai);
    lobby.apply(LobbyEvent::Seated(SeatHandover {
        game_id: "g1".to_string(),
        seat: 0,
        seat_token: "st".to_string(),
        local: false,
    }));
    lobby.unseat("the table did not answer");
    assert_eq!(*lobby.screen(), Screen::Table);
    assert_eq!(lobby.status(), "the table did not answer");
    assert!(
        lobby.refresh().is_some(),
        "and the lobby takes requests again"
    );
}

#[test]
fn an_open_table_is_not_sat_at_until_somebody_joins() {
    let mut lobby = seated_lobby();
    lobby.host(GameMode::Open);
    let handover = SeatHandover {
        game_id: "g1".to_string(),
        seat: 0,
        seat_token: "st".to_string(),
        local: false,
    };
    assert_eq!(
        lobby.apply(LobbyEvent::Seated(handover.clone())),
        Some(LobbyRequest::ListGames(lobby.query())),
        "the gateway builds the session on the second seat, not the first"
    );
    assert_eq!(*lobby.screen(), Screen::Table);
    assert_eq!(lobby.awaiting(), Some(&handover));
    assert_eq!(lobby.table(), Some(&handover));

    // Still only us at the table.
    lobby.apply(LobbyEvent::Games(GameListing::of(vec![GameSummary {
        id: "g1".to_string(),
        state: "waiting".to_string(),
        seats: vec![
            GameSeat {
                seat: 0,
                taken: true,
                ..GameSeat::default()
            },
            GameSeat {
                seat: 1,
                taken: false,
                ..GameSeat::default()
            },
        ],
        ..GameSummary::default()
    }])));
    assert_eq!(*lobby.screen(), Screen::Table);

    lobby.apply(LobbyEvent::Games(GameListing::of(vec![GameSummary {
        id: "g1".to_string(),
        state: "playing".to_string(),
        seats: vec![
            GameSeat {
                seat: 0,
                taken: true,
                ..GameSeat::default()
            },
            GameSeat {
                seat: 1,
                taken: true,
                ..GameSeat::default()
            },
        ],
        ..GameSummary::default()
    }])));
    assert_eq!(*lobby.screen(), Screen::Seated(handover.clone()));
    assert_eq!(lobby.awaiting(), None);
    // The same table across its start: what a host's language-model
    // bridges are held by, which were all stopped here while they read
    // only `awaiting`.
    assert_eq!(lobby.table(), Some(&handover));
}

/// The other half of that, and the half that was missing: **joining**
/// somebody else's room does not start it either.
///
/// The owner sat down at a room I was hosting and was shown a duel with
/// no game behind it — the sky, two seat mats, nothing else — because
/// the join path handed the seat straight to `Screen::Seated`. A room
/// starts on two statements by two people, and neither of them is
/// sitting down; worse, the duel it opened had no way back to the lobby,
/// so the `ready` it was waiting for could never be given.
#[test]
fn joining_a_room_waits_for_it_to_start_like_opening_one_does() {
    let mut lobby = seated_lobby();
    let handover = SeatHandover {
        game_id: "g1".to_string(),
        seat: 1,
        seat_token: "st".to_string(),
        local: false,
    };
    // No `host()` call: this is a join, which is the path that did not
    // set `asked_for` and therefore took the other branch.
    assert_eq!(
        lobby.apply(LobbyEvent::Seated(handover.clone())),
        Some(LobbyRequest::ListGames(lobby.query())),
        "a seat at a room is held, not played"
    );
    assert_eq!(*lobby.screen(), Screen::Table, "still in the lobby");
    assert_eq!(lobby.awaiting(), Some(&handover));

    // Seated, with a deck, and nobody has said `ready` yet.
    lobby.apply(LobbyEvent::Games(GameListing::of(vec![GameSummary {
        id: "g1".to_string(),
        state: "waiting".to_string(),
        seats: vec![
            GameSeat {
                seat: 0,
                taken: true,
                ready: true,
                ..GameSeat::default()
            },
            GameSeat {
                seat: 1,
                taken: true,
                ..GameSeat::default()
            },
        ],
        ..GameSummary::default()
    }])));
    assert_eq!(
        *lobby.screen(),
        Screen::Table,
        "a full room is still a room until the host starts it"
    );

    lobby.apply(LobbyEvent::Games(GameListing::of(vec![GameSummary {
        id: "g1".to_string(),
        state: "playing".to_string(),
        seats: vec![
            GameSeat {
                seat: 0,
                taken: true,
                ready: true,
                ..GameSeat::default()
            },
            GameSeat {
                seat: 1,
                taken: true,
                ready: true,
                ..GameSeat::default()
            },
        ],
        ..GameSummary::default()
    }])));
    assert_eq!(*lobby.screen(), Screen::Seated(handover));
    assert_eq!(lobby.awaiting(), None);
}

/// The owner's client was restarted while they held a chair, and they
/// then watched their own table turn `"playing"` from the lobby with no
/// way into it: the seat token had died with the process, and `join`
/// refuses a table you are already at.
///
/// Nothing on this side remembers a seat across a restart. Account-bound
/// discovery finds it even when the public page and search cannot.
#[test]
fn a_restarted_client_asks_for_the_chair_it_is_still_sitting_in() {
    let mut lobby = seated_lobby();
    lobby.set_field(Field::Search, "unrelated tables");
    lobby.apply(LobbyEvent::Games(GameListing::of(a_page(PAGE))));
    let discovered = resume::Listing {
        seats: vec![resume::Seat {
            game_id: "g1".into(),
            seat: 1,
            playing: true,
        }],
    };

    // A fresh lobby, holding no ticket, reading a table it is sitting at.
    assert_eq!(
        lobby.apply(LobbyEvent::Seats(discovered)),
        Some(LobbyRequest::TakeSeat {
            game_id: "g1".to_string()
        })
    );
    assert!(lobby.busy(), "and it is a request, not a note");

    // The gateway answers a ticket like any other. This one has a game
    // behind it *now*, so there is nothing to wait for — telling this
    // player to go and press Bereit would be advice about a button that
    // is no longer on the screen.
    let handover = SeatHandover {
        game_id: "g1".to_string(),
        seat: 1,
        seat_token: "fresh".to_string(),
        local: false,
    };
    assert_eq!(lobby.apply(LobbyEvent::Seated(handover.clone())), None);
    assert_eq!(*lobby.screen(), Screen::Seated(handover));
    assert_eq!(lobby.awaiting(), None, "nothing is being waited for");
}

/// The ask fires off a listing and its answer is another listing, so a
/// refusal that came back per page would be re-sent for ever. A rematch
/// room is left out of it entirely: that chair is reserved rather than
/// taken, and only `POST …/rematch` claims one.
#[test]
fn a_chair_is_asked_for_once_however_often_the_lobby_is_read() {
    let mut lobby = seated_lobby();
    let mut mine = GameSummary {
        id: "g1".to_string(),
        state: "waiting".to_string(),
        seats: vec![GameSeat {
            seat: 0,
            taken: true,
            you: true,
            ..GameSeat::default()
        }],
        ..GameSummary::default()
    };
    let listing = |g: &GameSummary| GameListing::of(vec![g.clone()]);

    assert_eq!(
        lobby.apply(LobbyEvent::Seats(resume::Listing {
            seats: vec![resume::Seat {
                game_id: "g1".into(),
                seat: 0,
                playing: false
            }],
        })),
        Some(LobbyRequest::TakeSeat {
            game_id: "g1".to_string()
        }),
        "a chair held at a room that has not started is worth a ticket too"
    );
    // The gateway refuses — an older one with no such route, say.
    lobby.apply(LobbyEvent::Failed("no such route".to_string()));
    assert_eq!(
        lobby.apply(LobbyEvent::Games(listing(&mine))),
        None,
        "asked once, not once per page"
    );

    // The same chair at a rematch room asks nothing at all.
    let mut lobby = seated_lobby();
    mine.id = "g2".to_string();
    mine.rematch = true;
    assert_eq!(lobby.apply(LobbyEvent::Games(listing(&mine))), None);
}

/// The press to play again is recorded on one side of the unseating and
/// spent on the other, so the one thing it must survive is the unseating
/// — which clears `busy`, the status line and everything else about the
/// seat, and would clear a request already in flight with them.
#[test]
fn the_press_to_play_again_outlives_leaving_the_table() {
    let mut lobby = seated_lobby();
    lobby.apply(LobbyEvent::Seated(SeatHandover {
        game_id: "g1".to_string(),
        seat: 0,
        seat_token: "st".to_string(),
        local: false,
    }));
    lobby.want_rematch("g1");
    lobby.stand_up(Phrase::GameEnded, &[]);
    assert_eq!(
        lobby.take_rematch(),
        Some(LobbyRequest::Rematch {
            game_id: "g1".to_string()
        })
    );
    assert!(lobby.busy(), "and it is a request, not a note");
    assert_eq!(lobby.take_rematch(), None, "spent exactly once");
}

/// What the lobby says about the game that just ended (#155).
///
/// `stand_up(Phrase::GameEnded)` wrote "the game ended" — true of every game
/// ever played here, and the whole of the lobby's record of this one. The
/// verdict was never missing: the end screen draws it from the same
/// `GameResult`, and `stand_up_after` words it through the same
/// `interaction::verdict`, so the two cannot come to disagree about who won.
///
/// Asserted on the sentence being **there**, in both languages, rather than
/// on `GameEnded` being gone: a test that only refuses the old phrase is
/// satisfied by a lobby that says nothing at all.
#[test]
fn the_lobby_says_how_the_game_ended_and_not_that_it_ended() {
    // Seat 0 is the local one, and seat 1 outlived it.
    let lost = GameResult {
        winner: Some(Victor::Player(PlayerId::new(1))),
        reason: EndReason::LastPlayerStanding,
    };
    for (lang, want) in [
        (Lang::En, "You lost. Only one player left in the game"),
        (Lang::De, "Du hast verloren. Nur noch ein Spieler im Spiel"),
    ] {
        let mut lobby = seated_lobby();
        lobby.set_lang(lang);
        lobby.stand_up_after(&lost, PlayerId::new(0), None, None);
        assert_eq!(lobby.status(), want, "{lang:?}");
    }

    // The verdict alone where there is nothing else to say: `ending_reason`
    // refuses a draw, because the only thing it could add is the verdict
    // again — so this is the arm that must not acquire a trailing stop.
    let drawn = GameResult {
        winner: None,
        reason: EndReason::Draw,
    };
    let mut lobby = seated_lobby();
    lobby.stand_up_after(&drawn, PlayerId::new(0), None, None);
    assert_eq!(lobby.status(), "The game is a draw");

    // And the join is a full stop rather than the em dash this repository
    // reaches for by habit, because `YourTeamWon` already contains one.
    // Reading it back is what stops somebody tidying the separator into a
    // dash and shipping "Team 2 wins — yours — Only one team left in the
    // game".
    let team_won = GameResult {
        winner: Some(Victor::Team(2)),
        reason: EndReason::LastTeamStanding,
    };
    let mut lobby = seated_lobby();
    lobby.stand_up_after(&team_won, PlayerId::new(0), Some(2), None);
    assert_eq!(
        lobby.status(),
        "Team 2 wins — yours. Only one team left in the game"
    );
}

/// The note also says why this seat went out, and that the clock answered
/// its last decision where it did (#83): the lobby is the one place a player
/// who closed the end screen can still read it.
#[test]
fn the_lobby_says_why_this_seat_lost_and_who_answered_for_it() {
    let lost = GameResult {
        winner: Some(Victor::Player(PlayerId::new(1))),
        reason: EndReason::LastPlayerStanding,
    };
    let mut own = crate::test_support::ViewBuilder::new(2).build().seats[0].clone();
    own.loss = Some(baylee_view::LossCause::Life);
    own.house_answered = Some(baylee_view::HouseAnswer::Clock);
    for (lang, want) in [
        (
            Lang::En,
            "You lost. Only one player left in the game. Your life fell to 0 or less. \
             Your time ran out, and the house answered your last decision",
        ),
        (
            Lang::De,
            "Du hast verloren. Nur noch ein Spieler im Spiel. Deine Lebenspunkte fielen auf \
             0 oder weniger. Deine Zeit lief ab, und das Haus traf deine letzte Entscheidung",
        ),
    ] {
        let mut lobby = seated_lobby();
        lobby.set_lang(lang);
        lobby.stand_up_after(&lost, PlayerId::new(0), None, Some(&own));
        assert_eq!(lobby.status(), want, "{lang:?}");
    }

    // A draw has no reason line, and the loss still follows the verdict.
    let drawn = GameResult {
        winner: None,
        reason: EndReason::Draw,
    };
    own.house_answered = None;
    let mut lobby = seated_lobby();
    lobby.stand_up_after(&drawn, PlayerId::new(0), None, Some(&own));
    assert_eq!(
        lobby.status(),
        "The game is a draw. Your life fell to 0 or less"
    );
}

/// Leaving without pressing it asks for nothing, which is what lets the
/// shell fall through to re-reading the table list.
#[test]
fn leaving_a_finished_game_asks_for_no_rematch_by_itself() {
    let mut lobby = seated_lobby();
    lobby.stand_up(Phrase::GameEnded, &[]);
    assert_eq!(lobby.take_rematch(), None);
    // And a press that outlives the account it was made under is dropped
    // rather than sent, having nothing to sign it with.
    lobby.want_rematch("g1");
    lobby.sign_out();
    assert_eq!(lobby.take_rematch(), None);
}

#[test]
fn a_table_against_the_house_is_playable_at_once() {
    let mut lobby = seated_lobby();
    lobby.host(GameMode::Ai);
    lobby.apply(LobbyEvent::Seated(SeatHandover {
        game_id: "g1".to_string(),
        seat: 0,
        seat_token: "st".to_string(),
        local: false,
    }));
    assert!(matches!(lobby.screen(), Screen::Seated(_)));
    assert_eq!(lobby.awaiting(), None);
}

/// This asserted that a join is playable at once, which is what the
/// owner's empty duel was. Its *other* claim is the one worth keeping and
/// the reason it was written: an open table of ours that went nowhere
/// must not leave a stale `asked_for` behind that changes what the next
/// seat means.
#[test]
fn a_failed_open_table_does_not_colour_the_next_seat() {
    let mut lobby = seated_lobby();
    lobby.host(GameMode::Open);
    lobby.apply(LobbyEvent::Failed("busy".to_string()));
    lobby.join("g7");
    let handover = SeatHandover {
        game_id: "g7".to_string(),
        seat: 1,
        seat_token: "st".to_string(),
        local: false,
    };
    lobby.apply(LobbyEvent::Seated(handover.clone()));
    assert_eq!(
        *lobby.screen(),
        Screen::Table,
        "a room does not start by being sat at"
    );
    assert_eq!(lobby.awaiting(), Some(&handover));
    // And it is the *joined* table being waited for, not the one that
    // failed to open.
    lobby.apply(LobbyEvent::Games(GameListing::of(vec![GameSummary {
        id: "g7".to_string(),
        state: "playing".to_string(),
        ..GameSummary::default()
    }])));
    assert!(matches!(lobby.screen(), Screen::Seated(_)));
}

#[test]
fn signing_out_forgets_a_table_we_were_waiting_at() {
    let mut lobby = seated_lobby();
    lobby.host(GameMode::Open);
    lobby.apply(LobbyEvent::Seated(SeatHandover {
        game_id: "g1".to_string(),
        seat: 0,
        seat_token: "st".to_string(),
        local: false,
    }));
    lobby.sign_out();
    assert_eq!(lobby.awaiting(), None);
}

/// A client restarted into an update knows which chair it left: it asks
/// for that one first, even when the listing's page does not show it and
/// another chair of the player's does, and goes to the table or the room
/// as account-bound discovery confirms, rather than guessing from a page.
#[test]
fn a_restart_goes_back_to_the_chair_it_left_before_any_other() {
    let discovered = |id: &str, playing| resume::Seat {
        game_id: id.to_string(),
        seat: 1,
        playing,
    };
    let seat = |id: &str| SeatHandover {
        game_id: id.to_string(),
        seat: 1,
        seat_token: "fresh".to_string(),
        local: false,
    };

    let mut lobby = seated_lobby();
    lobby.resume_seat("left", true);
    assert_eq!(
        lobby.apply(LobbyEvent::Seats(resume::Listing {
            seats: vec![discovered("elsewhere", true), discovered("left", true)],
        })),
        Some(LobbyRequest::TakeSeat {
            game_id: "left".to_string()
        }),
        "the restart's chair, though the page lists only another"
    );
    assert_eq!(lobby.apply(LobbyEvent::Seated(seat("left"))), None);
    assert_eq!(
        *lobby.screen(),
        Screen::Seated(seat("left")),
        "at the table"
    );

    // A waiting room comes back as the room, not as a table.
    let mut lobby = seated_lobby();
    lobby.resume_seat("room", false);
    assert_eq!(
        lobby.apply(LobbyEvent::Seats(resume::Listing {
            seats: vec![discovered("room", false)],
        })),
        Some(LobbyRequest::TakeSeat {
            game_id: "room".to_string()
        })
    );
    lobby.apply(LobbyEvent::Seated(seat("room")));
    assert_eq!(*lobby.screen(), Screen::Table);
    assert_eq!(lobby.awaiting(), Some(&seat("room")));
}

#[test]
fn a_new_login_discovers_its_chair_before_reading_any_public_page() {
    let mut lobby = Lobby::new();
    assert_eq!(
        lobby.apply(LobbyEvent::LoggedIn {
            token: "fresh-session".into(),
            username: Some("alice".into()),
        }),
        Some(LobbyRequest::ListDecks)
    );
    assert_eq!(
        lobby.apply(LobbyEvent::Decks(Vec::new())),
        Some(LobbyRequest::ListSeats)
    );
    assert_eq!(
        lobby.apply(LobbyEvent::Seats(resume::Listing {
            seats: vec![resume::Seat {
                game_id: "surviving".into(),
                seat: 3,
                playing: true
            }],
        })),
        Some(LobbyRequest::TakeSeat {
            game_id: "surviving".into()
        })
    );
    let handover = SeatHandover {
        game_id: "surviving".into(),
        seat: 3,
        seat_token: "new-seat-secret".into(),
        local: false,
    };
    assert_eq!(lobby.apply(LobbyEvent::Seated(handover.clone())), None);
    assert_eq!(lobby.screen(), &Screen::Seated(handover));
}

#[test]
fn stale_restart_and_public_ownership_do_not_override_resume_eligibility() {
    let mut lobby = seated_lobby();
    lobby.resume_seat("finished-participation", true);
    let owned = GameSummary {
        id: "finished-participation".into(),
        state: "playing".into(),
        seats: vec![GameSeat {
            you: true,
            taken: true,
            ..GameSeat::default()
        }],
        ..GameSummary::default()
    };
    assert_eq!(
        lobby.apply(LobbyEvent::Seats(resume::Listing::default())),
        Some(LobbyRequest::ListGames(lobby.query()))
    );
    assert_eq!(
        lobby.apply(LobbyEvent::Games(GameListing::of(vec![owned]))),
        None
    );
    assert_eq!(lobby.screen(), &Screen::Table);
}

#[test]
fn a_fresh_login_forgets_the_previous_sessions_reclaim_attempts() {
    let mut lobby = seated_lobby();
    let listing = resume::Listing {
        seats: vec![resume::Seat {
            game_id: "same-chair".into(),
            seat: 0,
            playing: true,
        }],
    };
    assert!(matches!(
        lobby.apply(LobbyEvent::Seats(listing.clone())),
        Some(LobbyRequest::TakeSeat { .. })
    ));
    lobby.apply(LobbyEvent::Failed("connection lost".into()));
    lobby.sign_out();
    lobby.apply(LobbyEvent::LoggedIn {
        token: "replacement".into(),
        username: None,
    });
    assert_eq!(
        lobby.apply(LobbyEvent::Decks(Vec::new())),
        Some(LobbyRequest::ListSeats)
    );
    assert!(matches!(
        lobby.apply(LobbyEvent::Seats(listing)),
        Some(LobbyRequest::TakeSeat { .. })
    ));
}

/// The house's table rebuilt after a restart is an offline seat, so its end
/// comes back to the offline lobby.
#[test]
fn a_restarted_house_game_sits_down_offline() {
    let mut lobby = Lobby::new();
    let handover = SeatHandover {
        game_id: "offline".to_string(),
        seat: 0,
        seat_token: String::new(),
        local: true,
    };
    lobby.resume_offline_table(handover.clone());
    assert!(lobby.offline());
    assert_eq!(*lobby.screen(), Screen::Seated(handover));
}

/// Watching a table (`docs/protocol/watching.md` §"Spectators
/// (protocol 26)") seats the shell as a spectator: no chair, and the
/// session as what buys the watch socket.
#[test]
fn watching_a_table_hands_the_shell_a_spectators_ticket() {
    let mut lobby = seated_lobby();
    assert!(lobby.watch_table("g9"));
    let Screen::Seated(handover) = lobby.screen().clone() else {
        panic!("seated to watch");
    };
    assert!(handover.watching());
    assert_eq!(handover.game_id, "g9");
    assert_eq!(handover.seat_token, "tok", "the session, not a seat token");
    assert!(!lobby.watch_table("g9"), "not twice from the table");
}

/// A table is watchable while it is played, allows it, and holds no chair
/// of this player's.
#[test]
fn only_a_running_table_that_allows_it_is_watchable() {
    let mut game = GameSummary {
        id: "g".to_string(),
        state: "playing".to_string(),
        spectators_allowed: true,
        ..GameSummary::default()
    };
    assert!(game.watchable());
    game.spectators_allowed = false;
    assert!(!game.watchable());
    game.spectators_allowed = true;
    game.state = "waiting".to_string();
    assert!(!game.watchable());
}

/// Report 33: getting up from a table on purpose is told to the gateway with
/// the session that sat there, by a signed-in account and a guest alike, and
/// to nobody offline or signed out, where there is nobody to tell. On the old
/// code `Lobby::depart` did not exist.
#[test]
fn leaving_a_table_on_purpose_is_told_to_the_session_that_sat_there() {
    let lobby = seated_lobby();
    assert_eq!(
        lobby.depart(),
        Some(LobbyRequest::Depart {
            token: "tok".to_string()
        })
    );
    assert_eq!(Lobby::new().depart(), None, "signed out: nobody to tell");
    assert_eq!(offline_lobby().depart(), None, "offline: nobody to tell");
}
