//! `GET /admin/live`: who is here now and at which table, read out of this
//! gateway's memory and named from the store.

use axum::extract::State;
use axum::response::Json;
use serde::Serialize;
use time::OffsetDateTime;

use super::{Admin, Refusal, db_failed, iso, iso_secs};

/// Where an account is, as far as this gateway's memory says.
#[derive(Default)]
struct Whereabouts {
    /// A lobby socket is open.
    lobby: bool,
    /// In a chair of a running game, and which.
    playing: Option<String>,
    /// In a chair of a room still waiting, and which.
    waiting: Option<String>,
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
    playing: bool,
    host: Option<String>,
    created_at: u64,
    locked: bool,
    rematch: bool,
    decide_secs: u32,
    engine: bool,
    engine_local: bool,
    agent: Option<String>,
    chairs: Vec<ChairNow>,
}

/// What the lobby holds now, copied out under its lock.
fn tables_now(app: &crate::AppState) -> Vec<TableNow> {
    let agent_names: std::collections::HashMap<String, String> = app
        .agents
        .lock()
        .connected
        .iter()
        .map(|(id, agent)| (id.clone(), agent.name.clone()))
        .collect();
    let lobby = app.lobby.lock();
    let mut tables: Vec<TableNow> = lobby
        .waiting()
        .chain(lobby.running())
        .map(|game| TableNow {
            id: game.id.clone(),
            name: game.name.clone(),
            playing: game.state == crate::lobby::LobbyState::Playing,
            host: game.host.clone(),
            created_at: game.created_at,
            locked: game.password_hash.is_some(),
            rematch: game.parent.is_some(),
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
    // Waiting rooms first, then the newest; the id breaks a tie.
    tables.sort_by(|a, b| {
        a.playing
            .cmp(&b.playing)
            .then(b.created_at.cmp(&a.created_at))
            .then(a.id.cmp(&b.id))
    });
    tables
}

/// `GET /admin/live`: who is here now and at which table, by handle.
///
/// @route GET /admin/live
/// @scope admin
/// @summary Who is here now, and at which table
/// @description Every account with a lobby socket open or a chair at a
/// table, by handle; the waiting rooms and then the running games, newest
/// first, with their chairs; and the engine agents connected.
/// @tag Admin
/// @security `adminToken`
/// @server <http://127.0.0.1:28767> "The admin listener (loopback only)"
/// @return 401: `$ErrorBody` "The bearer token is neither `BAYLEE_ADMIN_TOKEN` nor a live Central admin session"
/// @return 403: `$ErrorBody` "A browser's request (`Origin`, `Sec-Fetch-Site` or `Sec-Fetch-Mode`) or a `Host` that is not this machine, refused before the token is read"
/// @return 429: `$ErrorBody` "Ten wrong tokens in five minutes, or 600 requests in a minute; the right token is refused too until the window passes"
/// @return-header 429 Retry-After: u64 "Seconds to wait: 300"
/// @return 503: `$ErrorBody` "The gateway's database is unavailable"
pub(crate) async fn live(State(console): State<Admin>) -> Result<Json<ConsoleLive>, Refusal> {
    let app = &console.app;
    let tables = tables_now(app);
    let mut whereabouts: std::collections::BTreeMap<String, Whereabouts> = app
        .presence
        .accounts()
        .into_iter()
        .map(|id| {
            (
                id,
                Whereabouts {
                    lobby: true,
                    ..Whereabouts::default()
                },
            )
        })
        .collect();
    for table in &tables {
        for chair in &table.chairs {
            let sitter = chair
                .account
                .clone()
                .or_else(|| chair.delegate.as_ref().map(|(_, by)| by.clone()));
            if let Some(id) = sitter {
                let at = whereabouts.entry(id).or_default();
                if table.playing {
                    at.playing = Some(table.id.clone());
                } else {
                    at.waiting = Some(table.id.clone());
                }
            }
        }
    }
    let mut wanted: Vec<uuid::Uuid> = whereabouts
        .keys()
        .filter_map(|id| uuid::Uuid::parse_str(id).ok())
        .collect();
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

    let players: Vec<LivePlayer> = whereabouts
        .iter()
        .filter(|(id, _)| names.contains_key(*id))
        .map(|(id, at)| LivePlayer {
            id: id.clone(),
            handle: handle(id),
            guest: guest(id),
            in_lobby: at.lobby,
            playing: at.playing.clone(),
            waiting: at.waiting.clone(),
        })
        .collect();
    let tables: Vec<LiveTable> = tables
        .iter()
        .map(|t| table_json(t, &handle, &guest))
        .collect();
    Ok(Json(ConsoleLive {
        at: iso(OffsetDateTime::now_utc()),
        players,
        tables,
        agents: agent_list(app),
    }))
}

/// `GET /admin/live`.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ConsoleLive {
    /// @description When it was read, RFC 3339 in UTC.
    /// @openapi format: date-time
    at: String,
    /// @description Every account with a lobby socket open or a chair at a
    /// waiting or running table.
    players: Vec<LivePlayer>,
    /// @description The waiting rooms first, then the running games,
    /// newest first.
    tables: Vec<LiveTable>,
    /// @description The engine agents connected now, by id.
    agents: Vec<LiveAgent>,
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
    /// @description The id of the waiting room it sits in, or `null`.
    waiting: Option<String>,
}

/// A table of the live view.
/// @openapi
#[expect(
    clippy::struct_excessive_bools,
    reason = "a table's facts the console shows side by side"
)]
#[derive(Serialize)]
pub(crate) struct LiveTable {
    /// @description The game's id.
    id: String,
    /// @description The room's name.
    name: String,
    /// @description Whether it is waiting for players or being played.
    /// @openapi enum: [waiting, playing]
    state: &'static str,
    /// @description The host's handle, or `null`.
    host: Option<String>,
    /// @description The host's account id, or `null`.
    host_id: Option<String>,
    /// @description When the room was opened, RFC 3339 in UTC.
    /// @openapi format: date-time
    created_at: String,
    /// @description Whether the room has a password (never what).
    locked: bool,
    /// @description Whether it is a rematch of an earlier game.
    rematch: bool,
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
        state: if t.playing { "playing" } else { "waiting" },
        host: t.host.as_deref().and_then(handle),
        host_id: t.host.clone(),
        created_at: iso_secs(t.created_at),
        locked: t.locked,
        rematch: t.rematch,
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
        .map(|(id, agent)| LiveAgent {
            id: id.clone(),
            name: agent.name.clone(),
            local: agent.local,
            capacity: agent.capacity,
            games: agent.games.len(),
        })
        .collect()
}
