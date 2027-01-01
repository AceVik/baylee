//! Read the public tape from the replay worker. A frame follows its input,
//! so time up to that input belongs to the previous table.

use super::*;
use baylee_protocol::tape::{self, Perspective};

pub(super) struct Replay {
    tape: Bytes,
    turns: Vec<TurnPoint>,
    stop: String,
}

/// @openapi
#[derive(Clone, Serialize)]
struct TurnPoint {
    turn: u32,
    active: u8,
    seats: Vec<SeatPoint>,
}

/// @openapi
#[derive(Clone, Serialize)]
struct SeatPoint {
    life: i32,
    cards: u32,
    library: u32,
    used_ms: u64,
}

#[derive(Deserialize)]
struct Table {
    turn: u32,
    active: u8,
    seats: Vec<Counts>,
}

#[derive(Deserialize)]
struct Counts {
    life: i32,
    hand_count: u32,
    library_count: u32,
}

fn read(tape: Bytes, lines: &Decoded) -> Option<Replay> {
    let mut data = String::new();
    flate2::read::MultiGzDecoder::new(tape.as_ref())
        .take(128 * 1024 * 1024 + 1)
        .read_to_string(&mut data)
        .ok()?;
    if data.len() > 128 * 1024 * 1024 {
        return None;
    }
    let mut stream = data.lines();
    let tape::Line::Header(header) = tape::parse_line(stream.next()?).ok()? else {
        return None;
    };
    if header.perspective != Perspective::Public {
        return None;
    }
    let mut turns: Vec<TurnPoint> = Vec::new();
    let mut inputs = lines.inputs.iter().copied().peekable();
    let mut last = None;
    for text in stream {
        match tape::parse_line(text).ok()? {
            tape::Line::View(view) => {
                let table: Table = serde_json::from_str(view.json.get()).ok()?;
                if table.seats.len() != lines.seats {
                    return None;
                }
                if let Some(n) = view.n {
                    while let Some((_, at, seat)) = inputs.next_if(|(i, ..)| *i <= n) {
                        if let Some(previous) = last
                            && let Some(point) = turns.last_mut()
                        {
                            let counter = &mut point.seats.get_mut(seat)?.used_ms;
                            *counter = counter.saturating_add(at.saturating_sub(previous));
                        }
                        last = Some(at);
                    }
                }
                if turns.last().is_none_or(|t| t.turn != table.turn) {
                    if turns.len() >= 10_000 {
                        return None;
                    }
                    turns.push(TurnPoint {
                        turn: table.turn,
                        active: table.active,
                        seats: table
                            .seats
                            .iter()
                            .map(|_| SeatPoint {
                                life: 0,
                                cards: 0,
                                library: 0,
                                used_ms: 0,
                            })
                            .collect(),
                    });
                }
                for (point, seat) in turns.last_mut()?.seats.iter_mut().zip(table.seats) {
                    point.life = seat.life;
                    point.cards = seat.hand_count;
                    point.library = seat.library_count;
                }
            }
            tape::Line::Stop(end) => {
                let stop = serde_json::to_value(end.stop).ok()?.as_str()?.to_owned();
                return Some(Replay { tape, turns, stop });
            }
            _ => {}
        }
    }
    None
}

async fn replay(state: &Shared, admin: &Administrator, id: &str) -> Result<Arc<Replay>, Refusal> {
    let (game, sat) = checked(state, admin, id).await?;
    let make = async {
        let bytes = crate::routes::public_projection(
            state,
            admin.live.account(),
            id.to_owned(),
            game.bytes,
            game.seats,
        )
        .await?;
        tokio::task::spawn_blocking(move || read(bytes.into(), &game))
            .await
            .ok()
            .flatten()
            .map(Arc::new)
            .ok_or_else(missing)
    };
    let result = state
        .manage
        .detail
        .replay
        .for_time(id.to_owned(), MINUTE, make)
        .await?;
    eligible(state, admin, id, &sat)?;
    Ok(result)
}

/// @openapi
#[derive(Serialize)]
pub(super) struct GameTimeline {
    turns: Vec<TurnPoint>,
    stop: String,
    tape: String,
}

/// @route GET /manage/games/{id}/timeline
/// @scope public
/// @operation-id `manage_timeline`
/// @summary Public totals at each turn and the replay path
/// @tag Administration
/// @security bearer
/// @path-param id: String "Game id"
/// @return 404: `$ErrorBody` "No readable game"
/// @return 409: `$ErrorBody` "Game still running"
/// @insert `ManageRefusals`
pub(super) async fn turns(
    State(state): State<Shared>,
    Extension(admin): Extension<Administrator>,
    Path(id): Path<String>,
) -> Result<Json<GameTimeline>, Refusal> {
    let replay = replay(&state, &admin, &id).await?;
    Ok(Json(GameTimeline {
        turns: replay.turns.clone(),
        stop: replay.stop.clone(),
        tape: format!("/manage/games/{id}/tape"),
    }))
}

/// @route GET /manage/games/{id}/tape
/// @scope public
/// @operation-id `manage_game_tape`
/// @summary Anonymous spectator replay of a finished game
/// @tag Administration
/// @security bearer
/// @path-param id: String "Game id"
/// @return 200: `{type: string, format: binary}` "Gzip JSON Lines tape"
/// @return 404: `$ErrorBody` "No readable game"
/// @return 409: `$ErrorBody` "Game still running"
/// @insert `ManageRefusals`
pub(super) async fn tape(
    State(state): State<Shared>,
    Extension(admin): Extension<Administrator>,
    Path(id): Path<String>,
) -> Result<Response, Refusal> {
    let replay = replay(&state, &admin, &id).await?;
    Ok((
        [(header::CONTENT_TYPE, "application/gzip")],
        replay.tape.clone(),
    )
        .into_response())
}
