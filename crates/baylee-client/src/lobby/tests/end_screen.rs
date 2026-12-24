//! The two ways out of a finished game, and the road back to the lobby. Which of them is offered depends on whether there is a table to ask another of, they are hung in the row `hud::spawn_finish` left for them rather than in a bar the lobby spawns over the felt, and a keyboard reaches both — `Enter` and `Space` answer the lead way, `Esc` the quiet one, and the rematch a press records is what tells them apart. Coming back is the other half: the lobby lands where it was, the table that was played is gone from the list, and nothing is refused on the way. `DuelPlugin` is not in these apps, so the phase is moved by hand and only the row's own buttons are read; what the duel draws above it is not tested here.

#[allow(clippy::wildcard_imports)] // this module's own vocabulary
use super::*;

/// The end screen has a way out for somebody with no pointer.
///
/// `DuelSet::Input` stops at `DuelPhase::Playing`, so on the verdict sheet
/// every key did nothing at all: it was the one screen in the client a
/// keyboard could reach and not leave. Offline there is a single button, so
/// all three of Escape, Space and Enter are the same door — and each is
/// pressed on its own frame, because one that fired on the wrong action would
/// otherwise hide behind another that fired correctly.
#[test]
fn a_keyboard_can_leave_the_end_screen() {
    for key in [KeyCode::Escape, KeyCode::Space, KeyCode::Enter] {
        let mut app = headless();
        app.world_mut().resource_mut::<LobbyState>().offline =
            Some(super::offline::Offline::without_a_file());
        tap_control(&mut app, "play offline", |p| {
            *p == Press::Front(FrontPress::PlayOffline)
        });
        tap_control(&mut app, "play the house", |p| {
            *p == Press::Play(PlayPress::PlayHouse)
        });
        for phase in [DuelPhase::Playing, DuelPhase::Finished] {
            app.world_mut()
                .resource_mut::<NextState<DuelPhase>>()
                .set(phase);
            app.update();
        }
        // The sheet is the duel's; this app has no `DuelPlugin`, so only the
        // row's buttons are here — which is all this reads.
        let mut exits = app.world_mut().query::<&Press>();
        assert!(
            exits
                .iter(app.world())
                .any(|p| *p == Press::End(EndPress::Leave)),
            "the way back is drawn"
        );
        app.world_mut()
            .resource_mut::<Messages<DuelCommand>>()
            .clear();

        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(key);
        app.update();
        let closed: Vec<DuelCommand> = app
            .world_mut()
            .resource_mut::<Messages<DuelCommand>>()
            .drain()
            .collect();
        assert!(
            closed.iter().any(|c| matches!(c, DuelCommand::Close)),
            "{key:?} left the end screen: {closed:?}"
        );
    }
}

/// The branch the test above cannot reach: which way out a key *chooses*.
///
/// Offline there is only ever one button on the sheet, so all three keys land
/// on it and the selection in `leave_keys` never runs. At a gateway's table
/// there are two, and the rule is the sheet's own: `Enter` and `Space` answer
/// the **lead** way — *play again* — while `Esc` is the quiet one and goes
/// back to the lobby. Both write a `Close`; what separates them is whether a
/// rematch was recorded for the way out to send.
#[test]
fn a_keyboard_answers_the_lead_way_out_and_escape_still_leaves() {
    for (key, rematch) in [
        (KeyCode::Enter, Some("g1")),
        (KeyCode::Space, Some("g1")),
        (KeyCode::Escape, None),
    ] {
        let mut app = headless();
        stocked(&mut app);
        {
            let mut state = app.world_mut().resource_mut::<LobbyState>();
            state.lobby.host(GameMode::Ai);
            state.lobby.apply(LobbyEvent::Seated(SeatHandover {
                game_id: "g1".to_string(),
                seat: 0,
                seat_token: "st".to_string(),
                local: false,
            }));
            // Stand in for the dial that opened the game now ending, so the
            // poller leaves the socket alone.
            state.connected = true;
        }
        phase(&mut app, DuelPhase::Finished);
        let found = presses(&mut app);
        assert!(
            found.contains(&Press::End(EndPress::PlayAgain))
                && found.contains(&Press::End(EndPress::Leave)),
            "both ways out are drawn: {found:?}"
        );
        app.world_mut()
            .resource_mut::<Messages<DuelCommand>>()
            .clear();

        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(key);
        app.update();
        let closed: Vec<DuelCommand> = app
            .world_mut()
            .resource_mut::<Messages<DuelCommand>>()
            .drain()
            .collect();
        assert!(
            closed.iter().any(|c| matches!(c, DuelCommand::Close)),
            "{key:?} left the end screen: {closed:?}"
        );
        assert_eq!(
            app.world().resource::<LobbyState>().lobby.rematch_wanted(),
            rematch,
            "{key:?} took the wrong way out"
        );
    }
}

/// The chat stays open over the result: people say thank you there. A space
/// between two words must not deal them the next game, nor `Enter`, which
/// sends the line, nor the `Esc` that lets go of the box.
#[test]
fn a_line_typed_into_the_chat_is_no_answer_to_the_result() {
    for key in [KeyCode::Space, KeyCode::Enter, KeyCode::Escape] {
        let mut app = headless();
        app.init_resource::<crate::social::ChatUi>();
        stocked(&mut app);
        {
            let mut state = app.world_mut().resource_mut::<LobbyState>();
            state.lobby.host(GameMode::Ai);
            state.lobby.apply(LobbyEvent::Seated(SeatHandover {
                game_id: "g1".to_string(),
                seat: 0,
                seat_token: "st".to_string(),
                local: false,
            }));
            state.connected = true;
        }
        phase(&mut app, DuelPhase::Finished);
        let closes = |app: &mut App, typing: bool| {
            app.world_mut()
                .resource_mut::<crate::social::ChatUi>()
                .typing = typing;
            app.world_mut()
                .resource_mut::<Messages<DuelCommand>>()
                .clear();
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.reset_all();
            keys.press(key);
            app.update();
            app.world_mut()
                .resource_mut::<Messages<DuelCommand>>()
                .drain()
                .any(|c| matches!(c, DuelCommand::Close))
        };
        assert!(!closes(&mut app, true), "{key:?} was the chat's");
        assert!(closes(&mut app, false), "{key:?} is the sheet's again");
    }
}

/// And coming back from it leaves the lobby as it found it.
///
/// The finished offline table used to stay in the list as `yours` and
/// `"playing"`, so the very next listing made `Lobby::reclaim_a_seat` ask for
/// the ticket to that chair — a request offline can only refuse, in English,
/// in red, in the corner of a lobby of a player who had done nothing but
/// finish a game. Both halves are one cause and this is the wiring for it:
/// `came_back` is where the host stops existing, so it is where the table
/// does too.
#[test]
fn coming_back_from_an_offline_duel_leaves_no_table_and_no_refusal() {
    let mut app = headless();
    app.world_mut().resource_mut::<LobbyState>().offline =
        Some(super::offline::Offline::without_a_file());
    tap_control(&mut app, "play offline", |p| {
        *p == Press::Front(FrontPress::PlayOffline)
    });
    tap_control(&mut app, "play the house", |p| {
        *p == Press::Play(PlayPress::PlayHouse)
    });
    // One tap seats you without re-reading the list, so the room is not in
    // `games()` yet — it is the refresh on the way *back* that lists it, and
    // that is the listing this is about.

    // `DuelPlugin` is not in this app, so the phase is moved by hand — what
    // `DuelCommand::Open` and the leave button eventually become. `came_back`
    // hangs on `OnEnter(Closed)`.
    for phase in [DuelPhase::Playing, DuelPhase::Closed] {
        app.world_mut()
            .resource_mut::<NextState<DuelPhase>>()
            .set(phase);
        app.update();
    }
    // Decks, then tables: the refresh goes round the mailbox once per frame,
    // exactly as a gateway's answers would.
    app.update();
    app.update();

    let state = app.world().resource::<LobbyState>();
    assert_eq!(*state.lobby.screen(), Screen::Table, "back at the list");
    assert!(
        state.lobby.games().is_empty(),
        "the table it played at is gone: {:?}",
        state.lobby.games()
    );
    assert!(
        !state.lobby.decks().is_empty(),
        "and the refresh it came back through still ran"
    );
    assert_ne!(
        state.lobby.tone(),
        Tone::Refusal,
        "nothing was refused: {:?}",
        state.lobby.status()
    );
}

/// What the lobby says about the game it just came back from (#155).
///
/// The wording is `Lobby::stand_up_after`'s and is tested in client-core.
/// What is tested here is the **join** — that `came_back` reaches for it at
/// all — because a method nobody calls is this client's own recurring
/// defect, and the sibling test below is the reason it could go unnoticed:
/// with no `Duel` in the app, every path through `came_back` looks the same.
///
/// So both halves are asserted, and the second is not a formality. If
/// `came_back` took a plain `Res<Duel>` instead of an `Option`, Bevy would
/// skip the system outright in an app that has none — no failure, one
/// warning — and every other test in this file would keep passing while
/// `came_back` did nothing at all.
/// The duel the shell would be holding when seat 0 lost: the two fields
/// `came_back` reads, and nothing else. `DuelPlugin` is not in these apps, so
/// the resource is inserted by hand.
fn duel_seat_0_lost() -> crate::Duel {
    let result = baylee_engine::win::GameResult {
        winner: Some(baylee_engine::win::Victor::Player(PlayerId::new(1))),
        reason: baylee_engine::win::EndReason::LastPlayerStanding,
    };
    crate::Duel {
        statics: Some(baylee_view::GameStatic {
            decision_secs: None,
            reconnect_secs: None,
            table_seed: 0,
            view_version: baylee_view::VIEW_VERSION,
            game_id: "g".into(),
            your_seat: PlayerId::new(0),
            seats: vec![baylee_view::SeatIdentity {
                player: PlayerId::new(0),
                display_name: "me".into(),
                is_ai: false,
                away: false,
                team: None,
                guest: false,
            }],
            prints: vec![],
        }),
        interaction: Some(baylee_client_core::Interaction::new(
            baylee_engine::choice::Pending::GameOver(result),
            PlayerId::new(0),
        )),
        ..crate::Duel::default()
    }
}

#[test]
fn the_lobby_says_which_way_the_game_went_and_not_only_that_it_is_over() {
    let mut app = came_back_from_a_duel(Some(duel_seat_0_lost()));
    assert_eq!(
        app.world().resource::<LobbyState>().lobby.status(),
        "You lost. Only one player left in the game",
    );

    // And with no duel to ask, which is an embedder with its own, and every
    // other test in this file. The old sentence is the fallback and not a
    // bug — what would be a bug is silence, or `came_back` not running.
    app = came_back_from_a_duel(None);
    let state = app.world().resource::<LobbyState>();
    assert_eq!(state.lobby.status(), "the game ended");
    assert_eq!(
        *state.lobby.screen(),
        Screen::Table,
        "and it still stood up, which is the half a skipped system would lose",
    );
}

#[test]
fn a_local_interruption_is_never_remembered_as_a_draw_or_deck_loss() {
    let mut duel = duel_seat_0_lost();
    duel.closed = Some(crate::host::Closure::Interrupted);
    assert!(super::systems::ended_as(Some(&duel)).is_none());
    let app = came_back_from_a_duel(Some(duel));
    assert_eq!(
        app.world().resource::<LobbyState>().lobby.status(),
        "the game ended"
    );
    assert!(matches!(
        app.world().resource::<LobbyState>().lobby.screen(),
        Screen::Table
    ));
}

/// Seats at an offline table, optionally installs a `Duel`, and comes back.
///
/// The phase is moved by hand for the reason the rest of this file gives:
/// `DuelPlugin` is not here, so nothing else writes `DuelPhase`.
fn came_back_from_a_duel(duel: Option<crate::Duel>) -> App {
    let mut app = headless();
    app.world_mut().resource_mut::<LobbyState>().offline =
        Some(super::offline::Offline::without_a_file());
    tap_control(&mut app, "play offline", |p| {
        *p == Press::Front(FrontPress::PlayOffline)
    });
    tap_control(&mut app, "play the house", |p| {
        *p == Press::Play(PlayPress::PlayHouse)
    });
    if let Some(duel) = duel {
        app.world_mut().insert_resource(duel);
    }
    for phase in [DuelPhase::Playing, DuelPhase::Closed] {
        app.world_mut()
            .resource_mut::<NextState<DuelPhase>>()
            .set(phase);
        app.update();
    }
    app
}

/// A game counts for the deck that played it. The deck picked for the next
/// game is something else: a player waiting in a room can pick another
/// without touching the chair, and it is the chair that plays.
#[test]
fn a_finished_game_counts_for_the_deck_in_the_chair() {
    let mut app = headless();
    // The device already has a deck with the same ID. The handover below
    // bypasses the usual login frame, as a session restored at a seat can.
    let mut device = crate::prefs::Prefs::default();
    device.edit().record_deck_game("played", true);
    device.edit().record_deck_game("played", true);
    app.world_mut().insert_resource(device);
    let handover = SeatHandover {
        game_id: "g".to_string(),
        seat: 0,
        seat_token: "st".to_string(),
        local: false,
    };
    seated_at(&mut app, handover);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.apply(LobbyEvent::Decks(vec![
            DeckSummary {
                id: "picked".to_string(),
                name: "Picked".to_string(),
                ..Default::default()
            },
            DeckSummary {
                id: "played".to_string(),
                name: "Played".to_string(),
                ..Default::default()
            },
        ]));
        state.lobby.select_deck(0);
        state
            .lobby
            .apply(LobbyEvent::Games(GameListing::of(vec![GameSummary {
                id: "g".to_string(),
                seats: vec![GameSeat {
                    seat: 0,
                    you: true,
                    deck: "Played".to_string(),
                    ..Default::default()
                }],
                ..Default::default()
            }])));
    }
    app.world_mut().insert_resource(duel_seat_0_lost());
    for phase in [DuelPhase::Playing, DuelPhase::Closed] {
        app.world_mut()
            .resource_mut::<NextState<DuelPhase>>()
            .set(phase);
        app.update();
    }
    let prefs = app.world().resource::<crate::prefs::Prefs>().all();
    assert_eq!(prefs.stats_for_deck("played").games_played, 1);
    assert_eq!(prefs.stats_for_deck("played").wins, 0);
    assert_eq!(prefs.stats_for_deck("picked").games_played, 0);
    let mut prefs = app.world_mut().resource_mut::<crate::prefs::Prefs>();
    prefs.detach();
    assert_eq!(prefs.all().stats_for_deck("played").games_played, 2);
    assert_eq!(prefs.all().stats_for_deck("played").wins, 2);
}

/// A duel against the house offers one way out, and it is the lead answer.
///
/// Found live rather than reasoned about: a conceded offline duel drew a
/// brass *play again* in the middle of its end screen, and pressing it would
/// have asked the gateway for another of a table the gateway has never heard
/// of. An offline seat is `Screen::Seated` like any other — `systems::poll`
/// branches on `handover.local`, not on the variant — so the test that
/// matters is the flag and not the screen.
#[test]
fn a_duel_against_the_house_offers_one_way_out_and_no_rematch() {
    let mut app = headless();
    stocked(&mut app);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.host(GameMode::Ai);
        state.lobby.apply(LobbyEvent::Seated(SeatHandover {
            game_id: "offline".to_string(),
            seat: 0,
            seat_token: String::new(),
            local: true,
        }));
        state.connected = true;
    }
    app.world_mut().spawn(crate::hud::FinishExits);
    phase(&mut app, DuelPhase::Finished);

    let found = presses(&mut app);
    assert!(
        !found.contains(&Press::End(EndPress::PlayAgain)),
        "there is no table to ask for another of: {found:?}"
    );
    assert!(found.contains(&Press::End(EndPress::Leave)), "{found:?}");
}

/// The ways out belong *in* the duel's end screen, not floating over the board.
///
/// `hud::spawn_finish` leaves one row marked `FinishExits` and this is the
/// only thing that joins the two plugins — no call, no ordering, no shared
/// resource. So the marker is put down by hand here and the buttons have to
/// find it: a lobby that went back to spawning a bar of its own over the
/// table would pass every other test in this file, and the screen would have
/// a hole in the middle of it with two buttons hovering above the felt.
#[test]
fn the_ways_out_are_put_in_the_row_the_end_screen_left_for_them() {
    let mut app = headless();
    stocked(&mut app);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.host(GameMode::Ai);
        state.lobby.apply(LobbyEvent::Seated(SeatHandover {
            game_id: "g1".to_string(),
            seat: 0,
            seat_token: "st".to_string(),
            local: false,
        }));
        state.connected = true;
    }
    let row = app.world_mut().spawn(crate::hud::FinishExits).id();
    phase(&mut app, DuelPhase::Finished);

    let mut buttons = app.world_mut().query::<(Entity, &Press)>();
    let ways: Vec<Entity> = buttons
        .iter(app.world())
        .filter(|(_, p)| matches!(p, Press::End(EndPress::PlayAgain | EndPress::Leave)))
        .map(|(e, _)| e)
        .collect();
    assert_eq!(ways.len(), 2, "both ways out");
    for way in ways {
        let parent = app
            .world()
            .entity(way)
            .get::<ChildOf>()
            .map(ChildOf::parent);
        assert_eq!(parent, Some(row), "a way out was hung somewhere else");
    }
    let mut bars = app
        .world_mut()
        .query_filtered::<Entity, With<LeaveButton>>();
    assert_eq!(
        bars.iter(app.world()).count(),
        0,
        "the fallback bar was built even though the screen had left a row"
    );

    // And it settles: the same frame twice must not hang a second pair.
    app.update();
    let mut again = app.world_mut().query::<&Press>();
    assert_eq!(
        again
            .iter(app.world())
            .filter(|p| matches!(p, Press::End(EndPress::PlayAgain | EndPress::Leave)))
            .count(),
        2,
        "the ways out were spawned again on the next frame"
    );
}

/// The whole *play again* path from the player's side: the button stands over
/// the finished game, pressing it and coming back asks the gateway for the
/// next table, and the ticket that answers seats them again.
///
/// Written as a press rather than as a hand-built request because these two
/// halves are exactly the pair that can be wired to nothing: a button no
/// system reads and a reader no button reaches both pass a test that calls
/// the method itself.
#[test]
fn playing_again_is_asked_for_from_the_button_over_a_finished_game() {
    let mut app = headless();
    stocked(&mut app);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        // A table against the house, for the reason the test above gives.
        state.lobby.host(GameMode::Ai);
        state.lobby.apply(LobbyEvent::Seated(SeatHandover {
            game_id: "g1".to_string(),
            seat: 0,
            seat_token: "st".to_string(),
            local: false,
        }));
        // Stand in for the dial that opened the game now ending.
        state.connected = true;
    }
    phase(&mut app, DuelPhase::Finished);
    let found = presses(&mut app);
    assert!(
        found.contains(&Press::End(EndPress::PlayAgain)),
        "{found:?}"
    );
    assert!(
        found.contains(&Press::End(EndPress::Leave)),
        "leaving stays on offer"
    );

    press(&mut app, Press::End(EndPress::PlayAgain));
    assert_eq!(
        app.world().resource::<LobbyState>().lobby.rematch_wanted(),
        Some("g1"),
        "the button recorded nothing for the way out to send"
    );
    phase(&mut app, DuelPhase::Closed);
    assert_eq!(
        app.world().resource::<LobbyState>().lobby.rematch_wanted(),
        None,
        "and leaving the table spent it, rather than re-reading the list"
    );

    // The reply is an ordinary ticket, to a table that is not the one played.
    // A rematch room is a *room*: `POST …/rematch` marks the presser ready
    // and tries to start, so it is running only once the other player has
    // pressed too. Whoever presses first holds a good ticket to a table that
    // has not begun, which is why the ticket alone does not open a duel —
    // doing that is how a player came to be sitting in front of an empty
    // table with no way back to the lobby.
    app.world_mut().resource_mut::<LobbyState>().connected = true;
    app.world()
        .resource::<Mailbox>()
        .0
        .lock()
        .expect("mailbox")
        .push(Reply::Event(LobbyEvent::Seated(SeatHandover {
            game_id: "g2".to_string(),
            seat: 1,
            seat_token: "st2".to_string(),
            local: false,
        })));
    app.update();
    assert!(
        matches!(
            app.world().resource::<LobbyState>().lobby.screen(),
            Screen::Table
        ),
        "the seat is held while the room is still waiting"
    );

    // And the listing is what says the other player has pressed theirs.
    app.world()
        .resource::<Mailbox>()
        .0
        .lock()
        .expect("mailbox")
        .push(Reply::Event(LobbyEvent::Games(GameListing::of(vec![
            GameSummary {
                id: "g2".to_string(),
                state: "playing".to_string(),
                rematch: true,
                seats: vec![GameSeat {
                    seat: 1,
                    taken: true,
                    you: true,
                    ready: true,
                    ..GameSeat::default()
                }],
                ..GameSummary::default()
            },
        ]))));
    app.update();
    let Screen::Seated(handover) = app.world().resource::<LobbyState>().lobby.screen() else {
        panic!("the ticket seats the player again");
    };
    assert_eq!(handover.game_id, "g2");
}

/// What a fake gateway heard (the request line and `Authorization` of each
/// request, in arrival order) and has not yet answered.
#[derive(Default)]
struct Fake {
    heard: std::sync::Mutex<Vec<(String, String)>>,
    held: std::sync::Mutex<Vec<(String, std::net::TcpStream)>>,
    /// Once set, everything is answered on arrival.
    open: std::sync::atomic::AtomicBool,
}

type Heard = std::sync::Arc<Fake>;

/// The consent of hosted game `g1`.
const SHARE: &str = "PUT /replays/g1/share";

impl Fake {
    /// The requests heard so far.
    fn lines(&self) -> Vec<(String, String)> {
        self.heard.lock().expect("heard").clone()
    }

    /// Answers every request held, and every later one at once, with `404`,
    /// so the lobby's threads end (the app's own drop tells the gateway the
    /// client quit, and waits for the answer).
    fn let_go(&self) {
        self.open.store(true, std::sync::atomic::Ordering::SeqCst);
        for (_, stream) in self.held.lock().expect("held").drain(..) {
            Self::refuse(stream);
        }
    }

    fn refuse(stream: std::net::TcpStream) {
        Self::say(stream, "404 X", r#"{"error":"not here"}"#);
    }

    /// How many consents were asked for.
    fn asked(&self) -> usize {
        self.lines()
            .iter()
            .filter(|(line, _)| line.starts_with(SHARE))
            .count()
    }

    /// The consent it holds, once it is here.
    fn consent(&self) -> std::net::TcpStream {
        for _ in 0..500 {
            let mut held = self.held.lock().expect("held");
            if let Some(at) = held.iter().position(|(line, _)| line.starts_with(SHARE)) {
                return held.remove(at).1;
            }
            drop(held);
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        panic!("nothing was asked for: {:?}", self.lines());
    }

    /// Answers the consent it holds.
    fn answer(&self, status: &str, body: &str) {
        Self::say(self.consent(), status, body);
    }

    /// Breaks the line of the consent it holds.
    fn hang_up(&self) {
        drop(self.consent());
    }

    fn say(mut stream: std::net::TcpStream, status: &str, body: &str) {
        use std::io::Write as _;
        let _ = stream.write_all(
            format!(
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
            .as_bytes(),
        );
    }
}

/// A gateway that remembers every request and answers none until it is let
/// go: a reply landing mid-test would overwrite the lobby's status line,
/// which a test reads.
fn listening_gateway() -> (String, Heard) {
    use std::io::Read as _;
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().expect("addr").port();
    let fake = Heard::default();
    let record = fake.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { return };
            let mut raw = Vec::new();
            let mut buf = [0u8; 1024];
            while let Ok(n) = stream.read(&mut buf) {
                raw.extend_from_slice(&buf[..n]);
                // With its body: closed over unread bytes, the connection is
                // reset and the answer lost.
                let text = String::from_utf8_lossy(&raw).to_ascii_lowercase();
                let whole = text.split_once("\r\n\r\n").is_some_and(|(head, body)| {
                    let length = head
                        .lines()
                        .find_map(|l| l.strip_prefix("content-length:")?.trim().parse().ok());
                    body.len() >= length.unwrap_or(0)
                });
                if n == 0 || whole {
                    break;
                }
            }
            let text = String::from_utf8_lossy(&raw).to_string();
            let line = text.lines().next().unwrap_or_default().to_string();
            let bearer = text
                .lines()
                .find_map(|l| {
                    let (name, value) = l.split_once(':')?;
                    name.eq_ignore_ascii_case("authorization")
                        .then(|| value.trim().to_string())
                })
                .unwrap_or_default();
            record
                .heard
                .lock()
                .expect("heard")
                .push((line.clone(), bearer));
            if record.open.load(std::sync::atomic::Ordering::SeqCst) {
                Fake::refuse(stream);
            } else {
                record.held.lock().expect("held").push((line, stream));
            }
        }
    });
    (format!("http://127.0.0.1:{port}"), fake)
}

/// Waits (at most five seconds) until `heard` holds a request whose line
/// starts with `line`, and says whether it did.
fn waits_for(heard: &Heard, line: &str) -> bool {
    for _ in 0..100 {
        if heard.lines().iter().any(|(l, _)| l.starts_with(line)) {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    false
}

/// A signed-in player seated at a gateway's table, the gateway at `base`,
/// who comes back to the lobby holding `duel`.
fn came_back_from_a_gateway_table(base: &str, duel: crate::Duel) -> App {
    came_back_from_a_table(base, 0, duel)
}

/// The same from `seat`, which may be a spectator's.
fn came_back_from_a_table(base: &str, seat: u32, duel: crate::Duel) -> App {
    let mut app = headless();
    stocked(&mut app);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.gateway = base.to_string();
        state.lobby.host(GameMode::Ai);
        state.lobby.apply(LobbyEvent::Seated(SeatHandover {
            game_id: "g1".to_string(),
            seat,
            seat_token: "st".to_string(),
            local: false,
        }));
        state.connected = true;
    }
    app.insert_resource(duel);
    phase(&mut app, DuelPhase::Playing);
    phase(&mut app, DuelPhase::Closed);
    app
}

/// Report 33: a player who left from the game menu (`Duel::departing`) tells
/// the gateway on the way back, with the session that sat there, so the
/// house takes the chair now and not when the reconnect window runs out; the
/// lobby notes "You left the table". Coming back without having left sends
/// nothing: the same fake gateway hears the lobby's other requests (it is
/// the witness that it hears at all), but no `POST /lobby/depart`. On the
/// old code `came_back` never read `departing`, so the first wait times out.
#[test]
fn a_player_who_left_the_table_tells_the_gateway_with_their_session() {
    let (base, heard) = listening_gateway();
    let app = came_back_from_a_gateway_table(
        &base,
        crate::Duel {
            departing: true,
            ..crate::Duel::default()
        },
    );
    assert_eq!(
        app.world().resource::<LobbyState>().lobby.status(),
        Phrase::LeftTheTable.text(Lang::En),
        "the lobby says so"
    );
    assert!(
        waits_for(&heard, "POST /lobby/depart"),
        "the gateway was not told: {:?}",
        heard.lines()
    );
    let departs: Vec<_> = heard
        .lines()
        .into_iter()
        .filter(|(l, _)| l.starts_with("POST /lobby/depart"))
        .collect();
    assert_eq!(departs.len(), 1, "once: {departs:?}");
    assert_eq!(departs[0].1, "Bearer tok", "as the session that sat there");
    heard.let_go();

    let (base, heard) = listening_gateway();
    let _app = came_back_from_a_gateway_table(&base, crate::Duel::default());
    assert!(
        waits_for(&heard, "GET /decks"),
        "the lobby re-read the decks, so this gateway hears what is sent"
    );
    let told = heard.lines();
    heard.let_go();
    assert!(
        !told.iter().any(|(l, _)| l.contains("/lobby/depart")),
        "nobody left, nothing was told: {told:?}"
    );

    // A spectator who leaves has no chair here: saying they left would give up
    // the one they hold at another table.
    let (base, heard) = listening_gateway();
    let _app = came_back_from_a_table(
        &base,
        SeatHandover::WATCH,
        crate::Duel {
            departing: true,
            ..crate::Duel::default()
        },
    );
    assert!(waits_for(&heard, "GET /decks"));
    let told = heard.lines();
    heard.let_go();
    assert!(
        !told.iter().any(|(l, _)| l.contains("/lobby/depart")),
        "a spectator left, nothing was told: {told:?}"
    );
}

/// Offline there is nobody to tell: leaving the house's table stands the
/// player up with the same note and sends nothing (an offline performer
/// refuses a `Depart` in words, so a dispatch would turn the note into a
/// refusal one update later).
#[test]
fn leaving_an_offline_table_says_so_and_sends_nothing() {
    let mut app = came_back_from_a_duel(Some(crate::Duel {
        departing: true,
        ..crate::Duel::default()
    }));
    for _ in 0..3 {
        app.update();
    }
    let state = app.world().resource::<LobbyState>();
    assert_eq!(state.lobby.status(), Phrase::LeftTheTable.text(Lang::En));
    assert_ne!(
        state.lobby.tone(),
        Tone::Refusal,
        "{:?}",
        state.lobby.status()
    );
    assert!(state.lobby.depart().is_none(), "offline has no one to tell");
    assert_eq!(*state.lobby.screen(), Screen::Table);
}

/// The ways out of a finished game, in the order they stand in the row the
/// end screen left for them.
///
/// Read off the row's children and not off [`presses`], which sorts what it
/// finds: the order is the claim (the lead way first, the quiet one last).
fn ways_out(app: &mut App) -> Vec<EndPress> {
    let row = app.world_mut().spawn(crate::hud::FinishExits).id();
    phase(app, DuelPhase::Finished);
    let children: Vec<Entity> = app
        .world()
        .entity(row)
        .get::<Children>()
        .map_or_default(|children| children.iter().collect());
    children
        .into_iter()
        .filter_map(|child| match app.world().entity(child).get::<Press>() {
            Some(Press::End(way)) => Some(*way),
            _ => None,
        })
        .collect()
}

/// Seats the lobby at a table of this handover, as the gateway's answer does.
fn seated_at(app: &mut App, handover: SeatHandover) {
    stocked(app);
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    state.lobby.host(GameMode::Ai);
    state.lobby.apply(LobbyEvent::Seated(handover));
    // Stand in for the dial that opened the game now ending.
    state.connected = true;
}

/// A game played here, against the house, can be watched again from its
/// end screen: between the play-again it cannot have and the way back.
#[test]
fn a_finished_game_against_the_house_offers_watch_replay_before_the_way_back() {
    let mut app = headless();
    seated_at(
        &mut app,
        SeatHandover {
            game_id: "offline".to_string(),
            seat: 0,
            seat_token: String::new(),
            local: true,
        },
    );
    assert_eq!(
        ways_out(&mut app),
        [EndPress::Replay, EndPress::Leave],
        "a local game: no play again, a replay, the way back"
    );
}

/// A hosted game this player sat in: play again first (the lead answer),
/// the replay, then the way back.
#[test]
fn a_finished_hosted_game_offers_play_again_then_watch_replay_then_the_way_back() {
    let mut app = headless();
    seated_at(
        &mut app,
        SeatHandover {
            game_id: "g1".to_string(),
            seat: 0,
            seat_token: "st".to_string(),
            local: false,
        },
    );
    assert_eq!(
        ways_out(&mut app),
        [EndPress::PlayAgain, EndPress::Replay, EndPress::Leave]
    );
}

/// The replay of a game just played knows which seat was an AI's account
/// before any list of replays says so.
#[test]
fn the_replay_after_a_ranked_game_keeps_the_ais_mark() {
    let mut app = headless();
    seated_at(
        &mut app,
        SeatHandover {
            game_id: "g1".to_string(),
            seat: 0,
            seat_token: "st".to_string(),
            local: false,
        },
    );
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    super::super::replays::from_the_end(EndPress::Replay, &mut state, None, &[1]);
    let next = state.replays.next.clone().expect("a replay is next");
    assert_eq!(next.ai_seats, [1]);
}

/// A game only watched has no replay to offer: the player has no seat in
/// its record, and the gateway would refuse the tape.
#[test]
fn a_finished_game_only_watched_offers_no_replay() {
    let mut app = headless();
    seated_at(
        &mut app,
        SeatHandover {
            game_id: "g1".to_string(),
            seat: SeatHandover::WATCH,
            seat_token: "session".to_string(),
            local: false,
        },
    );
    assert_eq!(ways_out(&mut app), [EndPress::Leave]);
    let found = presses(&mut app);
    assert!(
        !found.contains(&Press::End(EndPress::Replay)),
        "a watched game offered a replay: {found:?}"
    );
}

/// The end of a replay has its own ways: from the start again, from the
/// next perspective, and back (to the Replays tab).
#[test]
fn the_end_of_a_replay_offers_watch_again_watch_from_and_the_way_back() {
    let mut app = headless();
    stocked(&mut app);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .watch_replay(baylee_client_core::lobby::ReplayHandover {
            source: baylee_client_core::lobby::ReplayRef::Memory,
            perspective: baylee_client_core::replay::Perspective::Seat(PlayerId::new(0)),
            verify: baylee_client_core::replay::Verify::Stop,
            from_end_screen: true,
            ai_seats: Vec::new(),
        });
    assert!(
        matches!(
            app.world().resource::<LobbyState>().lobby.screen(),
            Screen::Replay(_)
        ),
        "the lobby is not on a replay"
    );
    assert_eq!(
        ways_out(&mut app),
        [EndPress::WatchAgain, EndPress::WatchFrom, EndPress::Leave]
    );
}

// ------------------------------------------------ the consent over the ways

/// What a ticked box draws in its square (a tick), and what an unticked
/// one does (nothing: an empty square).
const TICKED: &str = "\u{f00c}";
const UNTICKED: &str = "";
/// Asked for, and the gateway has not said so yet.
const PENDING: &str = "\u{f017}";

/// A hosted game's handover.
fn hosted(game: &str) -> SeatHandover {
    SeatHandover {
        game_id: game.to_string(),
        seat: 0,
        seat_token: "st".to_string(),
        local: false,
    }
}

/// The end sheet as the duel leaves it: a sheet holding the row of ways,
/// finished. The consent is hung in the sheet, so the row needs one.
fn finished_sheet(app: &mut App) -> (Entity, Entity) {
    let sheet = app.world_mut().spawn_empty().id();
    let row = app
        .world_mut()
        .spawn((crate::hud::FinishExits, ChildOf(sheet)))
        .id();
    phase(app, DuelPhase::Finished);
    app.update();
    (sheet, row)
}

/// The consent boxes standing.
fn consents(app: &mut App) -> Vec<Entity> {
    let mut query = app.world_mut().query::<(Entity, &Press)>();
    query
        .iter(app.world())
        .filter(|(_, p)| **p == Press::End(EndPress::Share))
        .map(|(e, _)| e)
        .collect()
}

/// What the box of a consent draws: the text in its square, empty where
/// the square is empty. The square is the consent's first child, its words
/// the second.
fn box_of(app: &App, consent: Entity) -> String {
    let first = app
        .world()
        .entity(consent)
        .get::<Children>()
        .and_then(|c| c.iter().next())
        .expect("the consent has a box");
    app.world()
        .entity(first)
        .get::<Children>()
        .into_iter()
        .flat_map(bevy::ecs::relationship::RelationshipTarget::iter)
        .filter_map(|e| app.world().entity(e).get::<Text>().map(|t| t.0.clone()))
        .collect()
}

fn children_of(app: &App, parent: Entity) -> Vec<Entity> {
    app.world()
        .entity(parent)
        .get::<Children>()
        .map_or_default(|c| c.iter().collect())
}

/// The ways in the row, in order.
fn row_ways(app: &App, row: Entity) -> Vec<EndPress> {
    children_of(app, row)
        .into_iter()
        .filter_map(|e| match app.world().entity(e).get::<Press>() {
            Some(Press::End(way)) => Some(*way),
            _ => None,
        })
        .collect()
}

fn drained_closes(app: &mut App) -> Vec<DuelCommand> {
    app.world_mut()
        .resource_mut::<Messages<DuelCommand>>()
        .drain()
        .collect()
}

/// A finished hosted game this player sat in asks the consent: one box,
/// ticked, standing in the sheet just before the row of ways, which keeps
/// its three.
#[test]
fn a_finished_hosted_game_shows_one_consent_ticked_before_the_ways() {
    let mut app = headless();
    seated_at(&mut app, hosted("g1"));
    let (sheet, row) = finished_sheet(&mut app);

    let found = consents(&mut app);
    assert_eq!(found.len(), 1, "one consent: {found:?}");
    let consent = found[0];
    assert_eq!(box_of(&app, consent), TICKED, "ticked unless unticked");
    assert_eq!(
        children_of(&app, sheet),
        [consent, row],
        "the consent stands over the row of ways, not among them"
    );
    assert_eq!(
        row_ways(&app, row),
        [EndPress::PlayAgain, EndPress::Replay, EndPress::Leave]
    );
    assert!(
        app.world().entity(consent).contains::<DuelExit>(),
        "it is torn down with the other controls"
    );
    // It settles: the same frame again must not hang a second.
    app.update();
    app.update();
    assert_eq!(consents(&mut app), [consent]);
    assert_eq!(children_of(&app, sheet), [consent, row]);
}

/// Pressing it flips the consent of that game, true to false and back,
/// redraws the box, and never leaves the table.
#[test]
fn pressing_the_consent_flips_it_and_redraws_without_closing_the_table() {
    // Not answered yet: the gateway's word would move the box.
    let (mut app, gateway) = at_a_gateway("g1");
    let (sheet, row) = finished_sheet(&mut app);
    assert_eq!(app.world().resource::<LobbyState>().replays.end_share, None);
    drained_closes(&mut app);

    for (flip, expect) in [(1, false), (2, true), (3, false), (4, true)] {
        press(&mut app, Press::End(EndPress::Share));
        // The flag, at once.
        assert_eq!(
            app.world().resource::<LobbyState>().replays.end_share,
            Some(("g1".to_string(), expect)),
            "flip {flip}"
        );
        // The ways are drawn again, and in no frame is one missing.
        for frame in 0..4 {
            assert_eq!(
                (consents(&mut app).len(), row_ways(&app, row).len()),
                (1, 3),
                "flip {flip}, frame {frame}"
            );
            app.update();
        }
        let found = consents(&mut app);
        assert_eq!(found.len(), 1, "flip {flip}: one consent: {found:?}");
        assert_eq!(
            box_of(&app, found[0]),
            PENDING,
            "flip {flip}: the box states nothing the gateway has not said"
        );
        assert_eq!(children_of(&app, sheet), [found[0], row], "flip {flip}");
        assert_eq!(
            row_ways(&app, row),
            [EndPress::PlayAgain, EndPress::Replay, EndPress::Leave],
            "flip {flip}: the ways were drawn again, once"
        );
        assert!(
            !app.world().resource::<LobbyState>().replays.end_redraw,
            "flip {flip}: the redraw was done"
        );
    }

    assert_eq!(
        *app.world().resource::<State<DuelPhase>>().get(),
        DuelPhase::Finished,
        "the table stays"
    );
    assert!(
        matches!(
            app.world().resource::<LobbyState>().lobby.screen(),
            Screen::Seated(h) if h.game_id == "g1"
        ),
        "still seated at the game"
    );
    let closes = drained_closes(&mut app);
    assert!(
        closes.is_empty(),
        "the consent closed the table: {closes:?}"
    );
    assert_eq!(
        app.world().resource::<LobbyState>().lobby.rematch_wanted(),
        None,
        "and asked for no rematch"
    );

    // The first press is taken, then the last one: shared, as at the start.
    gateway.answer("200 OK", r#"{"seat":0,"shared":false}"#);
    assert!(until(&mut app, |_| gateway.asked() == 2));
    assert_eq!(consent_box(&mut app), PENDING);
    gateway.answer("200 OK", r#"{"seat":0,"shared":true}"#);
    assert!(until(&mut app, |app| consent_box(app) == TICKED));
    assert_eq!(consent_note(&mut app), "");
}

/// The gateway did not take the choice: the box goes back to what still
/// holds there, on the sheet the player is looking at. It stayed unticked
/// before, over a hand the others could go on seeing, until they had left.
#[test]
fn a_consent_the_gateway_refused_is_drawn_as_it_still_stands() {
    let (mut app, gateway) = at_a_gateway("g1");
    finished_sheet(&mut app);
    flip(&mut app);
    assert_eq!(consent_box(&mut app), PENDING, "nobody has said so yet");
    assert_eq!(consent_note(&mut app), Phrase::ReportSending.text(Lang::En));

    gateway.answer("404 X", r#"{"error":"not here"}"#);
    let back = until(&mut app, |app| consent_box(app) == TICKED);
    assert!(back, "still shared, and says so");
    assert_eq!(
        *app.world().resource::<State<DuelPhase>>().get(),
        DuelPhase::Finished,
        "heard on the sheet itself"
    );
    let note = consent_note(&mut app);
    assert!(note.contains("not here"), "and says why: {note:?}");

    // The reason goes with the next press.
    flip(&mut app);
    gateway.answer("200 OK", r#"{"seat":0,"shared":false}"#);
    assert!(until(&mut app, |app| consent_box(app) == UNTICKED));
    assert_eq!(consent_note(&mut app), "");
}

/// What the box goes back to is what the gateway holds, and not the opposite
/// of the last press: after two presses, and after a change it did take.
#[test]
fn a_refused_consent_goes_back_to_what_the_gateway_holds() {
    let (mut app, gateway) = at_a_gateway("g1");
    finished_sheet(&mut app);
    // Unticked, ticked and unticked again before the first answer is here:
    // one change is under way at a time, and none of them was taken.
    for _ in 0..3 {
        flip(&mut app);
    }
    assert_eq!(consent_box(&mut app), PENDING);
    gateway.answer("404 X", r#"{"error":"not here"}"#);
    assert!(until(&mut app, |app| consent_box(app) == TICKED));
    assert_eq!(gateway.asked(), 1, "nothing more to ask for");

    // Taken, with another press behind it, which goes out next.
    flip(&mut app);
    flip(&mut app);
    gateway.answer("200 OK", r#"{"seat":0,"shared":false}"#);
    assert!(until(&mut app, |_| gateway.asked() == 3), "shared again");
    // Refused: what the gateway took before is what holds.
    gateway.answer("404 X", r#"{"error":"not here"}"#);
    assert!(until(&mut app, |app| consent_box(app) == UNTICKED));

    // Asked to share, and the line breaks: it may have been taken, so the
    // sheet does not promise a hidden hand.
    flip(&mut app);
    gateway.answer("502 X", "");
    let heard = until(&mut app, |app| {
        let state = app.world().resource::<LobbyState>();
        state.lobby.status().contains("502")
    });
    assert!(heard, "the lobby is told");
    assert_eq!(consent_box(&mut app), TICKED, "may be shared, and says so");
}

/// Pressed again while the answer was out, and that answer never came: the
/// last press is what goes out next, and not what the lost one leaves open.
#[test]
fn a_consent_pressed_again_is_sent_after_an_answer_that_was_lost() {
    let (mut app, gateway) = at_a_gateway("g1");
    finished_sheet(&mut app);
    flip(&mut app);
    gateway.answer("200 OK", r#"{"seat":0,"shared":false}"#);
    flip(&mut app);
    assert!(until(&mut app, |_| gateway.asked() == 2), "to share");
    flip(&mut app);
    gateway.answer("502 X", "");
    assert_eq!(consent_box(&mut app), PENDING, "the first may be taken yet");
    assert!(until(&mut app, |_| gateway.asked() == 3), "and not to");
    assert_eq!(consent_box(&mut app), PENDING);
    gateway.answer("404 X", r#"{"error":"not here"}"#);
    assert!(until(&mut app, |app| consent_box(app) == TICKED));
}

/// The line breaks without an answer: the hand may be visible, and the
/// sheet says that and why.
#[test]
fn a_consent_nobody_answered_is_drawn_as_shared_with_the_reason() {
    let (mut app, gateway) = at_a_gateway("g1");
    finished_sheet(&mut app);
    flip(&mut app);
    gateway.hang_up();
    assert!(until(&mut app, |app| consent_box(app) == TICKED));
    let unconfirmed = Phrase::ReplayChangeUnconfirmed.text(Lang::En);
    assert_eq!(consent_note(&mut app), unconfirmed);
}

/// The answer to a session or a gateway that is gone is not heard. The box
/// neither waits for it nor believes it, and the next press is sent.
#[test]
fn a_consent_answered_to_an_older_session_is_not_believed() {
    let (mut app, gateway) = at_a_gateway("g1");
    finished_sheet(&mut app);
    let mailbox = app.world().resource::<Mailbox>().clone();
    flip(&mut app);
    assert!(until(&mut app, |_| gateway.asked() == 1));
    app.world_mut().resource_mut::<LobbyState>().gateway_epoch += 1;
    assert_eq!(consent_box(&mut app), TICKED);
    let unconfirmed = Phrase::ReplayChangeUnconfirmed.text(Lang::En);
    assert_eq!(consent_note(&mut app), unconfirmed);

    // The thread of the request lets its mailbox go once it has answered.
    let asking = std::sync::Arc::strong_count(&mailbox.0);
    gateway.answer("200 OK", r#"{"seat":0,"shared":false}"#);
    let answered = |_: &mut App| std::sync::Arc::strong_count(&mailbox.0) < asking;
    assert!(until(&mut app, answered));
    assert_eq!(consent_box(&mut app), TICKED, "another session's answer");

    flip(&mut app);
    assert!(until(&mut app, |_| gateway.asked() == 2), "asked again");
    assert_eq!(consent_box(&mut app), PENDING);
}

/// The player leaves before the answer: the lobby hears it and says it.
#[test]
fn a_consent_refused_after_leaving_is_said_in_the_lobby() {
    let (mut app, gateway) = at_a_gateway("g1");
    finished_sheet(&mut app);
    flip(&mut app);
    phase(&mut app, DuelPhase::Closed);
    gateway.answer("404 X", r#"{"error":"not here"}"#);
    let said = until(&mut app, |app| {
        let state = app.world().resource::<LobbyState>();
        state.lobby.status().contains("not here")
    });
    assert!(said, "the lobby says why");
    let state = app.world().resource::<LobbyState>();
    assert!(state.replays.end_shares("g1"), "and holds it as shared");
}

/// A table taken up again without a session (a client that restarted
/// offline): nothing can be sent, so nothing changes, and the sheet says so.
#[test]
fn a_consent_without_a_session_stays_as_it_is_and_says_so() {
    let (mut app, gateway) = at_a_gateway("g1");
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .resume_offline_table(hosted("g1"));
    finished_sheet(&mut app);
    flip(&mut app);
    assert_eq!(consent_box(&mut app), TICKED);
    let unconfirmed = Phrase::ReplayChangeUnconfirmed.text(Lang::En);
    assert_eq!(consent_note(&mut app), unconfirmed);
    assert_eq!(gateway.asked(), 0);
}

/// A player seated at hosted `game`, whose gateway holds every answer back
/// until it is let go: at the latest when a test ends, failed or not, since
/// the app's own end waits for one.
fn at_a_gateway(game: &str) -> (App, Held) {
    let (base, gateway) = listening_gateway();
    let mut app = headless();
    seated_at(&mut app, hosted(game));
    app.world_mut().resource_mut::<LobbyState>().gateway = base;
    (app, Held(gateway))
}

struct Held(Heard);

impl std::ops::Deref for Held {
    type Target = Fake;

    fn deref(&self) -> &Fake {
        &self.0
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        self.0.let_go();
    }
}

/// What the one consent on the sheet says behind its words.
fn consent_note(app: &mut App) -> String {
    consent_box(app);
    let consent = consents(app)[0];
    let words = children_of(app, consent)[1];
    children_of(app, words)
        .into_iter()
        .filter_map(|e| app.world().get::<TextSpan>(e))
        .map(|span| span.0.trim().to_string())
        .collect()
}

/// Presses the consent, and draws it again for the next press.
fn flip(app: &mut App) {
    redrawn(app);
    press(app, Press::End(EndPress::Share));
    consent_box(app);
}

/// The sheet takes its ways out away in one frame and draws them again in the
/// next, and an answer comes in whichever frame its thread is done. Where the
/// last frame was the one that took them away, this runs the one that has them.
fn redrawn(app: &mut App) {
    if consents(app).is_empty() {
        app.update();
    }
}

/// What the one consent on the sheet draws in its box, once it is redrawn.
fn consent_box(app: &mut App) -> String {
    for _ in 0..3 {
        app.update();
    }
    redrawn(app);
    let found = consents(app);
    assert_eq!(found.len(), 1, "{found:?}");
    box_of(app, found[0])
}

/// Runs frames, for at most ten seconds, until `holds`.
fn until(app: &mut App, mut holds: impl FnMut(&mut App) -> bool) -> bool {
    for _ in 0..500 {
        app.update();
        if holds(app) {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    false
}

/// A box left unticked on another game says nothing of this one: this
/// game's reads ticked, and the first press unticks it and names this game.
#[test]
fn the_consent_is_per_game() {
    let (mut app, _gateway) = at_a_gateway("g2");
    app.world_mut()
        .resource_mut::<LobbyState>()
        .replays
        .end_share = Some(("g1".to_string(), false));
    let (_, _) = finished_sheet(&mut app);
    let found = consents(&mut app);
    assert_eq!(found.len(), 1);
    assert_eq!(box_of(&app, found[0]), TICKED, "g1's choice is not g2's");

    press(&mut app, Press::End(EndPress::Share));
    assert_eq!(
        app.world().resource::<LobbyState>().replays.end_share,
        Some(("g2".to_string(), false)),
        "unticked, and for g2"
    );
}

/// A game that was left unticked is drawn unticked when the sheet is.
#[test]
fn an_unticked_consent_is_drawn_unticked() {
    let mut app = headless();
    seated_at(&mut app, hosted("g1"));
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.replays.end_share = Some(("g1".to_string(), false));
        state.replays.end_held = Some(("g1".to_string(), false));
    }
    let (_, _) = finished_sheet(&mut app);
    let found = consents(&mut app);
    assert_eq!(found.len(), 1);
    assert_eq!(box_of(&app, found[0]), UNTICKED);
}

/// The keys answer the ways and never the consent: Enter takes the lead way,
/// Escape leaves, and neither flips what the box says.
#[test]
fn the_keys_never_flip_the_consent() {
    for (key, rematch) in [(KeyCode::Enter, Some("g1")), (KeyCode::Escape, None)] {
        let mut app = headless();
        seated_at(&mut app, hosted("g1"));
        let (_, _) = finished_sheet(&mut app);
        drained_closes(&mut app);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(key);
        app.update();
        let closes = drained_closes(&mut app);
        assert!(
            closes.iter().any(|c| matches!(c, DuelCommand::Close)),
            "{key:?}: {closes:?}"
        );
        let state = app.world().resource::<LobbyState>();
        assert_eq!(state.lobby.rematch_wanted(), rematch, "{key:?}");
        assert_eq!(state.replays.end_share, None, "{key:?} flipped the consent");
    }
}

/// Offline there is no gateway to tell: the sheet has no consent, though it
/// stands in a sheet like any other.
#[test]
fn an_offline_game_has_no_consent() {
    let mut app = headless();
    seated_at(
        &mut app,
        SeatHandover {
            game_id: "offline".to_string(),
            seat: 0,
            seat_token: String::new(),
            local: true,
        },
    );
    let (sheet, row) = finished_sheet(&mut app);
    assert!(consents(&mut app).is_empty());
    assert_eq!(children_of(&app, sheet), [row]);
    assert_eq!(row_ways(&app, row), [EndPress::Replay, EndPress::Leave]);
}

/// A game only watched has no seat to consent for.
#[test]
fn a_watched_game_has_no_consent() {
    let mut app = headless();
    seated_at(
        &mut app,
        SeatHandover {
            game_id: "g1".to_string(),
            seat: SeatHandover::WATCH,
            seat_token: "session".to_string(),
            local: false,
        },
    );
    let (sheet, row) = finished_sheet(&mut app);
    assert!(consents(&mut app).is_empty());
    assert_eq!(children_of(&app, sheet), [row]);
    assert_eq!(row_ways(&app, row), [EndPress::Leave]);
}

/// The end of a replay is not a game played: its sheet has the replay's ways
/// and no consent.
#[test]
fn the_end_of_a_replay_has_no_consent() {
    let mut app = headless();
    stocked(&mut app);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .watch_replay(baylee_client_core::lobby::ReplayHandover {
            source: baylee_client_core::lobby::ReplayRef::Memory,
            perspective: baylee_client_core::replay::Perspective::Seat(PlayerId::new(0)),
            verify: baylee_client_core::replay::Verify::Stop,
            from_end_screen: true,
            ai_seats: Vec::new(),
        });
    let (sheet, row) = finished_sheet(&mut app);
    assert!(consents(&mut app).is_empty());
    assert_eq!(children_of(&app, sheet), [row]);
    assert_eq!(
        row_ways(&app, row),
        [EndPress::WatchAgain, EndPress::WatchFrom, EndPress::Leave]
    );
}

/// Leaving an active Tower Mode table must NOT send `POST /lobby/depart` (which
/// abandons casual tables/challenges) and must note cleanly that the Tower duel
/// is paused so the player can return from the merchant view.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn leaving_a_tower_duel_does_not_depart_gateway_and_notes_paused_table() {
    let (base, heard) = listening_gateway();
    let run_id = uuid::Uuid::now_v7();
    let game_id = uuid::Uuid::now_v7();
    let mut app = headless();
    stocked(&mut app);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.gateway = base;
        state.echoes.playing = Some((run_id, game_id));
        state.lobby.enter_challenge(SeatHandover {
            game_id: game_id.to_string(),
            seat: 0,
            seat_token: "st".to_string(),
            local: false,
        });
        state.connected = true;
    }
    app.insert_resource(crate::Duel {
        departing: true,
        ..crate::Duel::default()
    });
    phase(&mut app, DuelPhase::Playing);
    phase(&mut app, DuelPhase::Closed);

    assert!(
        waits_for(&heard, "GET /decks"),
        "the lobby refreshed decks so the test gateway witnessed all outgoing requests"
    );
    let told = heard.lines();
    heard.let_go();
    assert!(
        !told.iter().any(|(l, _)| l.contains("/lobby/depart")),
        "leaving a Tower duel must never send POST /lobby/depart: {told:?}"
    );
    let state = app.world().resource::<LobbyState>();
    assert_eq!(
        state.lobby.status(),
        Phrase::LeftTowerTable.text(Lang::En),
        "polite paused-table note replaces casual leave text"
    );
    assert!(state.echoes.opened, "returns to Tower view");
    assert_eq!(state.hub, Hub::Challenges);
}
