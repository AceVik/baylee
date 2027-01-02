//! The administration's pages and orders from the client
//! (`docs/protocol/orders.md` §"More of the administration from the
//! client"): who gets in, that every answer is the one the client's readers
//! and their made-up answers say, and what each order does. Asked with the
//! client's own questions and orders (`baylee_client_core::manage`), against
//! a stub Central on loopback.

use crate::common::{self, http, json_field};
use crate::e2e_manage::{ADMIN, COLLEAGUE, House, NO_GAME, PLAYER, SPECTATOR};
use crate::e2e_rematch::{concede, opening};
use crate::stub_central::{Says, linked};
use baylee_client_core::manage::ai_results::{AiKind, AiResults};
use baylee_client_core::manage::asks::{Order, Question, Sought};
use baylee_client_core::manage::balance::Balance;
use baylee_client_core::manage::card_use::{CardList, CardUse};
use baylee_client_core::manage::connections::Connections;
use baylee_client_core::manage::database::Database;
use baylee_client_core::manage::games::{End, GameDecks, GamePage, Played, Sitter};
use baylee_client_core::manage::log::Level;
use baylee_client_core::manage::machine::Machine;
use baylee_client_core::manage::modes::Modes;
use baylee_client_core::manage::notices::{Announcements, Weight};
use baylee_client_core::manage::play_times::People;
use baylee_client_core::manage::players::{Decks, Person, PlayerPage};
use baylee_client_core::manage::server::Server;
use baylee_client_core::manage::statistics::Statistics;
use baylee_client_core::manage::tables::Tables;
use baylee_client_core::manage::wanted_cards::{DeckSum, WantedCards};
use baylee_client_core::manage::{cards, made_up};
use central_api::wire::GatewayOrder;
use central_crypto::jwt::OrderClaim;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::time::Duration;

/// A `CardIndex` the pool has.
const CARD: u32 = 1;

/// What Central signs when it is asked for `order`: the same words.
pub(crate) fn claim(order: &GatewayOrder) -> OrderClaim {
    serde_json::from_value(json!(order)).expect("Central's two lists are one")
}

/// What it signs for the page's `order`.
pub(crate) fn signed(order: &Order) -> OrderClaim {
    claim(&order.token().expect("an order Central can sign"))
}

/// Every reading question, about things there are none of.
fn questions() -> Vec<Question> {
    vec![
        Question::Statistics { days: 30 },
        Question::Games(Sought::default()),
        Question::Players {
            text: String::new(),
            offset: 0,
        },
        Question::Player { id: NO_GAME.into() },
        Question::PlayerDecks { id: NO_GAME.into() },
        Question::GameDecks {
            game: NO_GAME.into(),
        },
        Question::Cards { text: "sol".into() },
        Question::Blocks { offset: 0 },
        Question::Sets,
        Question::Set { code: "arn".into() },
        Question::WantedCards { offset: 0 },
        Question::Announcements,
        Question::Tables,
        Question::Server { hours: 24 },
        Question::Machine,
        Question::Database,
        Question::Today { since: Some(1) },
        Question::Errors { days: 7 },
        Question::Log {
            level: Level::Info,
            text: String::new(),
            before: None,
        },
        Question::Settings,
        Question::Orders { before: None },
    ]
    .into_iter()
    .chain(sums(30))
    .collect()
}

/// The sums the background adds up, over `days`.
fn sums(days: u16) -> [Question; 6] {
    [
        Question::CardUse {
            days,
            list: CardList::Played,
            coverage: None,
            offset: 0,
        },
        Question::Balance {
            days,
            people_only: false,
        },
        Question::People { days },
        Question::Connections { days },
        Question::AiResults { days },
        Question::Modes { days },
    ]
}

/// Every order, about things there are none of.
fn orders() -> Vec<Order> {
    let id = || NO_GAME.to_owned();
    vec![
        ban(&id(), "x"),
        Order::LiftBan { account: id() },
        block(CARD),
        Order::LiftBlock { block: id() },
        announce("x"),
        Order::EndAnnouncement { announcement: id() },
        say(&id(), "x"),
        Order::Remove {
            game: id(),
            account: id(),
        },
    ]
}

pub(crate) fn ban(account: &str, reason: &str) -> Order {
    Order::Ban {
        account: account.into(),
        reason: reason.into(),
        until: None,
    }
}

fn block(card: u32) -> Order {
    Order::BlockCard {
        card,
        reason: "It loops".into(),
        until: None,
    }
}

fn hence(secs: i64) -> String {
    let at = time::OffsetDateTime::now_utc() + time::Duration::seconds(secs);
    at.format(&time::format_description::well_known::Rfc3339)
        .expect("a moment")
}

fn announce(text: &str) -> Order {
    Order::Announce {
        text: text.into(),
        weight: Weight::Note,
        starts_at: None,
        until: hence(3600),
    }
}

fn say(game: &str, text: &str) -> Order {
    Order::Say {
        game: game.into(),
        text: text.into(),
    }
}

/// `order` with `token`, as the client posts it.
pub(crate) fn post(house: &House, bearer: &str, order: &Order, token: &str) -> (u16, String) {
    let body = order.body(token).to_string();
    http(house.port(), "POST", &order.path(), Some(bearer), &body)
}

/// `order` with Central's word for it at this moment.
pub(crate) fn give(house: &House, bearer: &str, order: &Order) -> (u16, String) {
    let token = house
        .stub
        .order_token(house.port(), ADMIN, 0, signed(order));
    post(house, bearer, order, &token)
}

/// What the page reads of the answer to `question`.
pub(crate) fn answer<T: DeserializeOwned>(house: &House, bearer: &str, question: &Question) -> T {
    let (status, body) = house.get(Some(bearer), &question.path());
    assert_eq!(status, 200, "{question:?}: {body}");
    serde_json::from_str(&body).expect("the page reads it")
}

/// Whether `real` has the keys `made` has, all the way down: what an example
/// lacks, or an answer, is a page that was built from something else.
fn same_shape(at: &str, real: &Value, made: &Value) {
    match (real, made) {
        // Field names on a log line depend on the event.
        (Value::Object(real), Value::Object(made)) if at.ends_with(".lines[].values") => {
            assert!(
                real.values().chain(made.values()).all(Value::is_string),
                "{at}"
            );
        }
        (Value::Object(real), Value::Object(made)) => {
            let keys = |of: &serde_json::Map<String, Value>| {
                of.keys()
                    .cloned()
                    .collect::<std::collections::BTreeSet<_>>()
            };
            assert_eq!(keys(real), keys(made), "{at}");
            for (key, value) in real {
                same_shape(&format!("{at}.{key}"), value, &made[key]);
            }
        }
        (Value::Array(real), Value::Array(made)) => {
            if let (Some(real), Some(made)) = (real.first(), made.first()) {
                same_shape(&format!("{at}[]"), real, made);
            }
        }
        (Value::Null, _) | (_, Value::Null) => {}
        _ => assert_eq!(
            std::mem::discriminant(real),
            std::mem::discriminant(made),
            "{at}: {real} and {made}"
        ),
    }
}

/// What `look` finds, as soon as it finds it. It asks no oftener than a session
/// may (240 a minute).
pub(crate) async fn soon<T>(what: &str, look: impl Fn() -> Option<T>) -> T {
    let began = std::time::Instant::now();
    while began.elapsed() < common::WAIT_BUDGET {
        if let Some(found) = look() {
            return found;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    panic!("never, within {:?}: {what}", common::WAIT_BUDGET);
}

/// `player`'s account, by its id at the gateway.
pub(crate) fn account_of(house: &House, player: &str) -> String {
    let (status, body) = http(house.port(), "GET", "/me", Some(player), "");
    assert_eq!(status, 200, "{body}");
    json_field(&body, "id").to_owned()
}

pub(crate) fn listing(house: &House, player: &str) -> Value {
    let (status, body) = http(house.port(), "GET", "/lobby/games", Some(player), "");
    assert_eq!(status, 200, "{body}");
    serde_json::from_str(&body).expect("json")
}

/// A room of `player`'s that waits.
pub(crate) fn room(house: &House, player: &str) -> String {
    let body =
        json!({"mode": "open", "seats": 3, "deck_id": house.deck(player), "name": "Evening"})
            .to_string();
    let (status, body) = http(house.port(), "POST", "/lobby/games", Some(player), &body);
    assert_eq!(status, 200, "a room: {body}");
    json_field(&body, "game_id").to_owned()
}

pub(crate) fn join(house: &House, player: &str, game: &str) {
    let body = json!({"deck_id": house.deck(player)}).to_string();
    let path = format!("/lobby/games/{game}/join");
    let (status, body) = http(house.port(), "POST", &path, Some(player), &body);
    assert_eq!(status, 200, "{body}");
}

#[test]
fn nobody_but_an_administrators_program_comes_in() {
    let house = House::new("administration_door");
    let port = house.port();
    let player = linked(&house.gw, &house.stub, PLAYER);
    let admin = house.admin();
    let mut asked: Vec<(&str, String, String)> = questions()
        .iter()
        .map(|question| ("GET", question.path(), String::new()))
        .collect();
    for order in orders() {
        let token = house.stub.order_token(port, ADMIN, 0, signed(&order));
        asked.push(("POST", order.path(), order.body(&token).to_string()));
    }
    for (method, path, body) in &asked {
        let status = |bearer| http(port, method, path, bearer, body).0;
        assert_eq!(status(None), 401, "{path} without a bearer");
        assert_eq!(status(Some(&*player)), 401, "{path} as a player");
        let bearer = format!("Bearer {admin}");
        for mark in [("Origin", "http://localhost"), ("Sec-Fetch-Site", "none")] {
            let head = [("Authorization", &*bearer), mark];
            let (status, _) = common::http_headers(port, method, path, &head);
            assert_eq!(status, 403, "{path} from a page");
        }
    }
    // What is asked for wrongly is refused and not guessed at.
    for wrong in [
        "/manage/statistics",
        "/manage/statistics?days=8",
        "/manage/games?kind=chess",
        "/manage/games?day=yesterday",
        "/manage/games?player=ada",
        "/manage/games?limit=1000",
        "/manage/games?name=0123456789012345678901234567890123456789012345678901234567890123456789",
        "/manage/players?offset=100001",
        "/manage/cards?q=s",
        "/manage/server?hours=48",
        "/manage/statistics/cards?days=1",
        "/manage/statistics/cards?days=7&list=best",
        "/manage/statistics/cards?days=7&coverage=absent",
        "/manage/statistics/cards?days=7&offset=-1",
        "/manage/cards/wanted?offset=-1",
        "/manage/cards/wanted?offset=100001",
        "/manage/cards/wanted?account=ada",
        "/manage/statistics/balance?days=7&people_only=perhaps",
        "/manage/statistics/people?days=0",
        "/manage/statistics/connections?days=7&player=ada",
        "/manage/statistics/ai",
        "/manage/statistics/modes?days=31",
        "/manage/today?since=yesterday",
        "/manage/today?days=1",
        "/manage/errors",
        "/manage/errors?days=2",
        "/manage/log?level=debug",
        "/manage/log?before=now",
        "/manage/log?account=ada",
        &format!("/manage/log?find={}", "x".repeat(101)),
    ] {
        assert_eq!(house.get(Some(&admin), wrong).0, 400, "{wrong}");
    }
    assert_eq!(house.get(Some(&admin), "/manage/sets/none").0, 404);
    assert_eq!(house.get(Some(&admin), "/manage/players/none").0, 404);
}

/// The game `runs` has its engine on the machine's page, the database's page
/// names tables and no statement, and what is not measured yet is no zero.
async fn the_machine_and_its_database(house: &House, admin: &str, runs: &str) {
    let machine = soon("the engine was measured", || {
        let machine: Machine = answer(house, admin, &Question::Machine);
        let engine = machine.engines.iter().any(|engine| engine.game_id == runs);
        engine.then_some(machine)
    })
    .await;
    assert!(!machine.address && machine.certificate.is_none());
    let database: Database = answer(house, admin, &Question::Database);
    assert_eq!(database.tables.len(), 10);
    assert!(database.pool.open.is_some() && database.size > 0);
    assert!(database.backup.is_none(), "nobody told of one");
    let asked = &database.statements;
    assert!(
        asked
            .iter()
            .any(|of| of.tables.iter().any(|t| t == "account")),
        "{asked:?}"
    );
    for hours in [168, 2160] {
        let long: Server = answer(house, admin, &Question::Server { hours });
        assert_eq!(long.before.len(), usize::from(hours == 168));
        assert!(long.kept_since.is_none() && long.history.at.is_empty());
    }
}

#[tokio::test(flavor = "multi_thread")]
#[allow(clippy::too_many_lines)] // two games, then every page read of them
async fn the_answers_are_those_the_page_was_built_from() {
    let house = House::everything("administration_answers");
    let port = house.port();
    let _agent = common::attach_agent_recording(&house.gw).await;
    let player = linked(&house.gw, &house.stub, PLAYER);
    let admin = house.admin();

    // A game against the house that its player gives up, and one that runs.
    let create = json!({"deck_id": house.deck(&player), "mode": "ai"}).to_string();
    let game = |body: String| {
        let (id, token) = (
            json_field(&body, "game_id"),
            json_field(&body, "seat_token"),
        );
        (id.to_owned(), token.to_owned())
    };
    let (status, body) = http(port, "POST", "/lobby/games", Some(&player), &create);
    assert_eq!(status, 200, "{body}");
    let (over, seat) = game(body);
    let mut ws = common::dial_seat(port, &over, &seat).await;
    opening(&mut ws).await;
    concede(&mut ws).await;
    let page = soon("the game is over", || {
        let page: GamePage = answer(&house, &admin, &Question::Games(Sought::default()));
        (!page.games.is_empty()).then_some(page)
    })
    .await;
    drop(ws);
    let [ended] = &page.games[..] else {
        panic!("one game is over: {page:?}");
    };
    assert_eq!(ended.id, over);
    assert_eq!(ended.kind, Played::Room);
    assert_eq!(ended.end, End::GivenUp);
    assert_eq!(ended.chairs[0].sitter, Sitter::Person);
    assert_eq!(ended.chairs[1].sitter, Sitter::House);
    assert!(ended.chairs[1].won && !ended.chairs[0].won);
    let me = account_of(&house, &player);
    assert_eq!(ended.chairs[0].account_id.as_ref(), Some(&me));

    let (status, body) = http(port, "POST", "/lobby/games", Some(&player), &create);
    assert_eq!(status, 200, "{body}");
    let (runs, seat) = game(body);
    let mut ws = common::dial_seat(port, &runs, &seat).await;
    opening(&mut ws).await;
    // Its record is kept from the curtain on.
    let curtain = async {
        while !matches!(
            common::next_msg(&mut ws)
                .await
                .expect("the socket stays open"),
            baylee_protocol::v1::envelope::Msg::Curtain(_)
        ) {}
    };
    tokio::time::timeout(common::WAIT_BUDGET, curtain)
        .await
        .expect("the curtain rises");
    let tables = soon("the player is asked", || {
        let tables: Tables = answer(&house, &admin, &Question::Tables);
        let table = tables.tables.iter().find(|table| table.id == runs)?;
        (!table.asked.is_empty()).then(|| table.clone())
    })
    .await;
    assert_eq!(tables.asked[0].seat, 0);
    assert!(tables.say && !tables.remove && tables.away.is_empty());
    drop(ws);
    soon("the player is away", || {
        let tables: Tables = answer(&house, &admin, &Question::Tables);
        let table = tables.tables.iter().find(|table| table.id == runs)?;
        table.away.first().map(|away| assert_eq!(away.seat, 0))
    })
    .await;

    soon("the running game's record has begun", || {
        let person: Person = answer(&house, &admin, &Question::Player { id: me.clone() });
        (person.player.games == 2).then_some(())
    })
    .await;

    // Something of everything else.
    let guest = linked(&house.gw, &house.stub, SPECTATOR);
    let them = account_of(&house, &guest);
    for order in [ban(&them, "Spam"), block(CARD), announce("Hello")] {
        assert_eq!(give(&house, &admin, &order).0, 204, "{order:?}");
    }
    let mut asked = questions();
    asked.retain(|question| {
        !matches!(
            question,
            Question::Player { .. } | Question::PlayerDecks { .. } | Question::GameDecks { .. }
        )
    });
    asked.push(Question::Player { id: them.clone() });
    asked.push(Question::PlayerDecks { id: me.clone() });
    for question in asked {
        let real: Value = answer(&house, &admin, &question);
        let made = match question {
            Question::Statistics { .. } => made_up::STATISTICS,
            Question::Games(_) => made_up::GAMES,
            Question::Players { .. } => made_up::PLAYERS,
            Question::GameDecks { .. } => made_up::GAME_DECKS,
            Question::Player { .. } => made_up::PLAYER,
            Question::PlayerDecks { .. } => made_up::PLAYER_DECKS,
            Question::Cards { .. } => made_up::CARDS,
            Question::WantedCards { .. } => made_up::WANTED_CARDS,
            Question::Blocks { .. } => made_up::BLOCKS,
            Question::Sets => made_up::SETS,
            Question::Set { .. } => made_up::SET,
            Question::Announcements => made_up::ANNOUNCEMENTS,
            Question::Tables => made_up::TABLES,
            Question::Server { .. } => made_up::SERVER,
            Question::Machine => made_up::MACHINE,
            Question::Database => made_up::DATABASE,
            Question::Today { .. } => made_up::TODAY,
            Question::Errors { .. } => made_up::ERRORS,
            Question::Log { .. } => made_up::LOG,
            Question::Settings => made_up::SETTINGS,
            Question::Orders { .. } => made_up::ORDERS,
            Question::CardUse { .. } => made_up::CARD_USE,
            Question::Balance { .. } => made_up::BALANCE,
            Question::People { .. } => made_up::PEOPLE,
            Question::Connections { .. } => made_up::CONNECTIONS,
            Question::AiResults { .. } => made_up::AI_RESULTS,
            Question::Modes { .. } => made_up::MODES,
        };
        let made: Value = serde_json::from_str(made).expect("json");
        same_shape(&question.path(), &real, &made);
    }
    the_machine_and_its_database(&house, &admin, &runs).await;

    let told: Statistics = answer(&house, &admin, &Question::Statistics { days: 7 });
    assert_eq!(told.daily.day.len(), 7);
    let begun: u64 = told.daily.kinds.iter().flat_map(|kind| &kind.games).sum();
    assert_eq!(begun, 2);
    assert_eq!(told.daily.players.iter().sum::<u64>(), 1);
    assert_eq!(told.ends.given_up, Some(1));
    assert_eq!(told.ends.cut_off, 0, "a running game has no end yet");
    assert_eq!(told.against.house, 1);

    // What nobody has seen yet is told where the hidden cards are, or not at
    // all.
    let hidden = Question::GameDecks { game: runs }.path();
    assert_eq!(house.get(Some(&admin), &hidden).0, 409);

    // The filters, each with what it finds and what it does not.
    let handle = answer::<Person>(&house, &admin, &Question::Player { id: me.clone() })
        .player
        .handle;
    let (called, tag) = handle.rsplit_once('#').expect("a name and a tag");
    let find = |sought: Sought| -> usize {
        let page: GamePage = answer(&house, &admin, &Question::Games(sought));
        page.games.len()
    };
    let none = Sought::default;
    let today = ended.started_at.get(..10).map(str::to_owned);
    for (sought, found) in [
        (
            Sought {
                kind: Some(Played::Room),
                ..none()
            },
            1,
        ),
        (
            Sought {
                kind: Some(Played::Ranked),
                ..none()
            },
            0,
        ),
        (
            Sought {
                player: Some(me.clone()),
                ..none()
            },
            1,
        ),
        (
            Sought {
                player: Some(them.clone()),
                ..none()
            },
            0,
        ),
        (
            Sought {
                name: Some(handle.clone()),
                ..none()
            },
            1,
        ),
        (
            Sought {
                name: Some(called.to_uppercase()),
                ..none()
            },
            1,
        ),
        (
            Sought {
                name: Some(format!("#{tag}")),
                ..none()
            },
            1,
        ),
        (
            Sought {
                name: Some("nobody is called that".into()),
                ..none()
            },
            0,
        ),
        (
            Sought {
                day: today,
                ..none()
            },
            1,
        ),
        (
            Sought {
                day: Some("2020-02-29".into()),
                ..none()
            },
            0,
        ),
        (
            Sought {
                format: Some("vintage".into()),
                ..none()
            },
            0,
        ),
        (
            Sought {
                before: Some(over.clone()),
                ..none()
            },
            0,
        ),
    ] {
        assert_eq!(find(sought.clone()), found, "{sought:?}");
    }

    let person: Person = answer(&house, &admin, &Question::Player { id: them });
    assert!(!person.yourself);
    let real: Person = answer(&house, &admin, &Question::Player { id: me });
    assert_eq!(real.player.games, 2);
    assert_eq!(real.games.len(), 1, "the one that is over");
    assert_eq!(real.decks, 1);
    let server: Server = answer(&house, &admin, &Question::Server { hours: 1 });
    assert_eq!(server.step_secs, 60);
}

/// The decks of the finished game `over`, and the one `player` keeps.
fn what_was_played_is_told(house: &House, admin: &str, player: &str, over: &str) {
    // What both played, by its record.
    let decks = Question::GameDecks {
        game: over.to_owned(),
    };
    let real: Value = answer(house, admin, &decks);
    let made = serde_json::from_str(made_up::GAME_DECKS).expect("json");
    same_shape(&decks.path(), &real, &made);
    let real: GameDecks = answer(house, admin, &decks);
    assert_eq!(real.decks.len(), 2);
    let mine = &real.decks[0];
    let count = |lines: &[String]| -> usize {
        let of = |line: &String| line.split_once(' ')?.0.parse::<usize>().ok();
        lines.iter().filter_map(of).sum()
    };
    assert!(
        count(&mine.cards) + count(&mine.commanders) >= 60,
        "{mine:?}"
    );
    let page: GamePage = answer(house, admin, &Question::Games(Sought::default()));
    let chairs = &page.games[0].chairs;
    assert!(chairs[0].mind.is_none() && chairs[1].mind.is_some());
    assert!(chairs.iter().all(|chair| chair.colours.is_some()));
    let me = account_of(house, player);
    let kept: Decks = answer(house, admin, &Question::PlayerDecks { id: me });
    let [deck] = &kept.decks[..] else {
        panic!("one deck: {kept:?}");
    };
    assert_eq!(deck.lines, *mine, "the deck as it was played");
    assert_eq!(listed_from(house, admin), 1);
    nobody_reads_an_opponents_deck(house, admin, player, over);
}

/// An administrator who sits at a table with `player` reads neither the decks of
/// the finished game `over`, which that player was in, nor those they keep, from
/// when they sit down until they leave. Another administrator does.
fn nobody_reads_an_opponents_deck(house: &House, admin: &str, player: &str, over: &str) {
    let me = account_of(house, player);
    let decks = |bearer: &str| -> [(bool, usize); 2] {
        let game = Question::GameDecks {
            game: over.to_owned(),
        };
        let game: GameDecks = answer(house, bearer, &game);
        let kept: Decks = answer(house, bearer, &Question::PlayerDecks { id: me.clone() });
        [
            (game.seated, game.decks.len()),
            (kept.seated, kept.decks.len()),
        ]
    };
    let playing = house.plays(ADMIN);
    let table = room(house, player);
    let told = decks(admin);
    assert!(told.iter().all(|(seated, n)| !seated && *n > 0), "{told:?}");
    join(house, &playing, &table);
    assert_eq!(decks(admin), [(true, 0), (true, 0)]);
    let colleague = house.stub.sign_in_admin(house.port(), COLLEAGUE, 0);
    assert_eq!(decks(&colleague), told);
    // Their own are theirs to read, also there.
    let own = Question::PlayerDecks {
        id: account_of(house, &playing),
    };
    let own: Decks = answer(house, admin, &own);
    assert_eq!((own.seated, own.decks.len()), (false, 1));
    let leave = format!("/lobby/games/{table}/leave");
    let (status, body) = http(house.port(), "POST", &leave, Some(&playing), "");
    assert_eq!(status / 100, 2, "{body}");
    assert_eq!(decks(admin), told);
}

/// Cards are for the administrators of a gateway whose operator said so; the
/// others are told that, for a game and for a player.
#[tokio::test(flavor = "multi_thread")]
async fn nobody_reads_a_deck_where_the_operator_did_not_let_them() {
    let house = House::new("administration_cards_off");
    let player = linked(&house.gw, &house.stub, PLAYER);
    house.deck(&player);
    let admin = house.admin();
    let me = account_of(&house, &player);
    for path in [
        "/manage/games/01890000-0000-7000-8000-000000000000/decks".to_owned(),
        format!("/manage/players/{me}/decks"),
    ] {
        let told = house.read(&admin, &path);
        assert_eq!(told, json!({"switched_off": true, "decks": []}), "{path}");
    }
    // Nor out of the sums: what a single deck had is in none of them.
    assert_eq!(listed_from(&house, &admin), 5);
}

/// From how many decks on a sum lists a commander, a colour identity or a card.
fn listed_from(house: &House, admin: &str) -> u64 {
    let sums = house.read(admin, "/manage/statistics?days=7");
    sums["listed_from"].as_u64().expect("a number")
}

/// A whole game, from the engine's log to the page: its cards, who began, who
/// left and how fast it answered.
#[tokio::test(flavor = "multi_thread")]
async fn a_finished_game_is_added_up_in_the_background() {
    let house = House::everything("administration_sums");
    let port = house.port();
    let _agent = common::attach_agent_recording(&house.gw).await;
    let player = linked(&house.gw, &house.stub, PLAYER);
    let admin = house.admin();
    let create = json!({"deck_id": house.deck(&player), "mode": "ai"}).to_string();
    let (status, body) = http(port, "POST", "/lobby/games", Some(&player), &create);
    assert_eq!(status, 200, "{body}");
    let (over, seat) = (
        json_field(&body, "game_id").to_owned(),
        json_field(&body, "seat_token").to_owned(),
    );
    let mut ws = common::dial_seat(port, &over, &seat).await;
    opening(&mut ws).await;
    concede(&mut ws).await;
    soon("the game is added up", || {
        (house.gw.scalar("SELECT count(*) FROM game_tally") == 1).then_some(())
    })
    .await;
    drop(ws);

    let [cards, balance, people, connections, ais, modes] = sums(7);
    let told: CardUse = answer(&house, &admin, &cards);
    assert_eq!((told.days, told.waiting), (7, 0));
    assert!(told.acts_since.is_some() && told.reports_since.is_some());
    // One deck is enough to be listed.
    let played: u64 = told.coverage.iter().map(|of| of.played).sum();
    assert!(played > 0);
    assert_eq!(told.total, played);
    assert!(told.cards.iter().all(|card| card.now.decks == 1));
    let raised = "WITH more AS (UPDATE card_day SET decks = 5, decided = 5 RETURNING 1) \
                  SELECT count(*) FROM more";
    assert_eq!(u64::try_from(house.gw.scalar(raised)), Ok(played));
    let five: CardUse = answer(&house, &admin, &sums(30)[0]);
    assert_eq!(five.total, played);
    for card in &five.cards {
        assert_eq!(
            (card.now.decks, card.now.decided, card.now.won),
            (5, 5, None)
        );
        assert!(!card.name.is_empty());
    }
    let never: CardUse = answer(
        &house,
        &admin,
        &Question::CardUse {
            days: 7,
            list: CardList::Never,
            coverage: None,
            offset: 50,
        },
    );
    assert_eq!(never.cards.len(), 50);
    assert_eq!(
        never.total,
        told.coverage.iter().map(|of| of.never).sum::<u64>()
    );

    what_was_played_is_told(&house, &admin, &player, &over);

    let told: Balance = answer(&house, &admin, &balance);
    assert_eq!(
        (told.now.games, told.now.began),
        (1, None),
        "one is too few"
    );
    assert_eq!(told.now.turns.iter().map(|of| of.given_up).sum::<u64>(), 1);
    assert_eq!(
        told.before,
        baylee_client_core::manage::balance::Sums::default()
    );

    let told: People = answer(&house, &admin, &people);
    assert_eq!(told.hours.iter().flatten().sum::<u64>(), 1);
    assert_eq!((told.players.now, told.players.before), (1, 0));
    // The two administrators have accounts as well, and played nothing.
    assert_eq!((told.newcomers.now, told.accounts), (3, 3));

    let told: Connections = answer(&house, &admin, &connections);
    assert_eq!(
        (told.now.games, told.now.lost, told.now.games_lost),
        (1, 0, 0)
    );
    assert_eq!(told.hours.len(), 24);

    let told: AiResults = answer(&house, &admin, &ais);
    let [house_ai] = &told.ais[..] else {
        panic!("the house played: {told:?}");
    };
    assert_eq!(house_ai.kind, AiKind::House);
    assert!(house_ai.name.is_some());
    assert_eq!((house_ai.now.people.games, house_ai.now.people.won), (1, 1));

    let told: Modes = answer(&house, &admin, &modes);
    let [room] = &told.modes[..] else {
        panic!("one kind was played: {told:?}");
    };
    assert_eq!(
        (room.now.begun, room.now.lost, room.now.given_up),
        (1, 1, 1)
    );
}

#[test]
fn an_order_is_good_for_one_thing_and_once() {
    let house = House::new("administration_orders");
    let port = house.port();
    let player = linked(&house.gw, &house.stub, PLAYER);
    let me = account_of(&house, &player);
    let admin = house.admin();
    let order = ban(&me, "Spam");
    let sign = |key, age, order: &Order| house.stub.order_token(port, key, age, signed(order));

    for (token, why) in [
        (sign(ADMIN, 0, &ban(NO_GAME, "x")), "another account's"),
        (
            sign(
                ADMIN,
                0,
                &Order::LiftBan {
                    account: me.clone(),
                },
            ),
            "another order's",
        ),
        (sign(ADMIN, 45, &order), "one that is old"),
        (sign(COLLEAGUE, 0, &order), "somebody else's"),
        (house.close_token(ADMIN, &me).into(), "one for closing it"),
        (house.stub.admin_token(port, ADMIN, 0), "a sign-in"),
        (String::from("junk").into(), "none"),
    ] {
        assert_eq!(post(&house, &admin, &order, &token).0, 403, "{why}");
    }
    assert_eq!(http(port, "GET", "/me", Some(&player), "").0, 200);

    // What is no order is refused before the token is looked at, which stays
    // good for the right one.
    let token = sign(ADMIN, 0, &order);
    assert_eq!(post(&house, &admin, &ban(&me, " "), &token).0, 400);
    assert_eq!(post(&house, &admin, &ban(&me, "a\nb"), &token).0, 400);
    let mut more = order.body(&token);
    more["for"] = json!("ever");
    let path = order.path();
    let (status, _) = http(port, "POST", &path, Some(&admin), &more.to_string());
    assert_eq!(status, 400, "an unknown field");
    // The longest reason there is fits, whatever it is written in.
    let longest = ban(&me, &"\u{1f98a}".repeat(500));
    assert_eq!(post(&house, &admin, &longest, &token).0, 204);
    assert_eq!(http(port, "GET", "/me", Some(&player), "").0, 401);
    assert_eq!(post(&house, &admin, &longest, &token).0, 403, "used");

    // Ten a minute, refused ones among them.
    assert_eq!(give(&house, &admin, &Order::LiftBan { account: me }).0, 204);
    assert_eq!(give(&house, &admin, &block(CARD)).0, 429);
    let huge = format!("{{\"token\":\"{}\"}}", "x".repeat(5000));
    assert_eq!(http(port, "POST", &path, Some(&admin), &huge).0, 413);
}

/// Who administers is Central's to say, whether they are signed in or not.
#[test]
fn nobody_bans_another_administrator_or_anybody_while_central_is_silent() {
    let house = House::new("administration_peers");
    let port = house.port();
    let colleague = linked(&house.gw, &house.stub, COLLEAGUE);
    let player = linked(&house.gw, &house.stub, PLAYER);
    let (them, me) = (account_of(&house, &colleague), account_of(&house, &player));
    let admin = house.admin();

    let (status, body) = give(&house, &admin, &ban(&them, "x"));
    assert_eq!(status, 409, "{body}");
    assert_eq!(http(port, "GET", "/me", Some(&colleague), "").0, 200);
    let token = house
        .stub
        .order_token(port, ADMIN, 0, signed(&ban(&me, "x")));
    house.stub.say(Says::Down);
    assert_eq!(post(&house, &admin, &ban(&me, "x"), &token).0, 503);
    assert_eq!(http(port, "GET", "/me", Some(&player), "").0, 200);
    house.stub.say(Says::Good);
    assert_eq!(give(&house, &admin, &ban(&me, "x")).0, 204);
    assert_eq!(http(port, "GET", "/me", Some(&player), "").0, 401);
}

#[test]
fn a_ban_and_a_block_leave_a_history_that_names_who_ordered_them() {
    let house = House::new("administration_history");
    let port = house.port();
    let player = linked(&house.gw, &house.stub, PLAYER);
    let me = account_of(&house, &player);
    let own = account_of(&house, &linked(&house.gw, &house.stub, ADMIN));
    let admin = house.admin();

    assert_eq!(give(&house, &admin, &ban(&own, "x")).0, 409, "not oneself");
    assert_eq!(give(&house, &admin, &ban(NO_GAME, "x")).0, 404);
    let lift = Order::LiftBan {
        account: me.clone(),
    };
    assert_eq!(give(&house, &admin, &lift).0, 404, "there is no ban");
    assert_eq!(give(&house, &admin, &ban(&me, "Spam")).0, 204);
    let ask = || Question::Player { id: me.clone() };
    let person: Person = answer(&house, &admin, &ask());
    let ban = person.player.ban.expect("banned");
    assert_eq!(ban.reason, "Spam");
    let me_named: Person = answer(&house, &admin, &Question::Player { id: own });
    assert_eq!(ban.by, Some(me_named.player.handle));
    assert!(me_named.yourself);
    assert_eq!(give(&house, &admin, &lift).0, 204);
    let person: Person = answer(&house, &admin, &ask());
    assert_eq!(person.player.ban, None);
    assert_eq!(person.bans.len(), 1);
    assert!(person.bans[0].lifted_at.is_some() && person.bans[0].lifted_by == ban.by);

    // By name and by tag, and not by the name they sign in with.
    let find = |text: &str| -> PlayerPage {
        let text = text.to_owned();
        answer(&house, &admin, &Question::Players { text, offset: 0 })
    };
    let (name, tag) = person.player.handle.split_once('#').expect("a handle");
    for text in [name, &format!("#{tag}"), &person.player.handle] {
        let found = find(text);
        assert!(found.players.iter().any(|one| one.id == me), "{text}");
    }
    assert_eq!(find("nobody is called so").total, 0);

    assert_eq!(give(&house, &admin, &block(CARD)).0, 204);
    assert_eq!(give(&house, &admin, &block(CARD)).0, 409, "already");
    assert_eq!(give(&house, &admin, &block(u32::MAX)).0, 404);
    let blocks = || -> cards::BlockPage { answer(&house, &admin, &Question::Blocks { offset: 0 }) };
    let made = &blocks().blocks[0];
    assert!(made.in_force && made.by == ban.by);
    let text = made.name.clone();
    let page: cards::CardPage = answer(&house, &admin, &Question::Cards { text });
    let card = page.cards.iter().find(|card| card.card == CARD);
    assert!(card.expect("found by its name").block.is_some());
    let lift = Order::LiftBlock {
        block: made.id.clone(),
    };
    assert_eq!(give(&house, &admin, &lift).0, 204);
    let page = blocks();
    assert_eq!((page.total, page.blocks[0].in_force), (1, false));

    let logs = house.gw.logs();
    let account = house.stub.account(ADMIN).to_string();
    for action in ["account.ban", "account.unban", "card.block", "card.unblock"] {
        let lines: Vec<&str> = logs.lines().filter(|line| line.contains(action)).collect();
        assert!(!lines.is_empty(), "{action} is logged");
        assert!(
            lines.iter().all(|line| line.contains(&account)),
            "{lines:?}"
        );
    }
    assert!(!logs.contains("Spam") && !logs.contains("It loops"));
    // And in the store: what was done, and what was refused.
    let lines = |done: bool| {
        let of = format!("admin = '{account}' AND door = 'client' AND done = {done}");
        house
            .gw
            .scalar(&format!("SELECT count(*) FROM audit WHERE {of}"))
    };
    assert_eq!((lines(true), lines(false)), (4, 4));
    let typed = "SELECT count(*) FROM audit WHERE concat(object, value) ~ 'Spam|loops'";
    assert_eq!(house.gw.scalar(typed), 0);
    assert_eq!(http(port, "GET", "/lobby/games", None, "").0, 401);
}

#[test]
fn an_announcement_is_in_every_list_until_it_is_taken_back() {
    let house = House::new("administration_notices");
    let player = linked(&house.gw, &house.stub, PLAYER);
    let admin = house.admin();
    assert_eq!(listing(&house, &player)["announcements"], Value::Null);
    let maintenance = |starts_at: Option<String>| Order::Announce {
        text: "  The gateway restarts  ".into(),
        weight: Weight::Maintenance,
        starts_at,
        until: hence(7200),
    };
    assert_eq!(give(&house, &admin, &maintenance(None)).0, 400);
    let order = maintenance(Some(hence(3600)));
    assert_eq!(give(&house, &admin, &order).0, 204);
    let list = listing(&house, &player);
    let told = &list["announcements"][0];
    assert_eq!(told["text"], "The gateway restarts");
    assert_eq!(told["weight"], "maintenance");
    let read: baylee_client_core::lobby::GameListing =
        serde_json::from_value(list.clone()).expect("the client reads the list");
    assert_eq!(read.announcements.len(), 1);

    let page: Announcements = answer(&house, &admin, &Question::Announcements);
    assert!(page.announcements[0].shown);
    let end = Order::EndAnnouncement {
        announcement: told["id"].as_str().expect("an id").to_owned(),
    };
    assert_eq!(give(&house, &admin, &end).0, 204);
    assert_eq!(listing(&house, &player)["announcements"], Value::Null);
    assert_eq!(give(&house, &admin, &end).0, 404, "it is over");
    let page: Announcements = answer(&house, &admin, &Question::Announcements);
    assert!(!page.announcements[0].shown && page.announcements[0].ended_at.is_some());
    assert!(!house.gw.logs().contains("The gateway restarts"));
}

#[test]
fn a_line_reaches_those_who_sit_there_and_a_person_is_taken_out_of_a_room() {
    let house = House::new("administration_tables");
    let host = linked(&house.gw, &house.stub, PLAYER);
    let guest = linked(&house.gw, &house.stub, SPECTATOR);
    let other = linked(&house.gw, &house.stub, COLLEAGUE);
    // The stand-in has one session a key: they sit down before they administer.
    let own = room(&house, &linked(&house.gw, &house.stub, ADMIN));
    let admin = house.admin();
    let game = room(&house, &host);
    join(&house, &guest, &game);

    assert_eq!(give(&house, &admin, &say(NO_GAME, "x")).0, 404);
    assert_eq!(give(&house, &admin, &say(&game, "Please be kind")).0, 204);
    assert_eq!(give(&house, &admin, &say(&own, "x")).0, 409, "their own");
    let tables: Tables = answer(&house, &admin, &Question::Tables);
    for (id, may) in [(&game, true), (&own, false)] {
        let table = tables.tables.iter().find(|table| table.id == *id);
        assert_eq!(table.map(|table| table.say), Some(may));
    }
    for (player, lines) in [(&host, 1), (&guest, 1), (&other, 0)] {
        let list = listing(&house, player);
        let said = list["lines"].as_array().map_or(0, Vec::len);
        assert_eq!(said, lines);
        if lines == 1 {
            assert_eq!(list["lines"][0]["text"], "Please be kind");
            assert_eq!(list["lines"][0]["game_id"], *game);
        }
    }

    let remove = |account: &str| Order::Remove {
        game: game.clone(),
        account: account.to_owned(),
    };
    let stranger = account_of(&house, &other);
    assert_eq!(give(&house, &admin, &remove(&stranger)).0, 404);
    let them = account_of(&house, &guest);
    assert_eq!(give(&house, &admin, &remove(&them)).0, 204);
    assert_eq!(give(&house, &admin, &remove(&them)).0, 404, "gone");
    let seats = |player: &str| {
        let list = listing(&house, player);
        let mut rooms = list["games"].as_array().expect("rooms").iter();
        let room = rooms.find(|room| room["id"] == *game).expect("the room");
        let taken = room["seats"].as_array().expect("seats").iter();
        taken.filter(|seat| seat["player"].is_string()).count()
    };
    assert_eq!(seats(&host), 1);
    // They may sit down again. The host goes the same way, and the room is
    // then the other's.
    join(&house, &guest, &game);
    let host_is = account_of(&house, &host);
    assert_eq!(give(&house, &admin, &remove(&host_is)).0, 204);
    assert_eq!(seats(&guest), 1);
    assert!(!house.gw.logs().contains("Please be kind"));
}

/// Nothing an administrator asks for waits on an answer another period keeps.
#[test]
fn a_period_is_counted_once_a_minute() {
    let house = House::new("administration_counts");
    let admin = house.admin();
    let at = |days| -> String {
        let told: Statistics = answer(&house, &admin, &Question::Statistics { days });
        told.at
    };
    let first = at(365);
    std::thread::sleep(Duration::from_millis(1100));
    assert_eq!(at(365), first);
    assert_ne!(at(7), first);
}

#[test]
fn the_cards_decks_wait_for_are_counted_and_nobody_is_named() {
    let house = House::new("administration_wanted");
    let admin = house.admin();
    let one = linked(&house.gw, &house.stub, PLAYER);
    let other = linked(&house.gw, &house.stub, SPECTATOR);
    let save = |player: &str, deck: Value| {
        let (status, body) = http(
            house.port(),
            "POST",
            "/decks",
            Some(player),
            &deck.to_string(),
        );
        assert_eq!(status, 200, "{body}");
    };
    // Twice in one deck, in two printings and in the sideboard, is one deck.
    save(
        &one,
        json!({"name": "Ada's secret", "cards": ["2 Chaos Orb", "1 Chaos Orb (LEA) 236", "40 Forest"],
            "sideboard": ["1 Chaos Orb # mine"]}),
    );
    save(
        &one,
        json!({"name": "Ada's other", "format": "vintage", "cards": ["1 Chaos Orb", "40 Forest"]}),
    );
    save(
        &other,
        json!({"name": "Bea's", "cards": ["1 Chaos Orb", "1 Shahrazad", "40 Forest"]}),
    );
    save(&other, json!({"name": "Plays", "cards": ["60 Forest"]}));
    // What they keep at Central only their clients can say: the same card again
    // from one of them, and a card of somebody with no deck here.
    let third = house.plays(COLLEAGUE);
    let (orb, star) = (index("Chaos Orb"), index("Falling Star"));
    assert_eq!(tell(&house, &one, &json!([orb, star])), 204);
    assert_eq!(tell(&house, &third, &json!([star])), 204);
    // It was missing when it was said, and plays by now.
    house.gw.sql(&format!(
        "UPDATE wanted_cards SET cards = cards || {} WHERE cards = '{{{star}}}'",
        index("Forest")
    ));
    let (status, body) = house.get(Some(&admin), "/manage/cards/wanted");
    assert_eq!(status, 200, "{body}");
    for private in ["Ada", "Bea", "mine", "LEA", "account_id"] {
        assert!(!body.contains(private), "{private}: {body}");
    }
    let told: WantedCards = serde_json::from_str(&body).expect("the page reads it");
    let sum = |decks, accounts| DeckSum { decks, accounts };
    assert_eq!(told.stored, sum(4, 2));
    assert_eq!((told.waiting, told.central), (sum(3, 3), 2));
    let rows: Vec<_> = told
        .cards
        .iter()
        .map(|card| (&*card.name, card.sum(None).unwrap(), card.central))
        .collect();
    assert_eq!(
        rows,
        [
            ("Chaos Orb", sum(3, 2), 1),
            ("Falling Star", sum(0, 2), 2),
            ("Shahrazad", sum(1, 1), 0)
        ],
        "an account counts once for a card, wherever it has it"
    );
    assert_eq!(told.cards[1].formats, [], "of those no format is known");
    assert_eq!(told.cards[0].sum(Some("vintage")), Some(sum(1, 1)));
    assert_eq!(told.cards[0].sum(Some("modern")), None);
    assert_eq!(told.total, 3);
    let later = house.get(Some(&admin), "/manage/cards/wanted?offset=1").1;
    let later: WantedCards = serde_json::from_str(&later).expect("a page");
    assert_eq!((later.cards.len(), later.total), (2, 3));
}

fn index(name: &str) -> u32 {
    baylee_cards::decks::known_by_name(name)
        .expect("a card")
        .get()
}

/// `player`'s client says what its decks at Central wait for.
fn tell(house: &House, player: &str, cards: &Value) -> u16 {
    let body = json!({ "cards": cards }).to_string();
    http(house.port(), "PUT", "/cards/wanted", Some(player), &body).0
}

#[test]
fn an_account_says_what_its_sealed_decks_wait_for() {
    let house = House::new("administration_wanted_told");
    let gw = &house.gw;
    let one = linked(gw, &house.stub, PLAYER);
    let kept =
        || gw.scalar("SELECT coalesce(sum(cardinality(cards)), 0)::bigint FROM wanted_cards");
    let (orb, star) = (index("Chaos Orb"), index("Falling Star"));

    // Of a hostile list only what no game takes is kept, each card once.
    let forest = index("Forest");
    let hostile = json!([orb, orb, forest, 999_999, u32::MAX, star, orb]);
    assert_eq!(tell(&house, &one, &hostile), 204);
    assert_eq!(kept(), 2);
    for (bad, why) in [
        (json!(vec![orb; 201]), 400),
        (json!([-1]), 422),
        (json!([u64::MAX]), 422),
        (json!(["Chaos Orb"]), 422),
        (json!([[orb]]), 422),
        (json!(null), 422),
    ] {
        assert_eq!(tell(&house, &one, &bad), why, "{bad}");
    }
    let put =
        |token: Option<&str>, body: &str| http(house.port(), "PUT", "/cards/wanted", token, body).0;
    let named = json!({"cards": [orb], "deck": "Ada's secret"}).to_string();
    assert_eq!(put(Some(&one), &named), 422, "nothing else is taken");
    let large = format!("{{\"cards\":[{}{orb}]}}", " ".repeat(4096));
    assert_eq!(put(Some(&one), &large), 413);
    assert_eq!(kept(), 2, "a refused list changes nothing");

    // Nobody without a deck at Central says anything.
    let (status, guest) = http(house.port(), "POST", "/auth/guest", None, "{}");
    assert_eq!(status, 200, "{guest}");
    assert_eq!(
        tell(&house, json_field(&guest, "token"), &json!([orb])),
        403
    );
    let local = common::login(house.port(), "local", "Local");
    assert_eq!(tell(&house, &local, &json!([orb])), 403);
    assert_eq!(put(None, "{\"cards\":[]}"), 401);
    assert_eq!(gw.scalar("SELECT count(*) FROM wanted_cards"), 1);

    // An empty list, and the account's end, take the row away.
    assert_eq!(tell(&house, &one, &json!([])), 204);
    assert_eq!(gw.scalar("SELECT count(*) FROM wanted_cards"), 0);
    assert_eq!(tell(&house, &one, &json!([star])), 204);

    // It is bounded for each account by itself.
    let other = linked(gw, &house.stub, SPECTATOR);
    assert!((0..30).any(|_| tell(&house, &one, &json!([star])) == 429));
    assert_eq!(tell(&house, &other, &json!([star])), 204);

    let (status, body) = http(house.port(), "DELETE", "/account", Some(&one), "{}");
    assert!((200..300).contains(&status), "{status} {body}");
    assert_eq!(gw.scalar("SELECT count(*) FROM wanted_cards"), 1);
}
