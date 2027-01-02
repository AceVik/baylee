//! A made-up gateway and a made-up Central that answer every question of the
//! page: for tests, and for the harness's pictures of a page that asks nobody
//! (`/seed {"manage":40}`). Every name and number is invented.

use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use super::super::central::{Answer, DayCount, GameDay, Id, Seated, Statistics};
use super::super::desk::moments::Clock;
use super::super::desk::section::{Rights, Section};
use super::super::desk::sheet::Block;
use super::super::desk::wanted::{Answered, AtCentral, Listed, Trouble, Wanted};
use super::super::desk::{Act, Desk, Detail};
use super::{
    AI_RESULTS, ANNOUNCEMENTS, BALANCE, BLOCKS, CARD_USE, CARDS, CONNECTIONS, DATABASE, ERRORS,
    GAME_DECKS, GAMES, LOG, MACHINE, MODES, ORDERS, PEOPLE, PLAYER, PLAYER_DECKS, PLAYERS, SERVER,
    SET, SETS, SETTINGS, STATISTICS, TABLES, TODAY, WANTED_CARDS, central,
};
use crate::i18n::Lang;
use crate::manage::asks::{Question, Sought};
use crate::manage::games::Played;
use crate::manage::server::{Server, UpdateTrouble, Waiting};
use crate::manage::today::{Notice, Rule};

/// The moment the made-up answers belong to, in Unix seconds: the evening of
/// 24 December 2026.
pub const NOW: i64 = 1_798_137_000;

const NAMES: [&str; 12] = [
    "Ada", "Bram", "Cleo", "Dov", "Edda", "Finn", "Gwen", "Hale", "Iris", "Jory", "Kaia", "Levi",
];
const TABLE_NAMES: [&str; 6] = [
    "Forest night",
    "Quick one",
    "Commander evening",
    "New deck",
    "Best of three",
    "Learning the ropes",
];

/// The servers that are made up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is one thing that is made up otherwise, by itself"
)]
pub struct MadeUp {
    /// So many people are at the gateway; a third as many games are played.
    pub players: usize,
    /// The gateway lets nobody follow a game unseen.
    pub unwatched: bool,
    /// The asking account administers Central.
    pub central: bool,
    /// The gateway is from before the page had more than its counts.
    pub older: bool,
    /// A release is out that needs a newer program from its operator.
    pub behind: bool,
    /// The last season has ended. The next one can begin.
    pub between_seasons: bool,
    /// Who starts the gateway's programs.
    pub starts: Starts,
}

/// Who starts the made-up gateway's programs, and what they are at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Starts {
    /// Its own supervisor, which holds a release back.
    #[default]
    Itself,
    /// The same, and it goes back a release once some games are over.
    GoesBack,
    /// A server's own units with the helper beside them, and a backup is being
    /// made.
    Server,
    /// Nobody who takes an order for it.
    Nobody,
}

impl Starts {
    fn tell(self, server: &mut Server) {
        if self == Self::Itself {
            return;
        }
        if let (Self::GoesBack, Some(updates)) = (self, &mut server.updates) {
            updates.waiting = Some(Waiting {
                order: "go_back".into(),
                what: "0.5.1".into(),
                until: Some("2026-12-25T18:24:10Z".into()),
            });
        }
        let hands = server.hands.get_or_insert_default();
        hands.refused = None;
        if self == Self::GoesBack {
            return;
        }
        server.updates = None;
        server.parts.retain(|part| part.part != "updates");
        let helps = self == Self::Server;
        if !helps {
            hands.restarts.clear();
        }
        hands.waits = false;
        hands.updates = false;
        hands.backup = helps;
        hands.backup_unit = helps.then_some(true);
        hands.backup_since = helps.then(|| "2026-12-24T18:29:20Z".into());
    }
}

impl Default for MadeUp {
    fn default() -> Self {
        Self {
            players: 40,
            unwatched: false,
            central: true,
            older: false,
            behind: false,
            between_seasons: false,
            starts: Starts::default(),
        }
    }
}

/// Every page there is over the made-up answers, each with a name for a
/// picture of it: the sections, their parts, and the pages of one thing.
#[must_use]
pub fn pages(clock: Clock) -> Vec<(String, Desk)> {
    let who = MadeUp::default();
    let desk = || {
        let mut desk = Desk::default();
        desk.grant(Rights {
            gateway: true,
            central: Some(true),
        });
        desk.last_here(Some(NOW - 85_200));
        desk
    };
    let press = |desk: &mut Desk, act: Act| {
        desk.press(act, "", Lang::En, clock, 0.0);
    };
    let mut pages = Vec::new();
    for section in Section::ALL {
        let parts = match section {
            Section::Players | Section::Accounts | Section::Registrations | Section::Log => 2,
            Section::Cards | Section::Gateways | Section::Service => 3,
            Section::Reports => 4,
            Section::AiPlayers => 5,
            _ => 1,
        };
        for part in 0..parts {
            let mut desk = desk();
            press(&mut desk, Act::Section(section));
            press(&mut desk, Act::Part(part));
            if section == Section::Cards && part == 0 {
                desk.typed("shah", 0.0);
                desk.tick(1.0);
            }
            who.stand(&mut desk, clock, 0.0);
            let name = if part == 0 {
                section.key().to_owned()
            } else {
                format!("{}-{part}", section.key())
            };
            pages.push((name, desk));
        }
    }
    // A row that leads nowhere else opens itself.
    for section in Section::ALL {
        let mut desk = desk();
        press(&mut desk, Act::Section(section));
        who.stand(&mut desk, clock, 0.0);
        let blocks = desk.sheet(Lang::En, clock, 0.0).blocks;
        let line = blocks.iter().find_map(first_line);
        if let Some(act) = line {
            press(&mut desk, act);
            who.stand(&mut desk, clock, 0.0);
            pages.push((format!("{}-line", section.key()), desk));
        }
    }
    for (name, detail) in details() {
        let mut desk = desk();
        press(&mut desk, Act::Open(detail));
        who.stand(&mut desk, clock, 0.0);
        pages.push((name.to_owned(), desk));
    }
    pages
}

fn first_line(block: &Block) -> Option<Act> {
    match block {
        Block::Table(table) => table.rows.iter().find_map(|row| {
            row.opens
                .clone()
                .filter(|act| matches!(act, Act::Open(Detail::Line { .. })))
        }),
        Block::Halves(a, b) => first_line(a).or_else(|| first_line(b)),
        _ => None,
    }
}

/// One of each thing that is looked at closely.
fn details() -> Vec<(&'static str, Detail)> {
    let first = |wanted: AtCentral| match MadeUp::default().answer(&Wanted::Central(wanted)) {
        Ok(Answered::Central(answer)) => match *answer {
            Answer::Accounts { accounts, .. } => accounts.first().map(|of| of.id),
            Answer::AiPlayers { players, .. } => players.first().map(|of| of.account),
            Answer::Reports { reports, .. } => reports.first().map(|of| of.id),
            _ => None,
        },
        _ => None,
    };
    let over = |kind| match MadeUp::default()
        .answer(&Wanted::Gateway(Question::Games(Sought::default())))
    {
        Ok(Answered::Games(page)) => page.games.into_iter().find(|game| game.kind == kind),
        _ => None,
    };
    let account = first(AtCentral::Accounts {
        text: String::new(),
        before: None,
    });
    let report = first(AtCentral::Reports {
        state: None,
        text: String::new(),
        offset: 0,
    });
    let mut details = vec![
        ("one-game", Detail::Table("game-0".into())),
        ("one-ranked-game", Detail::Table(game_id(1))),
        ("one-table", Detail::Table("room-0".into())),
        (
            "one-player",
            Detail::Player("019a0000-0000-7000-8000-000000000001".into()),
        ),
        ("one-set", Detail::Set("arn".into())),
    ];
    for (name, kind) in [
        ("one-finished-game", Played::Room),
        ("one-finished-ranked-game", Played::Ranked),
    ] {
        details.extend(over(kind).map(|game| (name, Detail::Game(Box::new(game)))));
    }
    details.push((
        "one-deck",
        Detail::Deck {
            player: "019a0000-0000-7000-8000-000000000001".into(),
            deck: "01a2b000-0000-700c-800c-000000000001".into(),
        },
    ));
    details.extend(account.map(|id| ("one-account", Detail::Account(id))));
    details.extend(first(AtCentral::AiPlayers).map(|id| ("one-ai-player", Detail::Ai(id))));
    details.extend(report.map(|id| ("one-report", Detail::Report(id))));
    details
}

fn read<T: DeserializeOwned>(answer: Value) -> Result<T, Trouble> {
    serde_json::from_value(answer).map_err(|_| Trouble::Unfit)
}

impl MadeUp {
    /// What the made-up servers answer to `wanted`.
    ///
    /// # Errors
    ///
    /// Where they do not have it: a gateway from before the question, or an
    /// account that is none of Central's administrators.
    pub fn answer(self, wanted: &Wanted) -> Result<Answered, Trouble> {
        Ok(match wanted {
            Wanted::Overview => Answered::Overview(read(self.overview())?),
            Wanted::Live => Answered::Live(read(self.live())?),
            Wanted::Metrics => Answered::Metrics(read(self.metrics())?),
            Wanted::Directory => Answered::Directory(self.directory()),
            Wanted::Gateway(_) if self.older => return Err(Trouble::Missing),
            Wanted::Gateway(question) => {
                let answered = question.answered(of_gateway(question).as_bytes());
                let mut answered = answered.ok_or(Trouble::Unfit)?;
                if let Answered::Server(server) = &mut answered {
                    self.starts.tell(server);
                }
                if let (Question::Log { level, text, .. }, Answered::Log(log)) =
                    (question, &mut answered)
                {
                    let sought = text.to_lowercase();
                    let has = |of: &str| of.to_lowercase().contains(&sought);
                    log.lines.retain(|line| {
                        line.level as u8 <= *level as u8 && (has(&line.said) || has(&line.part))
                    });
                }
                if self.behind {
                    left_behind(&mut answered);
                }
                answered
            }
            Wanted::Central(_) if !self.central => return Err(Trouble::Missing),
            Wanted::Central(AtCentral::Read(read)) => return read.sample(),
            Wanted::Central(AtCentral::File(_, _)) => {
                Answered::File(crate::manage::desk::attachment::File::sample())
            }
            Wanted::Central(asked) => {
                let mut answer = of_central(asked)?;
                if self.between_seasons
                    && let Answer::Seasons { calendar } = &mut answer
                {
                    calendar
                        .ladder
                        .retain(|s| s.ends_at.is_some_and(|end| end <= NOW));
                }
                Answered::Central(Box::new(answer))
            }
        })
    }

    /// Answers everything the page in front asks, until it asks nothing more.
    pub fn stand(self, desk: &mut Desk, clock: Clock, now: f64) {
        for _ in 0..8 {
            let wants = desk.sheet(Lang::En, clock, now).wants;
            let due = desk.due(&wants, now);
            if due.is_empty() {
                return;
            }
            for wanted in due {
                desk.take(&wanted, self.answer(&wanted), now);
            }
        }
    }

    /// Who is here and which tables are open.
    #[expect(clippy::too_many_lines, reason = "one made-up table after another")]
    fn live(self) -> Value {
        let players = self.players;
        let games = players / 3;
        let people: Vec<_> = (0..players)
            .map(|n| {
                let at = (n < games * 2).then(|| game_id(n / 2));
                // A ranked player is here under a pseudonym.
                let ranked = at.is_some() && kind_of(n / 2) == "ranked";
                let (id, handle) = if ranked {
                    (format!("ranked/{}/{}", n / 2, n % 2), None)
                } else {
                    (format!("player-{n}"), Some(handle(n)))
                };
                json!({
                    "id": id, "handle": handle, "guest": n % 7 == 3,
                    "in_lobby": at.is_none(), "playing": at, "waiting": null,
                    "watching": if at.is_none() && n % 4 == 0 { json!(["game-0"]) } else { json!([]) },
                    "since": format!("2026-12-24T{:02}:{:02}:00Z", 9 + n % 9, n * 7 % 60),
                })
            })
            .collect();
        let tables: Vec<_> = (0..games)
            .map(|n| {
                let kind = kind_of(n);
                let seat = |s: usize| {
                    if kind == "ranked" {
                        json!({"kind": "human", "account_id": format!("ranked/{n}/{s}")})
                    } else {
                        json!({"kind": "human", "player": handle(n * 2 + s)})
                    }
                };
                // The first one is the commander game whose lives are told.
                let seats = if n == 0 {
                    json!([seat(0), seat(1), {"kind": "human", "player": handle(players - 1)},
                           {"kind": "ai", "ai": "steady"}])
                } else {
                    json!([seat(0), seat(1)])
                };
                json!({
                    "id": game_id(n), "name": TABLE_NAMES[n % TABLE_NAMES.len()], "state": "playing",
                    "kind": kind, "created_at": "", "spectators": u32::from(n == 0),
                    "started_at": format!("2026-12-24T{:02}:{:02}:00Z", 15 + n % 3, n * 11 % 60),
                    "seats": seats,
                    "formats": if n == 0 { json!(["commander"]) } else { json!([]) },
                })
            })
            .collect();
        // What waits: a room with a free chair, a rematch and a draft.
        let mut tables = tables;
        let seated = |s: usize| json!({"kind": "human", "player": handle(s), "format": "modern"});
        let free = json!({"kind": "human"});
        let house = json!({"kind": "ai", "ai": "steady"});
        let model = json!({"kind": "human", "bridge": "LLM-Merlin"});
        for (id, name, kind, state, seats) in [
            (
                "room-0",
                "Kitchen table",
                "room",
                "waiting",
                json!([seated(0), model, house, free]),
            ),
            (
                "rematch",
                "",
                "room",
                "waiting",
                json!([seated(1), {"kind": "human", "player": "Wanderer-of-the-Long-Road#4821"}]),
            ),
            (
                "draft",
                "A Friday draft whose name is as long as a table may have it",
                "draft",
                "drafting",
                json!([seated(3), {"kind": "ai"}]),
            ),
            ("lab", "Lab table", "lab", "waiting", json!([house, free])),
        ] {
            tables.push(json!({
                "id": id, "name": name, "state": state, "kind": kind,
                "host": seats[0]["player"].clone(), "seats": seats,
                "locked": id == "room-0", "rematch": id == "rematch",
                "opens": (id == "draft").then_some("Dominaria United"),
                "formats": if id == "room-0" { json!(["commander"]) } else { json!([]) },
                "created_at": "2026-12-24T18:18:00Z",
            }));
        }
        let off = self.unwatched;
        let bars: Vec<_> = (0..games)
            .map(|n| {
                let watch = match n % 6 {
                    _ if off => json!("switched_off"),
                    2 => json!("before_update"),
                    3 | 5 => json!("own_rules"),
                    _ => json!(null),
                };
                let close = match n {
                    4 => json!("seated"),
                    _ if matches!(n % 6, 3 | 5) => json!("own_rules"),
                    _ => json!(null),
                };
                json!({"id": game_id(n), "watch": watch, "close": close})
            })
            .collect();
        let bars: Vec<_> = bars
            .into_iter()
            .chain(["room-0", "rematch", "draft", "lab"].map(|id| {
                let close = (id == "lab").then_some("not_playing");
                json!({"id": id, "watch": "not_playing", "close": close})
            }))
            .collect();
        json!({
            "at": "2026-12-24T18:30:00Z", "players": people, "tables": tables, "acts": bars,
            "agents": [{"name": "engine-1", "local": true, "capacity": 64, "games": games,
                        "cores": 8, "cpu": 0.31, "mem_total": 33_554_432_000_u64,
                        "mem_used": 9_800_000_000_u64}],
        })
    }

    /// The counts.
    fn overview(self) -> Value {
        let players = self.players;
        let games = players / 3;
        json!({
            "role": if self.central { "central" } else { "gateway" },
            "orders": "all",
            "stats": {
                "gateway": {"name": "Baylee Test Gateway",
                            "version": "0.5.2", "commit": "", "build": "9001", "uptime_secs": 273_000},
                "accounts": {"registered": 1284, "created": {"today_utc": 7, "last_7d": 61}},
                "guests": {"live": 19},
                "online": {"players": players, "in_lobby": players - games * 2, "seated": games * 2},
                "games": {"running": games, "waiting": 3,
                          "started": {"today_utc": 96, "last_7d": 702},
                          "finished_since": {"today_utc": 88, "last_7d": 660}},
                "agents": {"connected": 1, "capacity": 64, "games": games},
            },
        })
    }

    /// What the machine measured.
    #[expect(clippy::cast_precision_loss, reason = "made-up measurements")]
    fn metrics(self) -> Value {
        let players = self.players;
        let games = players / 3;
        let wave = |at: usize, low: f64, high: f64| {
            let slow = (at as f64 / 90.0).sin() * 0.5 + 0.5;
            let fast = (at as f64 / 11.0).sin() * 0.5 + 0.5;
            low + (high - low) * (slow * 0.7 + fast * 0.3)
        };
        let column =
            |low: f64, high: f64| -> Vec<f64> { (0..720).map(|at| wave(at, low, high)).collect() };
        let used: Vec<_> = (0..games)
            .map(|n| {
                json!({"game_id": game_id(n), "pid": n, "cpu": wave(n * 50, 0.01, 0.4),
                       "rss": 90_000_000 + n * 7_300_000})
            })
            .collect();
        let passed: Vec<_> = (0..games)
            .map(|n| {
                json!({"game_id": game_id(n), "frames": 2.0, "bytes": 900.0,
                       "answer_ms": wave(n * 70, 2.0, 60.0)})
            })
            .collect();
        json!({
            "keep": 720, "cores": 8,
            "host": {"mem_total": 33_554_432_000_u64, "disk_total": 512_000_000_000_u64,
                     "db_size": 1_430_000_000_u64},
            "now": {
                "cpu": 0.34, "mem_used": 12_400_000_000_u64, "disk_used": 148_000_000_000_u64,
                "net_in": 214_000.0, "net_out": 1_630_000.0, "sockets": players * 3,
                "requests": 6.4, "frames": 38.0, "gateway_cpu": 0.07,
                "gateway_rss": 184_000_000_u64, "db_ms": 0.8, "db_busy": 1, "answer_ms": 11.0,
                "games": used, "relay": passed,
            },
            "history": {
                "at": (0..720_u64).map(|n| 1_790_000_000 + n * 5).collect::<Vec<_>>(),
                "cpu": column(0.12, 0.62), "mem_used": column(9.0e9, 14.0e9),
                "gateway_cpu": column(0.02, 0.11), "gateway_rss": column(1.5e8, 1.9e8),
                "db_ms": column(0.4, 1.6), "answer_ms": column(4.0, 31.0),
            },
        })
    }

    /// The gateways of Central's list.
    fn directory(self) -> Vec<Listed> {
        let count = |count: usize| u32::try_from(count).unwrap_or(u32::MAX);
        let games = self.players / 3;
        ["Baylee Test Gateway", "Northern Lights", "Quiet Corner"]
            .iter()
            .enumerate()
            .map(|(n, name)| Listed {
                name: (*name).to_owned(),
                origin: format!("https://gateway-{n}.example"),
                version: "0.4.3".into(),
                online: n != 2,
                counts: (n == 0).then(|| (count(self.players), 3, count(games))),
            })
            .collect()
    }
}

/// What everybody is called.
fn handle(n: usize) -> String {
    format!("{}#{:04}", NAMES[n % NAMES.len()], 1000 + n)
}

/// What sort of table the made-up game `n` is.
const fn kind_of(n: usize) -> &'static str {
    ["room", "ranked", "room", "adventure", "room", "tower"][n % 6]
}

/// Its id. Central is asked for ranked games by theirs, so those have a real
/// one.
fn game_id(n: usize) -> String {
    if kind_of(n) == "ranked" {
        format!("019b0000-0000-7000-8000-{n:012x}")
    } else {
        format!("game-{n}")
    }
}

/// Who sits in the ranked games `asked` about: two people, or a person and an
/// AI player.
fn seated(asked: &[Id], games: &mut Vec<Seated>) {
    let made_up = std::mem::take(games);
    for (id, game) in asked.iter().zip(made_up.iter().cycle()) {
        games.push(Seated {
            game: *id,
            ..game.clone()
        });
    }
}

/// A release the gateway's own program is too old for, as its page and its
/// notice have it.
fn left_behind(answered: &mut Answered) {
    const VERSION: &str = "0.5.3";
    match answered {
        Answered::Server(server) => {
            let said = format!("{VERSION} needs a newer gateway program");
            for part in &mut server.parts {
                if part.part == "updates" {
                    part.say = Some(said.clone());
                }
            }
            if let Some(updates) = &mut server.updates {
                updates.available = Some(VERSION.into());
                updates.trouble = Some(UpdateTrouble::Program);
                updates.result = Some(said);
            }
        }
        Answered::Today(today) => today.notices.push(Notice {
            rule: Rule::UpdateProgram,
            object: Some(VERSION.into()),
            since: Some("2026-12-24T12:00:00Z".into()),
            ..Notice::default()
        }),
        _ => {}
    }
}

const fn of_gateway(question: &Question) -> &'static str {
    match question {
        Question::Statistics { .. } => STATISTICS,
        Question::CardUse { .. } => CARD_USE,
        Question::WantedCards { .. } => WANTED_CARDS,
        Question::Balance { .. } => BALANCE,
        Question::People { .. } => PEOPLE,
        Question::Connections { .. } => CONNECTIONS,
        Question::AiResults { .. } => AI_RESULTS,
        Question::Modes { .. } => MODES,
        Question::Games(_) => GAMES,
        Question::Players { .. } => PLAYERS,
        Question::GameDecks { .. } => GAME_DECKS,
        Question::Player { .. } => PLAYER,
        Question::PlayerDecks { .. } => PLAYER_DECKS,
        Question::Cards { .. } => CARDS,
        Question::Blocks { .. } => BLOCKS,
        Question::Sets => SETS,
        Question::Set { .. } => SET,
        Question::Announcements => ANNOUNCEMENTS,
        Question::Tables => TABLES,
        Question::Server { .. } => SERVER,
        Question::Machine => MACHINE,
        Question::Database => DATABASE,
        Question::Today { .. } => TODAY,
        // It is one page long.
        Question::Log {
            before: Some(_), ..
        } => "{}",
        Question::Log { before: None, .. } => LOG,
        Question::Errors { .. } => ERRORS,
        Question::Settings => SETTINGS,
        Question::Orders { .. } => ORDERS,
    }
}

fn of_central(asked: &AtCentral) -> Result<Answer, Trouble> {
    let text = match asked {
        AtCentral::Overview => central::OVERVIEW,
        AtCentral::Statistics(_) => central::STATISTICS,
        AtCentral::Countries => central::COUNTRIES,
        AtCentral::Games { .. } | AtCentral::AccountGames { .. } => central::GAMES,
        AtCentral::Seated(_) => central::SEATED,
        AtCentral::Accounts { .. } => central::ACCOUNTS,
        AtCentral::Account(_) => central::ACCOUNT,
        AtCentral::AiPlayers => central::AI_PLAYERS,
        AtCentral::AiSettings => central::AI_SETTINGS,
        AtCentral::Seasons => central::SEASONS,
        AtCentral::Reports { .. } => central::REPORTS,
        AtCentral::Report(_) => central::REPORT,
        AtCentral::Gateways { .. } => central::GATEWAYS,
        AtCentral::Audit { .. } => central::AUDIT,
        AtCentral::Ladder(_) => central::LADDER,
        AtCentral::AiResults(_) => central::AI_RESULTS,
        AtCentral::Challenges(_) => central::CHALLENGES,
        AtCentral::ChatHealth(_) => central::CHAT_HEALTH,
        AtCentral::Read(_) | AtCentral::File(..) => return Err(Trouble::Missing),
    };
    let mut answer: Answer = serde_json::from_str(text).map_err(|_| Trouble::Unfit)?;
    if let AtCentral::Report(id) = asked
        && let Answer::Reports { reports, .. } =
            serde_json::from_str(central::REPORTS).map_err(|_| Trouble::Unfit)?
        && let Some(report) = reports.into_iter().find(|r| r.id == *id && r.notes == 0)
    {
        return Ok(Answer::Report {
            report: Box::new(crate::manage::central::ReportPage {
                text: report.excerpt.clone(),
                report,
                ..Default::default()
            }),
        });
    }
    if let (AtCentral::Statistics(days), Answer::Statistics { statistics }) = (asked, &mut answer) {
        reach_back(statistics, i64::from(*days));
    }
    if let (AtCentral::Seated(asked), Answer::Seated { games, .. }) = (asked, &mut answer) {
        seated(asked, games);
    }
    Ok(answer)
}

/// The made-up statistics hold a month; asked for more days, they hold the
/// same month again before it, a little weaker.
fn reach_back(sums: &mut Statistics, days: i64) {
    const MONTH: i64 = 30;
    if days <= MONTH {
        return;
    }
    let weaker = |count: u64| count - count / 6;
    for day in sums.new_accounts.clone() {
        sums.new_accounts.push(DayCount {
            day: day.day - MONTH,
            count: weaker(day.count),
        });
    }
    for day in sums.games.clone() {
        sums.games.push(GameDay {
            day: day.day - MONTH,
            finished: weaker(day.finished),
            void: day.void,
            fill_in: day.fill_in,
            carousel: weaker(day.carousel),
            ..day
        });
    }
    sums.first_day -= days - MONTH;
}
