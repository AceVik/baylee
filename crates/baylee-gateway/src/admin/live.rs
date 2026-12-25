//! `GET /admin/live`: who is here now and at which table, read out of this
//! gateway's memory and named from the store.

use axum::extract::State;
use axum::response::Json;
use serde::Serialize;
use time::OffsetDateTime;

use super::{Admin, Refusal, db_failed, iso, iso_secs};
use crate::lobby::LobbyGame;
use crate::routes::draft::Shown;

/// How many people and tables an answer lists at most.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Most {
    pub(crate) players: usize,
    pub(crate) tables: usize,
}

impl Most {
    /// The console's answer, which its own machine alone asks for.
    const ALL: Self = Self {
        players: usize::MAX,
        tables: usize::MAX,
    };
}

/// What an answer does not list, counted.
/// @openapi
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub(crate) struct Unlisted {
    /// @description How many people are here beside `players`.
    pub(crate) more_players: usize,
    /// @description How many tables there are beside `tables`: the running
    /// games that began first.
    pub(crate) more_tables: usize,
}

/// Where an account is, as far as this gateway's memory says.
#[derive(Default)]
struct Whereabouts {
    /// A lobby socket is open.
    lobby: bool,
    /// Since when a socket of it has been open without a break.
    since: Option<u64>,
    /// The running games it follows as a spectator everybody is told of.
    watching: Vec<String>,
    /// In a chair of a running game, and which.
    playing: Option<String>,
    /// In a chair of a room still waiting, and which.
    waiting: Option<String>,
}

/// What a table is, as an administrator tells them apart.
/// @openapi enum: [room, ranked, adventure, challenge, tower, lab, draft]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum TableKind {
    /// A room of the lobby.
    Room,
    /// A ranked duel, whose players Central names for the match alone.
    Ranked,
    /// An encounter of the Adventure.
    Adventure,
    /// A Daily or Weekly challenge.
    Challenge,
    /// A Tower run.
    Tower,
    /// A table of the evaluation lab.
    Lab,
    /// A draft, from its waiting room to its last match.
    Draft,
}

impl TableKind {
    pub(crate) fn of(game: &LobbyGame) -> Self {
        if game.ranked.is_some() {
            Self::Ranked
        } else if game.world.is_some() {
            Self::Adventure
        } else if game.is_tower() {
            Self::Tower
        } else if game.challenge.is_some() {
            Self::Challenge
        } else if game.lab.is_some() {
            Self::Lab
        } else {
            Self::Room
        }
    }

    /// The word the store and the answers call it by.
    pub(crate) const fn key(self) -> &'static str {
        match self {
            Self::Room => "room",
            Self::Ranked => "ranked",
            Self::Adventure => "adventure",
            Self::Challenge => "challenge",
            Self::Tower => "tower",
            Self::Lab => "lab",
            Self::Draft => "draft",
        }
    }
}

/// How far a table is.
/// @openapi enum: [waiting, drafting, playing]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum TableState {
    /// It waits for players.
    Waiting,
    /// A draft that has begun: packs, decks and the matches between them.
    Drafting,
    /// It is being played.
    Playing,
}

/// A chair as the live view shows it, before names are known.
struct ChairNow {
    seat: usize,
    kind: crate::lobby::SeatKind,
    ai: Option<String>,
    account: Option<String>,
    delegate: Option<(String, String)>,
    /// What the room's listing says of a hosted model here, or `null`.
    hosted: serde_json::Value,
    deck: String,
    format: Option<String>,
    ready: bool,
    team: Option<u8>,
}

/// A table as the live view shows it, before names are known.
#[expect(
    clippy::struct_excessive_bools,
    reason = "a table's facts the console shows side by side"
)]
struct TableNow {
    id: String,
    name: String,
    state: TableState,
    host: Option<String>,
    created_at: u64,
    started_at: Option<u64>,
    kind: TableKind,
    spectators: u32,
    locked: bool,
    rematch: bool,
    formats: Vec<String>,
    opens: Option<String>,
    decide_secs: u32,
    engine: bool,
    engine_local: bool,
    agent: Option<String>,
    chairs: Vec<ChairNow>,
}

/// Somebody in a chair: whose account, at which table, and whether it is being
/// played.
struct Sitter {
    account: String,
    game: String,
    playing: bool,
}

/// What the lobby and the drafts hold now, copied out under their locks: the
/// first `most` tables, how many more there are, and who sits at any of them.
fn tables_now(app: &crate::AppState, most: usize) -> (Vec<TableNow>, usize, Vec<Sitter>) {
    let agent_names: std::collections::HashMap<String, String> = app
        .agents
        .lock()
        .connected
        .iter()
        .map(|(id, agent)| (id.clone(), agent.name.clone()))
        .collect();
    let drafts = app.drafts.shown();
    let mut now = first(&app.lobby.lock(), &agent_names, most);
    with_drafts(&mut now, &drafts, most);
    now
}

/// Puts `drafts` among the lobby's tables, in the same order and up to the same
/// `most`.
fn with_drafts(
    (tables, more, sitters): &mut (Vec<TableNow>, usize, Vec<Sitter>),
    drafts: &[Shown],
    most: usize,
) {
    for draft in drafts {
        // Whoever plays one of its matches sits there as well.
        sitters.extend(draft.players.iter().flatten().map(|account| Sitter {
            account: account.clone(),
            game: draft.id.clone(),
            playing: false,
        }));
    }
    tables.extend(drafts.iter().map(draft_now));
    tables.sort_by(|a, b| {
        a.state
            .cmp(&b.state)
            .then(b.created_at.cmp(&a.created_at))
            .then(a.id.cmp(&b.id))
    });
    *more += tables.len().saturating_sub(most);
    tables.truncate(most);
}

fn draft_now(draft: &Shown) -> TableNow {
    TableNow {
        id: draft.id.clone(),
        name: draft.name.clone(),
        state: if draft.started {
            TableState::Drafting
        } else {
            TableState::Waiting
        },
        // The first chair deals.
        host: draft.players.first().cloned().flatten(),
        created_at: draft.created,
        started_at: None,
        kind: TableKind::Draft,
        spectators: 0,
        locked: draft.locked,
        rematch: false,
        formats: Vec::new(),
        opens: draft.opens.clone(),
        decide_secs: 0,
        engine: false,
        engine_local: false,
        agent: None,
        chairs: (0..draft.chairs)
            .map(|seat| {
                let player = draft.players.get(seat);
                let house = player.is_some_and(Option::is_none);
                ChairNow {
                    seat,
                    kind: if house {
                        crate::lobby::SeatKind::Ai
                    } else {
                        crate::lobby::SeatKind::Human
                    },
                    ai: None,
                    account: player.cloned().flatten(),
                    delegate: None,
                    hosted: serde_json::Value::Null,
                    deck: String::new(),
                    format: None,
                    ready: true,
                    team: None,
                }
            })
            .collect(),
    }
}

/// [`tables_now`] of `lobby`, naming its agents by `agent_names`.
fn first(
    lobby: &crate::lobby::Lobby,
    agent_names: &std::collections::HashMap<String, String>,
    most: usize,
) -> (Vec<TableNow>, usize, Vec<Sitter>) {
    let mut games: Vec<&LobbyGame> = lobby.waiting().chain(lobby.running()).collect();
    let playing = |game: &LobbyGame| game.state == crate::lobby::LobbyState::Playing;
    // Waiting rooms first, then the newest; the id breaks a tie.
    games.sort_by(|a, b| {
        playing(a)
            .cmp(&playing(b))
            .then(b.created_at.cmp(&a.created_at))
            .then(a.id.cmp(&b.id))
    });
    let sitters = games
        .iter()
        .flat_map(|game| game.seats.iter().map(move |seat| (game, seat)))
        .filter_map(|(game, seat)| {
            let account = seat
                .account_id
                .as_ref()
                .or_else(|| seat.delegate.as_ref().map(|d| &d.by))?;
            Some(Sitter {
                account: account.clone(),
                game: game.id.clone(),
                playing: playing(game),
            })
        })
        .collect();
    let more = games.len().saturating_sub(most);
    games.truncate(most);
    let tables = games
        .into_iter()
        .map(|game| TableNow {
            id: game.id.clone(),
            name: game.name.clone(),
            state: if playing(game) {
                TableState::Playing
            } else {
                TableState::Waiting
            },
            host: game.host.clone(),
            created_at: game.created_at,
            started_at: game.started_at,
            kind: TableKind::of(game),
            spectators: game.watching,
            locked: game.password_hash.is_some(),
            rematch: game.parent.is_some(),
            formats: game
                .rules
                .formats
                .iter()
                .map(|one| one.format.clone())
                .collect(),
            opens: None,
            decide_secs: game.house_rules.decision_timeout_secs,
            engine: game.engine.is_some(),
            engine_local: game.engine_local,
            agent: game
                .agent_id
                .as_ref()
                .map(|id| agent_names.get(id).cloned().unwrap_or_else(|| id.clone())),
            chairs: game
                .seats
                .iter()
                .map(|seat| ChairNow {
                    seat: seat.seat,
                    kind: seat.kind,
                    ai: seat.ai.clone(),
                    account: seat.account_id.clone(),
                    delegate: seat
                        .delegate
                        .as_ref()
                        .map(|d| (d.name.clone(), d.by.clone())),
                    hosted: crate::seathost::chair_json(seat),
                    deck: seat.deck_name.clone(),
                    format: seat.deck.as_ref().map(|d| d.format.clone()),
                    ready: game.seat_ready(seat),
                    team: seat.team,
                })
                .collect(),
        })
        .collect();
    (tables, more, sitters)
}

/// `GET /admin/live`: who is here now and at which table, by handle.
///
/// @route GET /admin/live
/// @scope admin
/// @summary Who is here now, and at which table
/// @description Every account with a lobby socket open or a chair at a
/// table, by handle; the waiting rooms, the drafts and the running games, each
/// newest first, with their chairs; and the engine agents connected.
/// @tag Admin
/// @security `adminToken`
/// @server <http://127.0.0.1:28767> "The admin listener (loopback only)"
/// @return 401: `$ErrorBody` "The bearer token is neither `BAYLEE_ADMIN_TOKEN` nor a live Central admin session"
/// @return 403: `$ErrorBody` "A browser's request (`Origin`, `Sec-Fetch-Site` or `Sec-Fetch-Mode`) or a `Host` that is not this machine, refused before the token is read"
/// @return 429: `$ErrorBody` "Ten wrong tokens in five minutes, or 600 requests in a minute; the right token is refused too until the window passes"
/// @return-header 429 Retry-After: u64 "Seconds to wait: 300"
/// @return 503: `$ErrorBody` "The gateway's database is unavailable"
pub(crate) async fn live(State(console): State<Admin>) -> Result<Json<ConsoleLive>, Refusal> {
    let (live, _) = live_now(&console.app, Most::ALL).await?;
    Ok(Json(live))
}

/// Who is here now and at which table, up to `most`, and how many more.
///
/// An administrator who follows a game unseen is in none of it.
pub(crate) async fn live_now(
    app: &crate::AppState,
    most: Most,
) -> Result<(ConsoleLive, Unlisted), Refusal> {
    let (tables, more_tables, sitters) = tables_now(app, most.tables);
    let mut whereabouts: std::collections::BTreeMap<String, Whereabouts> = app
        .presence
        .since()
        .into_iter()
        .map(|(id, since)| {
            (
                id,
                Whereabouts {
                    lobby: true,
                    since: Some(since),
                    ..Whereabouts::default()
                },
            )
        })
        .collect();
    for (id, games) in app.social.watching.lock().iter() {
        let at = whereabouts.entry(id.clone()).or_default();
        at.watching = games.keys().cloned().collect();
    }
    for sitter in sitters {
        let at = whereabouts.entry(sitter.account).or_default();
        if sitter.playing {
            at.playing = Some(sitter.game);
        } else {
            at.waiting = Some(sitter.game);
        }
    }
    // Whom a ranked match names for itself alone is nobody's account here.
    let accounts: Vec<(uuid::Uuid, &String, &Whereabouts)> = whereabouts
        .iter()
        .filter_map(|(id, at)| Some((uuid::Uuid::parse_str(id).ok()?, id, at)))
        .collect();
    let more_players = accounts.len().saturating_sub(most.players);
    let listed = &accounts[..accounts.len() - more_players];
    let mut wanted: Vec<uuid::Uuid> = listed.iter().map(|(account, ..)| *account).collect();
    wanted.extend(
        tables
            .iter()
            .filter_map(|t| t.host.as_deref())
            .filter_map(|id| uuid::Uuid::parse_str(id).ok()),
    );
    wanted.sort_unstable();
    wanted.dedup();
    let names: std::collections::HashMap<String, baylee_db::console::Named> =
        baylee_db::console::named(&app.db, &wanted)
            .await
            .map_err(|e| db_failed(&e))?
            .into_iter()
            .map(|(id, named)| (id.to_string(), named))
            .collect();
    let handle = |id: &str| {
        names
            .get(id)
            .map(|n| crate::handle::handle(&n.display_name, n.tag))
    };
    let guest = |id: &str| names.get(id).map(|n| n.guest);

    let players: Vec<LivePlayer> = listed
        .iter()
        .filter(|(_, id, _)| names.contains_key(*id))
        .map(|(_, id, at)| LivePlayer {
            id: (*id).clone(),
            handle: handle(id),
            guest: guest(id),
            in_lobby: at.lobby,
            playing: at.playing.clone(),
            waiting: at.waiting.clone(),
            watching: at.watching.clone(),
            since: at.since.map(iso_secs),
        })
        .collect();
    let tables: Vec<LiveTable> = tables
        .iter()
        .map(|t| table_json(t, &handle, &guest))
        .collect();
    let live = ConsoleLive {
        at: iso(OffsetDateTime::now_utc()),
        players,
        tables,
        agents: agent_list(app),
    };
    let more = Unlisted {
        more_players,
        more_tables,
    };
    Ok((live, more))
}

/// `GET /admin/live`.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ConsoleLive {
    /// @description When it was read, RFC 3339 in UTC.
    /// @openapi format: date-time
    pub(crate) at: String,
    /// @description Every account with a lobby socket open or a chair at a
    /// waiting or running table.
    pub(crate) players: Vec<LivePlayer>,
    /// @description The waiting rooms and waiting drafts first, then the drafts
    /// that have begun, then the running games, each newest first.
    pub(crate) tables: Vec<LiveTable>,
    /// @description The engine agents connected now, by id.
    pub(crate) agents: Vec<LiveAgent>,
}

/// An account that is here now.
/// @openapi
#[derive(Serialize)]
pub(crate) struct LivePlayer {
    /// @description The account's id.
    /// @openapi format: uuid
    id: String,
    /// @description Its handle, `Name#tag`.
    handle: Option<String>,
    /// @description Whether it is a guest.
    guest: Option<bool>,
    /// @description Whether a lobby socket of it is open.
    in_lobby: bool,
    /// @description The id of the running game it sits in, or `null`.
    playing: Option<String>,
    /// @description The id of the waiting room or the draft it sits in, or
    /// `null`.
    waiting: Option<String>,
    /// @description The running games it follows as a spectator.
    watching: Vec<String>,
    /// @description Since when it has had a socket open here without a break,
    /// RFC 3339 in UTC; `null` for one that is only seated.
    since: Option<String>,
}

/// A table of the live view.
/// @openapi
#[expect(
    clippy::struct_excessive_bools,
    reason = "a table's facts the console shows side by side"
)]
#[derive(Serialize)]
pub(crate) struct LiveTable {
    /// @description The game's id, or the draft's.
    pub(crate) id: String,
    /// @description The room's name, or the draft's.
    name: String,
    /// @description Whether it waits for players, is a draft that has begun,
    /// or is being played.
    state: TableState,
    /// @description The host's handle, or `null`.
    host: Option<String>,
    /// @description The host's account id, or `null`.
    host_id: Option<String>,
    /// @description When the room was opened, RFC 3339 in UTC.
    /// @openapi format: date-time
    created_at: String,
    /// @description When play began, RFC 3339 in UTC; `null` while it waits.
    /// @openapi format: date-time
    started_at: Option<String>,
    /// @description What kind of table it is.
    pub(crate) kind: TableKind,
    /// @description How many spectators the players are told of.
    spectators: u32,
    /// @description Whether the room has a password (never what).
    locked: bool,
    /// @description Whether it is a rematch of an earlier game.
    rematch: bool,
    /// @description The formats the host admits, by Scryfall's keys, in the
    /// host's order; empty for a table that goes by its decks, and for a draft.
    formats: Vec<String>,
    /// @description What a draft opens, by its English name; `null` for a cube,
    /// for packs of every card, and for every other table.
    opens: Option<String>,
    /// @description Seconds a player has for each decision.
    decide_secs: u32,
    /// @description Whether its engine is attached.
    engine: bool,
    /// @description Whether its engine runs on this machine.
    engine_local: bool,
    /// @description The engine agent running it, by name (its id when the
    /// agent is gone), or `null`.
    agent: Option<String>,
    /// @description Its chairs.
    seats: Vec<LiveSeat>,
}

/// A chair of a table in the live view.
/// @openapi
#[derive(Serialize)]
pub(crate) struct LiveSeat {
    /// @description The chair's number.
    seat: usize,
    /// @description Whether the chair is for a person or the house AI.
    kind: crate::lobby::SeatKind,
    /// @description The house AI's profile, `null` for a person's chair.
    ai: Option<String>,
    /// @description The account in it, or that handed it to a seat bridge;
    /// `null` for none.
    account_id: Option<String>,
    /// @description The handle of the account in it, or `null`.
    player: Option<String>,
    /// @description Whether that account is a guest.
    guest: Option<bool>,
    /// @description The name a seat bridge sits under (`LLM-…`), or
    /// `null`.
    bridge: Option<String>,
    /// @description The handle of the account that handed the chair to the
    /// bridge, or `null`.
    bridged_by: Option<String>,
    /// @description The hosted model ordered for this chair, or `null`.
    /// @openapi
    /// ```yaml
    /// type: [object, 'null']
    /// properties:
    ///   profile: { type: string }
    ///   label: { type: string }
    ///   vendor: { type: string }
    ///   model: { type: string }
    ///   state: { type: string, enum: [starting, ready, failed] }
    ///   note: { type: [string, 'null'] }
    /// ```
    hosted: serde_json::Value,
    /// @description The deck's name.
    deck: String,
    /// @description The deck's format, or `null`.
    format: Option<String>,
    /// @description Whether the chair is ready.
    ready: bool,
    /// @description The chair's team, `null` for none.
    team: Option<u8>,
}

/// An engine agent in the live view.
/// @openapi
#[derive(Serialize)]
pub(crate) struct LiveAgent {
    /// @description The agent's id.
    id: String,
    /// @description Its name (`BAYLEE_AGENT_NAME`).
    name: String,
    /// @description Whether it came in on this machine's unix socket.
    local: bool,
    /// @description How many games it may run at once; `0` for no bound.
    capacity: u32,
    /// @description How many it runs.
    games: usize,
    /// @description Its machine's cores; `null` where the agent does not
    /// measure, as one on the gateway's own Linux machine, which the
    /// gateway's own numbers describe.
    cores: Option<u32>,
    /// @description The share of them that is busy, 0 to 1.
    cpu: Option<f64>,
    /// @description Its machine's memory in bytes.
    mem_total: Option<u64>,
    /// @description Bytes of it in use.
    mem_used: Option<u64>,
}

/// One table of the live view, its chairs named by `handle`.
fn table_json(
    t: &TableNow,
    handle: &impl Fn(&str) -> Option<String>,
    guest: &impl Fn(&str) -> Option<bool>,
) -> LiveTable {
    let seats: Vec<LiveSeat> = t
        .chairs
        .iter()
        .map(|c| {
            let sitter = c
                .account
                .as_deref()
                .or_else(|| c.delegate.as_ref().map(|(_, by)| by.as_str()));
            LiveSeat {
                seat: c.seat,
                kind: c.kind,
                ai: c.ai.clone(),
                account_id: sitter.map(str::to_owned),
                player: c.account.as_deref().and_then(handle),
                guest: sitter.and_then(guest),
                bridge: c.delegate.as_ref().map(|(name, _)| name.clone()),
                bridged_by: c.delegate.as_ref().and_then(|(_, by)| handle(by)),
                hosted: c.hosted.clone(),
                deck: c.deck.clone(),
                format: c.format.clone(),
                ready: c.ready,
                team: c.team,
            }
        })
        .collect();
    LiveTable {
        id: t.id.clone(),
        name: t.name.clone(),
        state: t.state,
        host: t.host.as_deref().and_then(handle),
        host_id: t.host.clone(),
        created_at: iso_secs(t.created_at),
        started_at: t.started_at.map(iso_secs),
        kind: t.kind,
        spectators: t.spectators,
        locked: t.locked,
        rematch: t.rematch,
        formats: t.formats.clone(),
        opens: t.opens.clone(),
        decide_secs: t.decide_secs,
        engine: t.engine,
        engine_local: t.engine_local,
        agent: t.agent.clone(),
        seats,
    }
}

/// The agents connected now, one row each.
fn agent_list(app: &crate::AppState) -> Vec<LiveAgent> {
    let agents = app.agents.lock();
    let mut list: Vec<_> = agents.connected.iter().collect();
    list.sort_by(|a, b| a.0.cmp(b.0));
    list.into_iter()
        .map(|(id, agent)| {
            let used = agent.fresh_usage();
            LiveAgent {
                id: id.clone(),
                name: agent.name.clone(),
                local: agent.local,
                capacity: agent.capacity,
                games: agent.games.len(),
                cores: used.map(|u| u.cores),
                cpu: used.and_then(|u| u.cpu).map(f64::from),
                mem_total: used.map(|u| u.mem_total),
                mem_used: used.map(|u| u.mem_used),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lobby::{LobbySeat, LobbyState, SeatKind};

    /// Past the bound a table is counted and not copied, and whoever sits there
    /// is here all the same.
    #[test]
    fn the_newest_tables_are_listed_and_the_others_counted() {
        let mut lobby = crate::lobby::Lobby::default();
        for (id, created_at, playing) in [
            ("old", 1, true),
            ("new", 3, true),
            ("room", 2, false),
            ("newer", 4, true),
        ] {
            let mut game = LobbyGame::blank(id.into(), created_at);
            if playing {
                game.state = LobbyState::Playing;
            }
            let mut seat = LobbySeat::open(0);
            seat.account_id = Some(format!("{id}-player"));
            game.seats = vec![seat];
            lobby.games.insert(id.into(), game);
        }
        let listed = |most| {
            let (tables, more, sitters) = first(&lobby, &std::collections::HashMap::new(), most);
            let ids: Vec<_> = tables.into_iter().map(|table| table.id).collect();
            let mut here: Vec<_> = sitters.into_iter().map(|sitter| sitter.game).collect();
            here.sort_unstable();
            assert_eq!(here, ["new", "newer", "old", "room"]);
            (ids.join(" "), more)
        };
        assert_eq!(listed(3), ("room newer new".to_owned(), 1));

        // The drafts stand among them: those that wait, then those that began.
        let draft = |id: &str, created, started| Shown {
            id: id.into(),
            name: "Friday".into(),
            locked: true,
            started,
            created,
            opens: None,
            chairs: 3,
            players: vec![Some(format!("{id}-player")), None],
        };
        let drafts = [draft("late", 9, true), draft("open", 1, false)];
        let with = |most| {
            let mut now = first(&lobby, &std::collections::HashMap::new(), most);
            with_drafts(&mut now, &drafts, most);
            now
        };
        let (tables, more, sitters) = with(4);
        let ids: Vec<_> = tables.iter().map(|table| table.id.as_str()).collect();
        assert_eq!(
            (ids.join(" "), more),
            ("room open late newer".to_owned(), 2)
        );
        assert_eq!(sitters.len(), 6, "whoever drafts is here as well");
        let late = &tables[2];
        assert_eq!(
            (late.kind, late.state),
            (TableKind::Draft, TableState::Drafting)
        );
        assert!(late.locked);
        let chairs: Vec<_> = late
            .chairs
            .iter()
            .map(|chair| (chair.kind, chair.account.is_some()))
            .collect();
        assert_eq!(
            chairs,
            [
                (SeatKind::Human, true),
                (SeatKind::Ai, false),
                (SeatKind::Human, false)
            ]
        );
        assert_eq!(
            listed(Most::ALL.tables),
            ("room newer new old".to_owned(), 0)
        );
    }
}
