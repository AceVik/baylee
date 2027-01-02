//! Administration from the client (`docs/protocol/orders.md` §"Administration
//! from the client" and `docs/protocol/watching.md` §"Watching as an
//! administrator"): who comes in at `/manage`, what they are told and may do,
//! and that nobody notices when they follow a game. Against a stub Central on
//! loopback, which signs what Central signs.

#![allow(clippy::missing_docs_in_private_items)]

use crate::common;
use crate::stub_central;

use baylee_protocol::v1;
use baylee_view::{LogEvent, LogTail, PlayerView, ViewFrame};
use central_crypto::jwt::Act;
use common::{Gateway, Socket, http, json_field};
use futures_util::StreamExt as _;
use serde_json::Value;
use std::io::{Read as _, Write as _};
use std::time::Duration;
use stub_central::{Settings, Stub, linked};
use tokio_tungstenite::tungstenite::Message;

/// Whose administration a test is about; they play too, as key 1.
pub(crate) const ADMIN: u8 = 1;
pub(crate) const PLAYER: u8 = 2;
pub(crate) const SPECTATOR: u8 = 3;
pub(crate) const COLLEAGUE: u8 = 4;

/// A game's id that no game has.
pub(crate) const NO_GAME: &str = "01890000-0000-7000-8000-000000000000";

const CONSOLE_TOKEN: &str = "fixture-console-token-0123456789abcdef";

pub(crate) struct House {
    pub(crate) gw: Gateway,
    pub(crate) stub: Stub,
    _settings: Settings,
}

impl House {
    pub(crate) fn new(label: &str) -> Self {
        Self::with(label, &[])
    }

    /// One whose operator lets its administrators see the hidden cards.
    pub(crate) fn everything(label: &str) -> Self {
        let on = ("BAYLEE_ADMIN_WATCH_EVERYTHING", "on".to_owned());
        Self::with(label, &[on])
    }

    pub(crate) fn with(label: &str, env: &[(&str, String)]) -> Self {
        let stub = Stub::serve(Duration::ZERO);
        for key in [ADMIN, PLAYER, SPECTATOR, COLLEAGUE] {
            stub.knows(key);
        }
        stub.appoint(ADMIN);
        stub.appoint(COLLEAGUE);
        let mut all = vec![("RUST_LOG", "baylee_gateway::audit=info,warn".to_owned())];
        all.extend(env.iter().cloned());
        let (gw, settings) = stub_central::gateway_with(&stub, label, &all);
        Self {
            gw,
            stub,
            _settings: settings,
        }
    }

    /// One with the operator's console, and the console's port.
    pub(crate) fn with_console(label: &str) -> (Self, u16) {
        let dir = tempfile::tempdir().expect("a directory");
        let port = dir.path().join("console.port");
        let house = Self::with(
            label,
            &[
                ("BAYLEE_ADMIN_TOKEN", CONSOLE_TOKEN.to_owned()),
                ("BAYLEE_ADMIN_BIND", "127.0.0.1:0".to_owned()),
                ("BAYLEE_ADMIN_PORT_FILE", port.display().to_string()),
            ],
        );
        let console = std::fs::read_to_string(&port).expect("the console's port");
        (house, console.trim().parse().expect("a port"))
    }

    pub(crate) fn port(&self) -> u16 {
        self.gw.port
    }

    /// The bearer `key` plays with, of the account they may administer with
    /// already: [`linked`] would make the key a new account.
    pub(crate) fn plays(&self, key: u8) -> String {
        let (status, answer) = self.stub.sign_in(self.port(), key);
        assert_eq!(status, 200, "{answer}");
        json_field(&answer, "token").to_owned()
    }

    pub(crate) fn admin(&self) -> String {
        self.stub.sign_in_admin(self.port(), ADMIN, 0)
    }

    pub(crate) fn get(&self, bearer: Option<&str>, path: &str) -> (u16, String) {
        http(self.port(), "GET", path, bearer, "")
    }

    /// A read that must be answered, as JSON.
    pub(crate) fn read(&self, bearer: &str, path: &str) -> Value {
        let (status, body) = self.get(Some(bearer), path);
        assert_eq!(status, 200, "{path}: {body}");
        serde_json::from_str(&body).expect("json")
    }

    /// `POST /manage/games/{game}/watch` with a token of `key` signed `age`
    /// seconds ago.
    pub(crate) fn follow(&self, bearer: &str, game: &str, key: u8, age: i64) -> (u16, String) {
        let token = self.stub.act_token(self.port(), key, age, Act::Watch, game);
        let body = serde_json::json!({ "token": token.as_str() }).to_string();
        let path = format!("/manage/games/{game}/watch");
        http(self.port(), "POST", &path, Some(bearer), &body)
    }

    /// Waits until the engine of the only game here is there, by what the
    /// administrator `bearer` is told of it. For a test that reads every frame
    /// of its seat; the others sit down with [`House::at_table`].
    pub(crate) async fn started(&self, bearer: &str) {
        tokio::time::timeout(common::WAIT_BUDGET, async {
            while self.read(bearer, "/manage/live")["acts"][0]["watch"] == "starting" {
                tokio::time::sleep(common::WAIT_STEP * 3).await;
            }
        })
        .await
        .expect("the engine comes");
    }

    pub(crate) fn end(&self, bearer: &str, game: &str, key: u8, reason: &str) -> (u16, String) {
        let token = self.stub.act_token(self.port(), key, 0, Act::Close, game);
        let body = serde_json::json!({ "token": token.as_str(), "reason": reason }).to_string();
        let path = format!("/manage/games/{game}/close");
        http(self.port(), "POST", &path, Some(bearer), &body)
    }

    /// A deck of `player`'s: its id.
    pub(crate) fn deck(&self, player: &str) -> String {
        let deck = r#"{"name":"d","cards":["40 Forest","20 Swamp"]}"#;
        let (status, body) = http(self.port(), "POST", "/decks", Some(player), deck);
        assert_eq!(status, 200, "create deck: {body}");
        json_field(&body, "deck_id").to_owned()
    }

    /// A token of `key`'s to close `game` with.
    pub(crate) fn close_token(&self, key: u8, game: &str) -> String {
        self.stub
            .act_token(self.port(), key, 0, Act::Close, game)
            .to_string()
    }

    /// A game of `player`'s against the house: its id and the seat's token.
    /// The house plays the same list, as in every format but Commander.
    pub(crate) fn game(&self, player: &str, extra: &str) -> (String, String) {
        self.game_with(player, &self.deck(player), extra)
    }

    /// The same with a Commander deck, against which the house plays its own.
    pub(crate) fn game_of_two_decks(&self, player: &str) -> (String, String) {
        let leader = baylee_cards::pool::rows()
            .iter()
            .find(|c| c.plays() && c.commander && c.identity == "G")
            .map(|c| c.english_name.clone())
            .expect("this pool has a green commander");
        let deck = serde_json::json!({
            "name": "led", "format": "commander", "commanders": [leader],
            "cards": [format!("1 {leader}"), "99 Forest"],
        });
        let (status, body) = http(
            self.port(),
            "POST",
            "/decks",
            Some(player),
            &deck.to_string(),
        );
        assert_eq!(status, 200, "create deck: {body}");
        self.game_with(player, json_field(&body, "deck_id"), "")
    }

    fn game_with(&self, player: &str, deck: &str, extra: &str) -> (String, String) {
        let create = format!("{{\"deck_id\":\"{deck}\",\"mode\":\"ai\"{extra}}}");
        let (status, body) = http(self.port(), "POST", "/lobby/games", Some(player), &create);
        assert_eq!(status, 200, "a game against the house: {body}");
        (
            json_field(&body, "game_id").to_owned(),
            json_field(&body, "seat_token").to_owned(),
        )
    }

    /// The player's socket at a game whose engine has sent the table. The
    /// socket opens while the engine is still starting, and until it is there
    /// nobody may follow the game.
    pub(crate) async fn at_table(&self, game: &str, seat: &str) -> Socket {
        let mut ws = common::dial_seat(self.port(), game, seat).await;
        tokio::time::timeout(common::WAIT_BUDGET, async {
            loop {
                let message = common::next_msg(&mut ws).await;
                if let v1::envelope::Msg::StateDelta(_) = message.expect("the socket stays open") {
                    return;
                }
            }
        })
        .await
        .expect("the player is shown the table");
        ws
    }

    /// The unseen socket of `key`'s administrator at `game`, which asks for what
    /// a spectator sees.
    async fn unseen(&self, bearer: &str, key: u8, game: &str) -> Socket {
        self.unseen_socket(bearer, key, game, baylee_protocol::watch_socket_path)
            .await
    }

    /// Their socket at the address `path` makes of the game and a ticket.
    pub(crate) async fn unseen_socket(
        &self,
        bearer: &str,
        key: u8,
        game: &str,
        path: fn(&str, &str) -> String,
    ) -> Socket {
        let (status, body) = self.follow(bearer, game, key, 0);
        assert_eq!(status, 200, "a ticket: {body}");
        let path = path(game, json_field(&body, "ticket"));
        let url = format!("ws://127.0.0.1:{}{path}", self.port());
        common::dial(&url).await.expect("the unseen socket opens")
    }

    pub(crate) async fn spectator(&self, session: &str, game: &str) -> Socket {
        let asked = format!("{{\"socket\":\"watch\",\"game\":\"{game}\"}}");
        let (status, body) = common::ask_ticket(self.port(), session, &asked);
        assert_eq!(status, 200, "{body}");
        let url = format!(
            "ws://127.0.0.1:{}{}",
            self.port(),
            baylee_protocol::watch_socket_path(game, json_field(&body, "ticket"))
        );
        common::dial(&url).await.expect("the spectator's socket")
    }
}

/// Everything a watcher is sent up to the curtain of one whole table, which
/// must hold no hidden card and no question.
pub(crate) async fn public_table(ws: &mut Socket) -> PlayerView {
    tokio::time::timeout(common::WAIT_BUDGET, async {
        let mut view = None;
        loop {
            match common::next_msg(ws).await.expect("the socket stays open") {
                v1::envelope::Msg::StateDelta(delta) => {
                    view = ViewFrame::whole(&delta.view_frame).or(view);
                }
                v1::envelope::Msg::Curtain(_) => return view.expect("a view first"),
                v1::envelope::Msg::ChoiceRequest(_) => panic!("a watcher was asked"),
                _ => {}
            }
        }
    })
    .await
    .expect("a watcher is shown the table")
}

/// Reads the public stream until the house has kept its opening hand. From
/// there on the game waits for the player alone and says nothing by itself,
/// however slow the machine is.
pub(crate) async fn waits_for_the_player(ws: &mut Socket) {
    let kept = |delta: &v1::StateDelta| {
        let tail: Option<LogTail> = baylee_core::wire::decode(&delta.log).ok();
        tail.is_some_and(|tail| {
            tail.entries
                .iter()
                .any(|entry| matches!(entry.event, LogEvent::Kept { .. }))
        })
    };
    tokio::time::timeout(common::WAIT_BUDGET, async {
        loop {
            let message = common::next_msg(ws).await.expect("the socket stays open");
            if matches!(message, v1::envelope::Msg::StateDelta(ref delta) if kept(delta)) {
                return;
            }
        }
    })
    .await
    .expect("the house keeps its hand");
    drained(ws).await;
}

/// The status the gateway refuses a socket at `url` with, asked once:
/// `common::dial` would ask for half a minute.
async fn refused(url: &str) -> u16 {
    match tokio_tungstenite::connect_async_with_config(url, None, true).await {
        Err(tokio_tungstenite::tungstenite::Error::Http(answer)) => answer.status().as_u16(),
        other => panic!("not refused: {:?}", other.map(|_| "it opened")),
    }
}

/// How the socket ended: the code it closed with, if it said one.
async fn closed(ws: &mut Socket) -> Option<u16> {
    tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            match ws.next().await {
                Some(Ok(Message::Close(frame))) => return frame.map(|f| u16::from(f.code)),
                Some(Err(_)) | None => return None,
                Some(Ok(_)) => {}
            }
        }
    })
    .await
    .expect("the socket closes")
}

/// Reads until nothing has come for a while.
pub(crate) async fn drained(ws: &mut Socket) {
    while let Ok(next) = tokio::time::timeout(Duration::from_millis(700), ws.next()).await {
        assert!(matches!(next, Some(Ok(_))), "the socket closed: {next:?}");
    }
}

/// Whether a data frame comes within `wait`.
async fn hears(ws: &mut Socket, wait: Duration) -> Option<Message> {
    tokio::time::timeout(wait, async {
        loop {
            match ws.next().await {
                Some(Ok(Message::Ping(_) | Message::Pong(_))) => {}
                Some(Ok(message)) => return message,
                other => panic!("the socket closed: {other:?}"),
            }
        }
    })
    .await
    .ok()
}

/// One request as its head and body, with `extra` header lines.
fn raw(port: u16, method: &str, path: &str, extra: &str) -> String {
    let mut stream = std::net::TcpStream::connect(("127.0.0.1", port)).expect("connected");
    write!(
        stream,
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\n{extra}Connection: close\r\n\r\n"
    )
    .expect("written");
    let mut answer = String::new();
    stream.read_to_string(&mut answer).expect("read");
    answer
}

fn status_of(answer: &str) -> u16 {
    answer
        .split_whitespace()
        .nth(1)
        .and_then(|status| status.parse().ok())
        .expect("a status")
}

const READS: [&str; 3] = ["/manage/overview", "/manage/live", "/manage/metrics"];

#[tokio::test(flavor = "multi_thread")]
async fn only_an_administrators_session_opens_the_door() {
    let house = House::with(
        "manage_who",
        &[
            ("BAYLEE_ADMIN_TOKEN", CONSOLE_TOKEN.to_owned()),
            ("BAYLEE_ADMIN_BIND", "127.0.0.1:0".to_owned()),
        ],
    );
    let player = linked(&house.gw, &house.stub, PLAYER);
    let admin = house.admin();
    for path in READS {
        assert_eq!(house.get(None, path).0, 401, "{path} without a session");
    }
    // One route stands for the three from here: one guard is in front of all of
    // them.
    let door = READS[0];
    assert_eq!(house.get(Some(&player), door).0, 401, "a player's session");
    assert_eq!(
        house.get(Some(CONSOLE_TOKEN), door).0,
        401,
        "the console's token belongs to the console"
    );
    for path in ["close", "watch"] {
        let path = format!("/manage/games/none/{path}");
        assert_eq!(
            http(house.port(), "POST", &path, Some(&player), "{}").0,
            401
        );
    }
    for path in READS {
        assert_eq!(house.get(Some(&admin), path).0, 200, "{path}");
    }
    assert_eq!(house.read(&admin, door)["role"], "central");
    // The bearer is good for nothing else, and the console is not here.
    assert_eq!(house.get(Some(&admin), "/me").0, 401);
    assert_eq!(house.get(Some(&admin), "/lobby/games").0, 401);
    assert_eq!(house.get(Some(&admin), "/admin/stats").0, 404);
    assert_eq!(house.get(Some(CONSOLE_TOKEN), "/admin/stats").0, 404);
}

/// The administration's layers are its routes' alone. A path nobody has is
/// the public port's to answer, as it was: `404`, readable for a page, and no
/// wrong try counted against anybody.
#[test]
fn a_path_nobody_has_stays_the_public_port_s_to_answer() {
    let house = House::new("manage_nowhere");
    let admin = house.admin();
    for path in ["/nothing", "/manage", "/manage/nothing", "/admin/stats"] {
        for method in ["GET", "POST", "DELETE"] {
            for bearer in [None, Some("wrong"), Some(admin.as_str())] {
                let (status, body) = http(house.port(), method, path, bearer, "");
                assert_eq!(status, 404, "{method} {path} as {bearer:?}: {body}");
            }
        }
        let answer = raw(house.port(), "GET", path, "Origin: http://127.0.0.1\r\n");
        assert_eq!(status_of(&answer), 404, "{path} for a page");
        assert!(
            answer.to_lowercase().contains("access-control"),
            "{path}: {answer}"
        );
    }
    // Two dozen of those were asked with nothing or a wrong bearer: the door
    // took none of them for a try at it.
    assert_eq!(house.get(Some(&admin), READS[0]).0, 200);
}

/// No page may drive this door, and none is told it could.
#[test]
fn a_browser_is_refused_before_its_bearer_is_read() {
    let house = House::new("manage_browser");
    let admin = house.admin();
    let bearer = format!("Authorization: Bearer {admin}\r\n");
    for mark in [
        "Origin: http://127.0.0.1\r\n",
        "Sec-Fetch-Site: same-origin\r\n",
        "Sec-Fetch-Mode: cors\r\n",
        "Sec-Fetch-Dest: empty\r\n",
    ] {
        let answer = raw(house.port(), "GET", READS[0], &format!("{bearer}{mark}"));
        assert_eq!(status_of(&answer), 403, "{mark}");
    }
    let preflight = raw(
        house.port(),
        "OPTIONS",
        READS[0],
        "Origin: http://evil.example\r\n",
    );
    assert_ne!(status_of(&preflight), 204);
    let good = raw(house.port(), "GET", READS[0], &bearer);
    assert_eq!(status_of(&good), 200);
    for answer in [&preflight, &good] {
        let head = answer.to_lowercase();
        let head = head.split("\r\n\r\n").next().unwrap();
        assert!(!head.contains("access-control"), "{head}");
        assert!(head.contains("cache-control: no-store"), "{head}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_right_that_ended_opens_nothing() {
    let house = House::new("manage_ended");
    let (port, door) = (house.port(), READS[0]);
    // Another gateway's administrator: Central signed it for that one.
    let foreign = house.stub.admin_token(port + 1, ADMIN, 0);
    let body = serde_json::json!({ "token": foreign.as_str() }).to_string();
    assert_eq!(
        http(port, "POST", "/auth/central/admin", None, &body).0,
        401
    );
    // A player's token opens no administrator's session.
    let admission = house.stub.token(port, ADMIN);
    let body = serde_json::json!({ "token": admission.as_str() }).to_string();
    assert_eq!(
        http(port, "POST", "/auth/central/admin", None, &body).0,
        401
    );

    // Central last looked at this one sixteen minutes ago. The session is
    // good for an hour; the door asks for more.
    let old = house.stub.sign_in_admin(port, ADMIN, 16 * 60);
    assert_eq!(house.get(Some(&old), door).0, 401, "a right gone stale");
    // Showing the same old token again proves nothing new, a new one does.
    let renew = |age| {
        let token = house.stub.admin_token(port, ADMIN, age);
        let body = serde_json::json!({ "token": token.as_str() }).to_string();
        let (status, answer) = http(port, "POST", "/auth/central/refresh", None, &body);
        assert_eq!(status, 200, "{answer}");
        json_field(&answer, "token").to_owned()
    };
    let stale = renew(16 * 60);
    assert_eq!(house.get(Some(&stale), door).0, 401);
    let fresh = renew(0);
    assert_eq!(house.get(Some(&fresh), door).0, 200);

    // Taken off the list: Central ends the session, and everything goes.
    house.stub.revoke(Stub::administers(ADMIN));
    house.stub.push(port);
    assert_eq!(house.get(Some(&fresh), door).0, 401, "a removed member");
    let token = house.stub.admin_token(port, ADMIN, 0);
    let body = serde_json::json!({ "token": token.as_str() }).to_string();
    for path in ["/auth/central/admin", "/auth/central/refresh"] {
        assert_eq!(http(port, "POST", path, None, &body).0, 401, "{path}");
    }
}

#[test]
fn junk_shuts_out_junk_and_a_session_has_a_budget() {
    let house = House::with(
        "manage_limits",
        &[("BAYLEE_TRUSTED_PROXIES", "127.0.0.1".into())],
    );
    let admin = house.admin();
    let ask = |from: &str, bearer: &str| {
        let head = format!("X-Forwarded-For: {from}\r\nAuthorization: Bearer {bearer}\r\n");
        raw(house.port(), "GET", READS[2], &head)
    };
    for _ in 0..10 {
        assert_eq!(status_of(&ask("203.0.113.9", "wrong")), 401);
    }
    let shut = ask("203.0.113.9", "wrong");
    assert_eq!(status_of(&shut), 429);
    assert!(shut.to_lowercase().contains("retry-after: 300"));
    // An administrator behind the same address is not shut out with them.
    assert_eq!(status_of(&ask("203.0.113.9", &admin)), 200);

    // Only a bearer nobody here has counts: not a request without one, and not
    // an administrator's page that asks on after Central's word grew old.
    let shared = "203.0.113.10";
    let stale = house.stub.sign_in_admin(house.port(), COLLEAGUE, 16 * 60);
    for _ in 0..12 {
        let bare = format!("X-Forwarded-For: {shared}\r\n");
        let bare = raw(house.port(), "GET", READS[2], &bare);
        assert_eq!(status_of(&bare), 401);
        assert_eq!(status_of(&ask(shared, &stale)), 401);
    }
    assert_eq!(status_of(&ask(shared, "wrong")), 401, "the first of ten");

    let mut answered = 1;
    let refused = loop {
        let answer = ask("198.51.100.7", &admin);
        match status_of(&answer) {
            200 => answered += 1,
            status => break status,
        }
        assert!(answered <= 240, "a session has a budget");
    };
    assert_eq!((answered, refused), (240, 429));
}

#[tokio::test(flavor = "multi_thread")]
async fn ending_a_game_takes_centrals_word_of_this_moment() {
    let house = House::new("manage_close");
    let port = house.port();
    let _agent = common::attach_agent(&house.gw).await;
    let player = linked(&house.gw, &house.stub, PLAYER);
    let (game, seat) = house.game(&player, "");
    let mut seat = common::dial_seat(port, &game, &seat).await;
    let admin = house.admin();
    let path = format!("/manage/games/{game}/close");
    let send = |token: &str, reason: &str| {
        let body = serde_json::json!({ "token": token, "reason": reason }).to_string();
        http(port, "POST", &path, Some(&admin), &body).0
    };
    let token = |key, age| house.stub.act_token(port, key, age, Act::Close, &game);

    let bare = http(port, "POST", &path, Some(&admin), r#"{"reason":"x"}"#).0;
    assert_eq!(bare, 400, "no token");
    assert_eq!(send(&token(ADMIN, 0), "  "), 400, "no reason");
    assert_eq!(send(&token(ADMIN, 0), &"x".repeat(201)), 400);
    assert_eq!(send(&token(ADMIN, 40), "x"), 403, "a token of a while ago");
    assert_eq!(send(&token(COLLEAGUE, 0), "x"), 403, "somebody else's");
    assert_eq!(send(&house.stub.token(port, ADMIN), "x"), 403, "a player's");
    assert_eq!(send("not.a.token", "x"), 403);
    assert_eq!(house.end(&admin, NO_GAME, ADMIN, "x").0, 404);
    assert_eq!(send(&token(ADMIN, 0), "maintenance"), 202);

    // The players are told why.
    let told = tokio::time::timeout(common::WAIT_BUDGET, async {
        let mut said = false;
        while let Some(message) = seat.next().await {
            let Ok(message) = message else { break };
            said |= message
                .into_data()
                .windows(11)
                .any(|window| window == b"maintenance");
            if said {
                break;
            }
        }
        said
    })
    .await;
    assert_eq!(told, Ok(true), "the reason reaches the table");
    let line = tokio::time::timeout(common::WAIT_BUDGET, async {
        loop {
            let logs = house.gw.logs();
            if let Some(line) = logs.lines().find(|line| line.contains("game.close")) {
                break line.to_owned();
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    })
    .await
    .expect("an audit line");
    let account = house.stub.account(ADMIN).to_string();
    assert!(line.contains(&account), "who ended it: {line}");
    assert!(line.contains(&game), "which game: {line}");
}

/// One token, one act, one game: a token of Central's follows the game it was
/// signed for or ends it, once, and one that signs in or carries a session on
/// does neither.
#[tokio::test(flavor = "multi_thread")]
async fn a_token_is_good_for_one_act_on_one_game() {
    let house = House::new("manage_once");
    let port = house.port();
    let _agent = common::attach_agent(&house.gw).await;
    let player = linked(&house.gw, &house.stub, PLAYER);
    let (game, seat) = house.game(&player, "");
    let _seat = house.at_table(&game, &seat).await;
    let admin = house.admin();
    let show = |path: &str, bearer: Option<&str>, token: &str, reason: Option<&str>| {
        let mut body = serde_json::json!({ "token": token });
        if let Some(reason) = reason {
            body["reason"] = reason.into();
        }
        http(port, "POST", path, bearer, &body.to_string()).0
    };
    let (watch, close) = (
        format!("/manage/games/{game}/watch"),
        format!("/manage/games/{game}/close"),
    );
    let follow = |token: &str| show(&watch, Some(&admin), token, None);
    let end = |token: &str| show(&close, Some(&admin), token, Some("over"));
    let token = |act, game: &str| house.stub.act_token(port, ADMIN, 0, act, game);

    let to_follow = token(Act::Watch, &game);
    assert_eq!(end(&to_follow), 403, "a token to follow with ends nothing");
    assert_eq!(follow(&to_follow), 200);
    assert_eq!(follow(&to_follow), 403, "nor does it follow twice");
    let to_end = token(Act::Close, &game);
    assert_eq!(follow(&to_end), 403, "one to end it with follows nothing");
    let elsewhere = "it is for another game";
    assert_eq!(follow(&token(Act::Watch, NO_GAME)), 403, "{elsewhere}");
    assert_eq!(end(&token(Act::Close, NO_GAME)), 403, "{elsewhere}");
    let nowhere = "/manage/games/nowhere/close";
    assert_eq!(show(nowhere, Some(&admin), &to_end, Some("over")), 404);
    // The word that opens a session or carries it on is none for an act, and
    // the other way about.
    let whole = house.stub.admin_token(port, ADMIN, 0);
    assert_eq!(end(&whole), 403, "it names no act");
    for path in ["/auth/central/admin", "/auth/central/refresh"] {
        assert_eq!(show(path, None, &to_end, None), 401, "{path}");
    }
    assert_eq!(end(&to_end), 202, "one of its own ends the game");
}

#[tokio::test(flavor = "multi_thread")]
async fn whoever_sits_at_the_table_neither_follows_nor_ends_it() {
    let house = House::new("manage_seated");
    let _agent = common::attach_agent(&house.gw).await;
    let playing = linked(&house.gw, &house.stub, ADMIN);
    let (game, seat) = house.game(&playing, "");
    let _seat = house.at_table(&game, &seat).await;
    let admin = house.admin();
    let live = house.read(&admin, "/manage/live");
    assert_eq!(live["acts"][0]["id"], game);
    assert_eq!(live["acts"][0]["watch"], "seated");
    assert_eq!(live["acts"][0]["close"], "seated");
    assert_eq!(house.follow(&admin, &game, ADMIN, 0).0, 409);
    assert_eq!(house.end(&admin, &game, ADMIN, "mine").0, 409);
    // A colleague who does not play can.
    let other = house.stub.sign_in_admin(house.port(), COLLEAGUE, 0);
    let live = house.read(&other, "/manage/live");
    assert_eq!(live["acts"][0]["watch"], Value::Null);
    assert_eq!(live["acts"][0]["close"], Value::Null);
    assert_eq!(house.end(&other, &game, COLLEAGUE, "theirs").0, 202);
}

/// Whoever may follow a game reads what its seats wear, as they do themselves,
/// and nobody else does with an administrator's session.
#[tokio::test(flavor = "multi_thread")]
async fn a_followed_table_is_dressed_as_its_players_see_it() {
    let images = std::env::temp_dir().join(format!("baylee-looks-{}", std::process::id()));
    let kept = images.to_string_lossy().into_owned();
    let house = House::with("manage_looks", &[("BAYLEE_DECK_IMAGE_PATH", kept)]);
    let _agent = common::attach_agent(&house.gw).await;
    let port = house.port();
    let player = linked(&house.gw, &house.stub, PLAYER);
    let mut picture = std::io::Cursor::new(Vec::new());
    image::RgbImage::from_pixel(630, 880, image::Rgb([40, 90, 60]))
        .write_to(&mut picture, image::ImageFormat::Jpeg)
        .expect("a jpeg");
    let (status, body) = common::http_bytes(
        port,
        "POST",
        "/images?kind=sleeve",
        Some(&player),
        "image/jpeg",
        &picture.into_inner(),
    );
    let body = String::from_utf8_lossy(&body).to_string();
    assert_eq!(status, 200, "{body}");
    let sleeve = json_field(&body, "id").to_owned();
    let deck = format!(r#"{{"name":"d","cards":["40 Forest","20 Swamp"],"sleeve":"{sleeve}"}}"#);
    let (status, body) = http(port, "POST", "/decks", Some(&player), &deck);
    assert_eq!(status, 200, "{body}");
    let deck = json_field(&body, "deck_id").to_owned();
    let create = format!(r#"{{"deck_id":"{deck}","mode":"ai"}}"#);
    let (status, body) = http(port, "POST", "/lobby/games", Some(&player), &create);
    assert_eq!(status, 200, "{body}");
    let game = json_field(&body, "game_id").to_owned();
    let seat = json_field(&body, "seat_token").to_owned();
    let _seat = house.at_table(&game, &seat).await;

    let looks = format!("/manage/games/{game}/looks");
    let art = format!("/manage/games/{game}/look-art");
    let page = r#"{"seat":0,"kind":"sleeve","offset":0}"#;
    let (status, own) = house.get(Some(&seat), &format!("/games/{game}/cosmetics"));
    assert_eq!(status, 200, "{own}");
    let admin = house.admin();
    let seen = house.read(&admin, &looks);
    assert_eq!(seen, serde_json::from_str::<Value>(&own).expect("json"));
    assert_eq!(seen["0"]["sleeve"], sleeve);
    // No event picture is worn here, and there is none to read.
    assert_eq!(http(port, "POST", &art, Some(&admin), page).0, 403);

    for bearer in [None, Some(player.as_str()), Some(seat.as_str())] {
        let (status, body) = house.get(bearer, &looks);
        assert!(matches!(status, 401 | 403), "{status}: {body}");
        let (status, body) = http(port, "POST", &art, bearer, page);
        assert!(matches!(status, 401 | 403), "{status}: {body}");
    }
    let nobodys = "/manage/games/01890000-0000-7000-8000-000000000000/looks";
    assert_eq!(house.get(Some(&admin), nobodys).0, 404);

    // Not of a game they play in, which they do not follow either; a colleague may.
    let (own, seat) = house.game(&house.plays(ADMIN), "");
    let _own = house.at_table(&own, &seat).await;
    let looks = format!("/manage/games/{own}/looks");
    let colleague = house.stub.sign_in_admin(port, COLLEAGUE, 0);
    assert_eq!(house.get(Some(&colleague), &looks).0, 200);
    assert_eq!(house.get(Some(&admin), &looks).0, 404);
    drop(house);
    let _ = std::fs::remove_dir_all(images);
}

/// `body` without the seconds the game has run, the one thing in it that moves
/// by itself.
fn without_the_clock(body: &str) -> String {
    let clock = "\"running_secs\":";
    let mut parts = body.split(clock);
    let mut still = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        still += clock;
        still += part.trim_start_matches(|digit: char| digit.is_ascii_digit());
    }
    still
}

/// What anybody else can ask this gateway about the table and the people here.
fn told(house: &House, player: &str, admin: &str, game: &str) -> Vec<String> {
    let mut answers: Vec<String> = [
        "/lobby/games",
        "/lobby/games?all=true",
        "/lobby/stats",
        "/lobby/seats",
    ]
    .iter()
    .map(|path| {
        let (status, body) = house.get(Some(player), path);
        format!("{path} {status} {}", without_the_clock(&body))
    })
    .collect();
    // An administrator's own list: whom presence and the friends' list hold.
    let live = house.read(admin, "/manage/live");
    answers.push(live["players"].to_string());
    let table = live["tables"]
        .as_array()
        .unwrap()
        .iter()
        .find(|table| table["id"] == game)
        .expect("the table");
    answers.push(table["spectators"].to_string());
    answers
}

/// The next message of the public stream on an administrator's socket. What is
/// theirs alone comes beside it, and `hidden` counts those.
async fn hears_in_public(ws: &mut Socket, wait: Duration, hidden: &mut usize) -> Option<Message> {
    loop {
        match hears(ws, wait).await {
            Some(Message::Binary(bytes)) if baylee_protocol::is_administrator_table(&bytes) => {
                *hidden += 1;
            }
            heard => return heard,
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn nobody_notices_an_administrator_who_follows_a_game() {
    let path = baylee_protocol::watch_socket_path;
    Box::pin(unnoticed("manage_unseen", path)).await;
}

/// Neither do they notice one who is shown every hand: no byte of it reaches
/// them, no message more, and the log has no line of it.
#[tokio::test(flavor = "multi_thread")]
async fn nobody_notices_an_administrator_who_sees_everything() {
    let path = baylee_protocol::administrator_socket_path;
    let hidden = Box::pin(unnoticed("manage_everything", path)).await;
    assert!(hidden > 0, "they were shown the hidden cards");
}

/// An administrator follows a game at the address `path`, and everybody else is
/// told what they would be told without them. How many frames of hidden cards
/// came beside the public stream.
async fn unnoticed(label: &str, path: fn(&str, &str) -> String) -> usize {
    let mut hidden = 0;
    let house = House::everything(label);
    let port = house.port();
    let _agent = common::attach_agent(&house.gw).await;
    let player = linked(&house.gw, &house.stub, PLAYER);
    let (game, seat) = house.game(&player, "");
    let mut seat = common::dial_seat(port, &game, &seat).await;
    let friend = linked(&house.gw, &house.stub, SPECTATOR);
    let mut public = house.spectator(&friend, &game).await;
    waits_for_the_player(&mut public).await;
    drained(&mut seat).await;
    let admin = house.admin();
    let before = told(&house, &player, &admin, &game);
    let lines = house.gw.logs().lines().count();

    let mut unseen = house.unseen_socket(&admin, ADMIN, &game, path).await;
    let view = public_table(&mut unseen).await;
    // What a spectator may see: a hand is a number, a library is a number.
    let sat = view.seats.first().expect("the first seat");
    assert_eq!(sat.hand_count, 7);
    assert!(view.hand.is_empty(), "no hand reaches a watcher");

    let quiet = Duration::from_millis(1500);
    assert_eq!(hears(&mut seat, quiet).await, None, "the seat hears of it");
    assert_eq!(
        hears(&mut public, quiet).await,
        None,
        "the spectator hears of it"
    );
    assert_eq!(told(&house, &player, &admin, &game), before);

    // From here both watchers get the same bytes.
    drop(unseen);
    let mut unseen = house.unseen_socket(&admin, ADMIN, &game, path).await;
    public_table(&mut unseen).await;
    let more = hears_in_public(&mut unseen, quiet, &mut hidden).await;
    assert_eq!(more, None, "the table is whole");
    common::send(
        &mut seat,
        &v1::Envelope {
            msg: Some(v1::envelope::Msg::SeatReady(v1::SeatReady {})),
        },
    )
    .await;
    let wait = Duration::from_secs(3);
    let (to_public, to_unseen) = (
        hears(&mut public, wait).await,
        hears_in_public(&mut unseen, wait, &mut hidden).await,
    );
    assert_eq!(to_public, to_unseen, "one stream for both");
    assert_eq!(house.gw.logs().lines().count(), lines, "no line in the log");

    // Whoever comes while only the unseen one is there finds a table that
    // begins with them: the opening payload first, and they are the only one.
    drop(public);
    drained(&mut unseen).await;
    let mut public = house.spectator(&friend, &game).await;
    let first = tokio::time::timeout(common::WAIT_BUDGET, common::next_msg(&mut public)).await;
    assert!(
        matches!(first, Ok(Some(v1::envelope::Msg::GameStatic(_)))),
        "{first:?}"
    );
    let arrived = public_table(&mut public).await;
    assert_eq!(arrived, public_table(&mut unseen).await, "one table");

    drop(unseen);
    drained(&mut seat).await;
    drained(&mut public).await;
    assert_eq!(told(&house, &player, &admin, &game), before);
    hidden
}

#[tokio::test(flavor = "multi_thread")]
async fn following_is_bounded_and_ends_with_the_right() {
    let house = House::new("manage_follow");
    let port = house.port();
    let _agent = common::attach_agent(&house.gw).await;
    let player = linked(&house.gw, &house.stub, PLAYER);
    // A table closed to spectators: an administrator may still look.
    let (game, seat) = house.game(&player, ",\"allow_spectators\":false");
    let _seat = house.at_table(&game, &seat).await;
    let admin = house.admin();
    let colleague = house.stub.sign_in_admin(port, COLLEAGUE, 0);

    assert_eq!(house.follow(&admin, NO_GAME, ADMIN, 0).0, 404);
    assert_eq!(
        house.follow(&admin, &game, ADMIN, 40).0,
        403,
        "an old token"
    );
    assert_eq!(house.follow(&admin, &game, COLLEAGUE, 0).0, 403);
    // The ordinary door still refuses a player.
    let asked = format!("{{\"socket\":\"watch\",\"game\":\"{game}\"}}");
    assert_eq!(common::ask_ticket(port, &player, &asked).0, 404);

    let mut mine = house.unseen(&admin, ADMIN, &game).await;
    public_table(&mut mine).await;
    let mut theirs = house.unseen(&colleague, COLLEAGUE, &game).await;
    public_table(&mut theirs).await;
    assert_eq!(
        house.follow(&admin, &game, ADMIN, 0).0,
        429,
        "two for a game"
    );
    // A ticket is for one game and one use.
    drop(theirs);
    let (status, body) = tokio::time::timeout(common::WAIT_BUDGET, async {
        loop {
            let answer = house.follow(&colleague, &game, COLLEAGUE, 0);
            if answer.0 != 429 {
                break answer;
            }
            tokio::time::sleep(Duration::from_millis(1000)).await;
        }
    })
    .await
    .expect("a place comes free");
    assert_eq!(status, 200, "{body}");
    let ticket = json_field(&body, "ticket");
    let other = format!(
        "ws://127.0.0.1:{port}{}",
        baylee_protocol::watch_socket_path("another", ticket)
    );
    assert_eq!(refused(&other).await, 401, "for another game");
    let same = format!(
        "ws://127.0.0.1:{port}{}",
        baylee_protocol::watch_socket_path(&game, ticket)
    );
    assert_eq!(refused(&same).await, 401, "spent");

    // A ticket bought before the right ended opens nothing after it.
    let (_, body) = house.follow(&admin, &game, ADMIN, 0);
    let bought = format!(
        "ws://127.0.0.1:{port}{}",
        baylee_protocol::watch_socket_path(&game, json_field(&body, "ticket"))
    );
    house.stub.revoke(Stub::administers(ADMIN));
    house.stub.push(port);
    assert_eq!(
        closed(&mut mine).await,
        Some(baylee_protocol::refusal::REFUSAL_CLOSE),
        "the socket ends with the right"
    );
    assert_eq!(
        refused(&bought).await,
        401,
        "bought under a right that is over"
    );
}

/// Nothing an unseen watcher sends is read, and all of it counts, as a
/// spectator's does.
#[tokio::test(flavor = "multi_thread")]
async fn frames_of_an_unseen_watcher_count() {
    let house = House::new("manage_frames");
    let _agent = common::attach_agent(&house.gw).await;
    let player = linked(&house.gw, &house.stub, PLAYER);
    let (game, seat) = house.game(&player, "");
    let _seat = house.at_table(&game, &seat).await;
    let admin = house.admin();
    let mut unseen = house.unseen(&admin, ADMIN, &game).await;
    crate::e2e_frames::counted(&mut unseen, "unseen").await;
}

/// An operator may switch following a game off, and the rest of the door stays
/// open.
#[tokio::test(flavor = "multi_thread")]
async fn nobody_follows_a_game_where_it_is_switched_off() {
    let house = House::with("manage_off", &[("BAYLEE_ADMIN_WATCH", "off".to_owned())]);
    let _agent = common::attach_agent(&house.gw).await;
    let player = linked(&house.gw, &house.stub, PLAYER);
    let (game, seat) = house.game(&player, "");
    let _seat = house.at_table(&game, &seat).await;
    let admin = house.admin();
    let live = house.read(&admin, "/manage/live");
    assert_eq!(live["acts"][0]["watch"], "switched_off");
    assert_eq!(live["acts"][0]["close"], Value::Null);
    let (status, body) = house.follow(&admin, &game, ADMIN, 0);
    assert_eq!(status, 409, "{body}");
    assert!(!body.contains("ticket"), "{body}");
    let looks = format!("/manage/games/{game}/looks");
    assert_eq!(house.get(Some(&admin), &looks).0, 404);
    assert_eq!(house.end(&admin, &game, ADMIN, "over").0, 202);
}

#[test]
fn the_reads_say_since_when_and_only_what_is_new() {
    let house = House::new("manage_reads");
    let admin = house.admin();
    // The first sample is taken as the gateway starts and asks the database
    // for its size: a read can be there before it, and `now` is null then.
    let since = std::time::Instant::now();
    let mut metrics = house.read(&admin, "/manage/metrics");
    while metrics["now"].is_null() && since.elapsed() < Duration::from_secs(30) {
        std::thread::sleep(Duration::from_millis(50));
        metrics = house.read(&admin, "/manage/metrics");
    }
    assert!(metrics["now"].is_object(), "{metrics}");
    let later = house.read(&admin, "/manage/metrics?since=99999999999");
    assert_eq!(later["history"]["at"], serde_json::json!([]), "{later}");
    let long = format!("/manage/metrics?game={}", "x".repeat(65));
    assert_eq!(house.get(Some(&admin), &long).0, 400);
    let overview = house.read(&admin, "/manage/overview");
    assert!(overview["stats"]["games"].is_object(), "{overview}");
}

/// A ranked match between [`PLAYER`] and [`SPECTATOR`] that is being played:
/// their sessions, the game, and what keeps it going.
pub(crate) async fn ranked(
    house: &House,
) -> (
    [String; 2],
    String,
    (tokio::task::JoinHandle<()>, Vec<Socket>),
) {
    let port = house.port();
    let home = [PLAYER, SPECTATOR].map(|key| linked(&house.gw, &house.stub, key));
    let agent = common::ranked::provision(&house.gw).await;
    tokio::time::timeout(Duration::from_secs(40), async {
        while house.stub.ranked_capacity() == 0 {
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    })
    .await
    .expect("room for a match");
    let cards = ["60 Forest".to_owned()];
    let deck = baylee_cards::ranked::registration("standard", &cards, &[], &[]).unwrap();
    let id = house
        .stub
        .reserve_ranked([PLAYER, SPECTATOR], [deck.digest; 2]);
    let bearers = [PLAYER, SPECTATOR].map(|key| house.stub.game_bearer(port, key, id));
    let body = serde_json::json!({
        "format": "standard", "cards": cards, "sideboard": [], "commanders": []
    })
    .to_string();
    let path = format!("/ranked/{id}/play");
    let claim = |seat: usize| http(port, "POST", &path, Some(&bearers[seat]), &body);
    assert_eq!(claim(0).0, 202);
    let (status, second) = claim(1);
    assert_eq!(status, 200, "{second}");
    let (status, first) = claim(0);
    assert_eq!(status, 200, "{first}");
    let game = json_field(&first, "game_id").to_owned();
    let mut seats = Vec::new();
    for answer in [&first, &second] {
        let mut seat = common::dial_seat(port, &game, json_field(answer, "seat_token")).await;
        assert!(
            common::next_msg(&mut seat).await.is_some(),
            "the seat is there"
        );
        seats.push(seat);
    }
    (home, game, (agent, seats))
}

/// A ranked match that is ended has no result: Central hears that it is void,
/// and moves nobody's rating.
#[tokio::test(flavor = "multi_thread")]
async fn a_ranked_match_that_is_ended_is_void() {
    let house = House::new("manage_ranked");
    let port = house.port();
    let (home, game, _here) = ranked(&house).await;

    let admin = house.admin();
    let live = house.read(&admin, "/manage/live");
    assert_eq!(live["tables"][0]["kind"], "ranked", "{live}");
    assert_eq!(live["acts"][0]["close"], Value::Null, "{live}");
    // The players have pseudonyms here. Central knows them, and names the match
    // to whoever is none of them: a word that does not is not enough.
    let (this, another) = (uuid::Uuid::parse_str(&game).unwrap(), uuid::Uuid::now_v7());
    for (act, path) in [(Act::Watch, "watch"), (Act::Close, "close")] {
        for named in [None, Some(another)] {
            let token = house
                .stub
                .act_token_naming(port, ADMIN, 0, act, this, named);
            let mut body = serde_json::json!({ "token": token.as_str() });
            if matches!(act, Act::Close) {
                body["reason"] = "mine".into();
            }
            let path = format!("/manage/games/{game}/{path}");
            let (status, answer) = http(port, "POST", &path, Some(&admin), &body.to_string());
            assert_eq!(status, 403, "{path}, {named:?}: {answer}");
        }
    }
    assert_eq!(house.follow(&admin, &game, ADMIN, 0).0, 200);
    assert_eq!(house.end(&admin, &game, ADMIN, "a fault").0, 202);
    let told = tokio::time::timeout(Duration::from_secs(40), async {
        loop {
            // A match is given back a minute and a half after its game was last
            // seen running, which a test need not wait for.
            house
                .gw
                .sql("UPDATE ranked_run SET seen_at = clock_timestamp() - interval '91 seconds'");
            if let Some(results) = house.stub.ranked_voided() {
                return results;
            }
            tokio::time::sleep(Duration::from_millis(300)).await;
        }
    })
    .await;
    assert_eq!(told, Ok(0), "given back, and no result was reported");
    for player in &home {
        assert_eq!(house.get(Some(player), "/me").0, 200, "and both go on");
    }
}

/// Bans `account` from the console at `port`, and what that answers.
pub(crate) fn console_ban(port: u16, account: &str) -> String {
    let body = r#"{"reason":"a test"}"#;
    let mut stream = std::net::TcpStream::connect(("127.0.0.1", port)).expect("connected");
    write!(
        stream,
        "PUT /admin/accounts/{account}/ban HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nAuthorization: Bearer {CONSOLE_TOKEN}\r\nX-Baylee-Admin: tester\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
    .expect("written");
    let mut answer = String::new();
    stream.read_to_string(&mut answer).expect("read");
    answer
}

/// A gateway's own ban ends the administration there, whatever Central says.
#[tokio::test(flavor = "multi_thread")]
async fn an_administrator_banned_here_administers_nothing_more() {
    let (house, console) = House::with_console("manage_banned");
    let port = house.port();
    let _agent = common::attach_agent(&house.gw).await;
    let player = linked(&house.gw, &house.stub, PLAYER);
    let (game, seat) = house.game(&player, "");
    let _seat = house.at_table(&game, &seat).await;
    let playing = linked(&house.gw, &house.stub, ADMIN);
    let (_, me) = house.get(Some(&playing), "/me");
    let account = json_field(&me, "id").to_owned();
    let admin = house.admin();
    let mut unseen = house.unseen(&admin, ADMIN, &game).await;
    public_table(&mut unseen).await;

    let answer = console_ban(console, &account);
    assert_eq!(status_of(&answer) / 100, 2, "{answer}");
    for path in READS {
        assert_eq!(house.get(Some(&admin), path).0, 401, "{path}");
    }
    assert_eq!(house.end(&admin, &game, ADMIN, "x").0, 401);
    closed(&mut unseen).await;
    let token = house.stub.admin_token(port, ADMIN, 0);
    let body = serde_json::json!({ "token": token.as_str() }).to_string();
    let (status, _) = http(port, "POST", "/auth/central/admin", None, &body);
    assert_ne!(status, 200, "nor does a new sign-in");
}
