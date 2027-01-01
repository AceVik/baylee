//! An engine's public progress, and a finished game's record and replay.

use std::{io::Read as _, sync::Arc, time::Duration};

use axum::{
    Extension, Router,
    body::Bytes,
    extract::{Path, Query, State},
    http::{StatusCode, header},
    response::{IntoResponse, Json, Response},
    routing::get,
};
use baylee_db::manage::{decks::recorded, players::searching, tallies::record};
use baylee_gamehost::record::Line;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use super::{Held, barred, decks::meets, vouched};
use crate::{
    Shared,
    admin::{Refusal, db_failed},
    central::Administrator,
    err,
    lobby::LobbyState,
    metrics::{Columns, GameColumns},
    routes::watch::unseen::seated,
};

mod timeline;
const MINUTE: Duration = Duration::from_secs(60);
const MAX_LINES: usize = 200_000;
const PAGE: usize = 100;

pub(super) struct Cache {
    record: Held<String, Arc<Decoded>>,
    replay: Held<String, Arc<timeline::Replay>>,
}

impl Default for Cache {
    fn default() -> Self {
        Self {
            record: Held::new(),
            replay: Held::new(),
        }
    }
}

pub(super) fn routes() -> Router<Shared> {
    Router::new()
        .route("/manage/games/{id}/running", get(running))
        .route("/manage/games/{id}/record", get(page))
        .route("/manage/games/{id}/timeline", get(timeline::turns))
        .route("/manage/games/{id}/tape", get(timeline::tape))
}

fn missing() -> Refusal {
    err(StatusCode::NOT_FOUND, "no such game to inspect")
}

/// @openapi
#[derive(Serialize)]
struct RunningGame {
    id: String,
    local: bool,
    two_hosts: bool,
    engine: bool,
    sockets: Vec<usize>,
    spectators: u32,
    waiting: Vec<WaitingSeat>,
    at: Vec<u64>,
    samples: Option<GameColumns>,
    turn: Option<u32>,
    active: Option<u32>,
    actions: Option<u64>,
    life: Option<Vec<i32>>,
    first: Option<u32>,
    /// @description Public `LogEntry` JSON, oldest first.
    lines: Vec<String>,
}

/// @openapi
#[derive(Serialize)]
struct WaitingSeat {
    seat: usize,
    waited_ms: u64,
}

/// @route GET /manage/games/{id}/running
/// @scope public
/// @operation-id `manage_running_game`
/// @summary Running engine, sockets, questions and public game log
/// @tag Administration
/// @security bearer
/// @path-param id: String "Game id"
/// @return 404: `$ErrorBody` "No running game"
/// @insert `ManageRefusals`
async fn running(
    State(state): State<Shared>,
    Extension(admin): Extension<Administrator>,
    Path(id): Path<String>,
) -> Result<Json<RunningGame>, Refusal> {
    if id.len() > 64 {
        return Err(missing());
    }
    let mut answer = {
        let lobby = state.lobby.lock();
        let game = lobby
            .games
            .get(&id)
            .filter(|g| g.state == LobbyState::Playing)
            .ok_or_else(missing)?;
        let visible = state.manage.watching
            && game.ranked.is_none()
            && barred(game, admin.live.account()).is_none();
        let progress = visible.then(|| game.traffic.latest()).flatten();
        let waiting = if visible && state.manage.shows_everything() {
            game.traffic.asked()
        } else {
            Vec::new()
        };
        RunningGame {
            id: id.clone(),
            local: game.engine_local,
            two_hosts: crate::moderation::two_hosts(game),
            engine: game.engine.is_some(),
            sockets: game
                .seats
                .iter()
                .filter(|s| s.socket_owner.is_some())
                .map(|s| s.seat)
                .collect(),
            spectators: game.watching,
            waiting: waiting
                .into_iter()
                .map(|(seat, age)| WaitingSeat {
                    seat,
                    waited_ms: u64::try_from(age.as_millis()).unwrap_or(u64::MAX),
                })
                .collect(),
            at: Vec::new(),
            samples: None,
            turn: progress.as_ref().map(|p| p.turn),
            active: progress.as_ref().map(|p| p.active),
            actions: progress.as_ref().map(|p| p.actions),
            life: progress.as_ref().map(|p| p.life.clone()),
            first: progress.as_ref().map(|p| p.first),
            lines: progress.map_or_else(Vec::new, |p| p.lines),
        }
    };
    let samples = crate::admin::metrics_now(&state, None, Columns::One(id));
    answer.at = samples.history.at;
    answer.samples = samples.games.into_iter().next();
    Ok(Json(answer))
}

/// The checks that depend on the caller are outside both caches.
fn eligible(
    state: &Shared,
    admin: &Administrator,
    id: &str,
    sat: &[String],
) -> Result<(), Refusal> {
    if id.len() > 64 || !state.manage.watching || !vouched(admin) {
        return Err(missing());
    }
    let account = admin.live.account();
    if let Some(game) = state.lobby.lock().games.get(id) {
        if game.state != LobbyState::Over {
            return Err(err(StatusCode::CONFLICT, "that game is still running"));
        }
        if seated(game, account) {
            return Err(missing());
        }
    }
    if sat.iter().any(|a| a == account) || meets(state, account, sat) {
        return Err(missing());
    }
    Ok(())
}

struct Decoded {
    lines: Vec<Box<RawValue>>,
    inputs: Vec<(u64, u64, usize)>,
    hidden_teams: bool,
    bytes: u64,
    seats: usize,
}

fn unpack(packed: &[u8], seats: usize) -> Option<Decoded> {
    let mut data = Vec::new();
    flate2::read::MultiGzDecoder::new(packed)
        .take(32 * 1024 * 1024 + 1)
        .read_to_end(&mut data)
        .ok()?;
    if data.len() > 32 * 1024 * 1024 {
        return None;
    }
    let mut result = Decoded {
        lines: Vec::new(),
        inputs: Vec::new(),
        hidden_teams: false,
        bytes: u64::try_from(packed.len()).ok()?,
        seats,
    };
    for bytes in data.split(|b| *b == b'\n').filter(|line| !line.is_empty()) {
        if result.lines.len() >= MAX_LINES {
            return None;
        }
        // Decode and write the known shape only. Never pass an extension
        // from a newer engine through to the reader by accident.
        let mut line: Line = serde_json::from_slice(bytes).ok()?;
        match &mut line {
            Line::Header { preset, .. }
                if result.lines.is_empty() && preset.seats.len() == seats =>
            {
                result.hidden_teams = matches!(
                    preset.house_rules.game_type,
                    Some(baylee_core::preset::SpecialGameType::HiddenTeams(_))
                );
                for spec in &mut preset.seats {
                    if let baylee_core::preset::SeatController::Human { user_id } =
                        &mut spec.controller
                    {
                        *user_id = 0;
                    }
                }
            }
            Line::Header { .. } => return None,
            _ if result.lines.is_empty() => return None,
            Line::Input { at, n, seat, .. } => result.inputs.push((*n, *at, usize::from(*seat))),
            Line::DeclaredMind { mind, .. } => mind.model = crate::logring::blotted(&mind.model),
            _ => {}
        }
        result
            .lines
            .push(serde_json::value::to_raw_value(&line).ok()?);
    }
    (!result.lines.is_empty()).then_some(result)
}

async fn checked(
    state: &Shared,
    admin: &Administrator,
    id: &str,
) -> Result<(Arc<Decoded>, Vec<String>), Refusal> {
    eligible(state, admin, id, &[])?;
    let read = searching(&state.db).await.map_err(|e| db_failed(&e))?;
    let info = recorded(&read, id)
        .await
        .map_err(|e| db_failed(&e))?
        .ok_or_else(missing)?;
    read.commit().await.map_err(|e| db_failed(&e))?;
    if !matches!(info.kind.as_deref(), Some("room" | "draft" | "lab"))
        || !(2..=8).contains(&info.seats)
        || !(1..=crate::replays::MAX_RECORD_BYTES)
            .contains(&u64::try_from(info.bytes).unwrap_or_default())
    {
        return Err(missing());
    }
    let sat: Vec<_> = info.sat.iter().map(ToString::to_string).collect();
    eligible(state, admin, id, &sat)?;
    let make = async {
        let read = searching(&state.db).await.map_err(|e| db_failed(&e))?;
        let data = record(&read, id).await.map_err(|e| db_failed(&e))?;
        read.commit().await.map_err(|e| db_failed(&e))?;
        let seats = usize::try_from(info.seats).map_err(|_| missing())?;
        tokio::task::spawn_blocking(move || unpack(&data.concat(), seats))
            .await
            .ok()
            .flatten()
            .map(Arc::new)
            .ok_or_else(missing)
    };
    let lines = state
        .manage
        .detail
        .record
        .for_time(id.to_owned(), MINUTE, make)
        .await?;
    eligible(state, admin, id, &sat)?;
    Ok((lines, sat))
}

/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RecordAsked {
    #[serde(default)]
    offset: usize,
}

/// @openapi
#[derive(Serialize)]
struct RecordPage {
    /// @openapi items: { type: object }
    lines: Vec<serde_json::Value>,
    next: Option<usize>,
    total: usize,
}

/// @route GET /manage/games/{id}/record
/// @scope public
/// @operation-id `manage_record`
/// @summary Up to 100 JSON lines of a finished game whose hidden cards may be read
/// @tag Administration
/// @security bearer
/// @path-param id: String "Game id"
/// @query-params `$RecordAsked`
/// @return 400: `$ErrorBody` "Bad offset"
/// @return 404: `$ErrorBody` "No readable record"
/// @return 409: `$ErrorBody` "Game still running"
/// @insert `ManageRefusals`
async fn page(
    State(state): State<Shared>,
    Extension(admin): Extension<Administrator>,
    Path(id): Path<String>,
    Query(ask): Query<RecordAsked>,
) -> Result<Json<RecordPage>, Refusal> {
    if !state.manage.shows_everything() {
        return Err(missing());
    }
    if ask.offset > MAX_LINES {
        return Err(err(StatusCode::BAD_REQUEST, "offset too large"));
    }
    let (game, _) = checked(&state, &admin, &id).await?;
    if game.hidden_teams {
        return Err(missing());
    }
    let total = game.lines.len();
    let end = (ask.offset + PAGE).min(total);
    Ok(Json(RecordPage {
        lines: game.lines[ask.offset.min(end)..end]
            .iter()
            .map(|line| serde_json::from_str(line.get()))
            .collect::<Result<_, _>>()
            .map_err(|_| missing())?,
        next: (end < total).then_some(end),
        total,
    }))
}
