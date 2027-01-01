//! A visitor has one perspective. Both routes authenticate, check the
//! current profile and select from the same set of finished records.
use super::{
    Duration, HOUSE, HeaderMap, IntoResponse, Json, Lens, MODEL, NAMELESS, Path, Query, Refusal,
    Response, Seated, Shared, State, StatusCode, TapeVerify, Uuid, check_service, err, goes_on,
    header, project, replays,
};
use crate::{ConnectInfo, SocketAddr, rate_limit_ip};
use baylee_db::records::public::{self, Game};
use baylee_protocol::player_replays::{
    PlayerReplay, PlayerReplaySeat, PlayerReplays, ReplayKind, ReplayParticipant, ReplayResult,
};
use std::collections::BTreeMap;
use tokio::time::{Instant, sleep_until, timeout};

const MAX: u8 = 25;

/// @openapi
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PlayerReplayPage {
    /// @description Last game on the preceding page.
    after: Option<String>,
    /// @description Page size, default 20, at most 25.
    limit: Option<u64>,
}

fn absent() -> Refusal {
    err(StatusCode::NOT_FOUND, "no such game")
}

pub(super) async fn visitor(
    state: &Shared,
    addr: SocketAddr,
    headers: &HeaderMap,
) -> Result<String, Refusal> {
    let session = crate::authed_session(state, headers).await?;
    if session.guest {
        return Err(err(
            StatusCode::FORBIDDEN,
            "a registered account is required",
        ));
    }
    let ip = rate_limit_ip(&state.trusted_proxies, addr.ip(), headers);
    if !state.replay_jobs.lookups.allow(&session.account_id)
        || !state.replay_jobs.lookups.allow(&ip)
    {
        return Err(err(
            StatusCode::TOO_MANY_REQUESTS,
            "too many replay lookups",
        ));
    }
    Ok(session.account_id)
}

/// @route GET /players/{handle}/replays
/// @scope public
/// @summary Finished games shown in a player's public profile
/// @description A registered visitor sees ranked games and open rooms on this gateway, newest first. Other people are named only with a public profile.
/// @tag Replays
/// @security bearer
/// @insert `SessionRefusals`
/// @path-param handle: String "Full Name%23tag handle"
/// @query-params `$PlayerReplayPage`
/// @no-infer
/// @return 200: `$PlayerReplays`
/// @return 400: String text/plain "Invalid query"
/// @return 403: `$ErrorBody` "A guest, banned account or outstanding terms"
/// @return 404: `$ErrorBody` "No visible game"
/// @return 429: `$ErrorBody` "Too many lookups"
pub(crate) async fn player_replays(
    State(state): State<Shared>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Path(handle): Path<String>,
    Query(query): Query<PlayerReplayPage>,
) -> Result<Response, Refusal> {
    visitor(&state, addr, &headers).await?;
    let limit = u8::try_from(query.limit.unwrap_or(20))
        .unwrap_or(MAX)
        .clamp(1, MAX);
    let Found { visible, next } = lookup(&state, &handle, None, query.after, limit).await?;
    let games = visible.into_iter().map(|g| g.row).collect();
    Ok((
        [(header::CACHE_CONTROL, "private, no-store")],
        Json(PlayerReplays { games, next }),
    )
        .into_response())
}

/// @route POST /players/{handle}/replays/{game}/tape
/// @scope public
/// @summary Watch a finished game as a spectator
/// @description No body or perspective choice. Rechecks visibility and returns the public gzip JSON Lines tape, never a seat view.
/// @tag Replays
/// @security bearer
/// @insert `SessionRefusals`
/// @path-param handle: String "Full Name%23tag handle"
/// @path-param game: String "Game id in that player's list"
/// @no-infer
/// @return 200: { type: string, format: binary } application/gzip
/// @return 400: `$ErrorBody` "Unexpected request body"
/// @return 403: `$ErrorBody` "A guest, banned account or outstanding terms"
/// @return 404: `$ErrorBody` "No visible game"
/// @return 413: `$ErrorBody` "Record exceeds 8 MiB"
/// @return 429: `$ErrorBody` "Too many lookups or replay jobs"
/// @return 502: `$ErrorBody` "Tape exceeds 32 MiB or projection failed"
/// @return 503: `$ErrorBody` "Replay service unavailable or busy"
/// @return 504: `$ErrorBody` "Replay timed out"
pub(crate) async fn player_replay_tape(
    State(state): State<Shared>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Path((handle, game)): Path<(String, String)>,
    body: axum::body::Bytes,
) -> Result<Response, Refusal> {
    let account = visitor(&state, addr, &headers).await?;
    if !body.is_empty() {
        return Err(err(StatusCode::BAD_REQUEST, "a public tape takes no body"));
    }
    let visible = one(&state, &handle, &game).await?;
    check_service(&state)?;
    let names = visible
        .row
        .seats
        .iter()
        .map(|seat| {
            let neutral = match seat.who {
                ReplayParticipant::Player => NAMELESS,
                ReplayParticipant::House => HOUSE,
                ReplayParticipant::Model => MODEL,
            };
            seat.name.clone().unwrap_or_else(|| neutral.to_owned())
        })
        .collect();
    let tape = project(
        &state,
        &account,
        game.clone(),
        visible.bytes,
        Lens::public(names),
        TapeVerify::Stop,
    )
    .await?;
    // A projection may outlive a profile change, even a whole cache lifetime.
    if one(&state, &handle, &game).await?.row.seats != visible.row.seats {
        return Err(absent());
    }
    Ok(tape)
}

struct Visible {
    row: PlayerReplay,
    bytes: u64,
}

/// One page. `next` is the last game read, shown or not, while more follow:
/// a game left out ends neither the page nor the list.
struct Found {
    visible: Vec<Visible>,
    next: Option<String>,
}

async fn one(state: &Shared, handle: &str, game: &str) -> Result<Visible, Refusal> {
    lookup(state, handle, Some(game), None, 1)
        .await?
        .visible
        .pop()
        .ok_or_else(absent)
}

async fn lookup(
    state: &Shared,
    handle: &str,
    only: Option<&str>,
    after: Option<String>,
    limit: u8,
) -> Result<Found, Refusal> {
    let _turn = state
        .replay_jobs
        .visitors
        .try_acquire()
        .map_err(|_| err(StatusCode::TOO_MANY_REQUESTS, "too many replay lookups"))?;
    let start = Instant::now();
    if let Ok(Some(found)) = timeout(
        Duration::from_secs(3),
        find(state, handle, only, after, limit),
    )
    .await
        && !(found.visible.is_empty() && found.next.is_none())
    {
        return Ok(found);
    }
    // Same refusal for a cache hit, a missing profile, and a missing game.
    sleep_until(start + Duration::from_millis(250)).await;
    Err(absent())
}

async fn find(
    state: &Shared,
    handle: &str,
    only: Option<&str>,
    after: Option<String>,
    limit: u8,
) -> Option<Found> {
    let bridge = state.central.get()?;
    let (name, tag) = central_api::profile::parse_handle(handle).ok()?;
    let handle = central_api::profile::handle(name, tag);
    let fresh = only.is_some();
    if only
        .into_iter()
        .chain(after.as_deref())
        .any(|s| Uuid::parse_str(s).is_err())
    {
        return None;
    }
    let candidates = public::candidates(&state.db, name, i32::try_from(tag).ok()?)
        .await
        .ok()?;
    let local = async {
        let names = bridge.public_names(&candidates, fresh).await;
        candidates
            .into_iter()
            .find(|id| names.get(id) == Some(&handle))
    };
    let (owner, ranked) = tokio::join!(local, bridge.public_ranked(&handle));
    let ids = ranked.keys().cloned().collect();
    let only = only.map(str::to_owned);
    let mut games = public::games(&state.db, owner, ids, only, after, limit + 1)
        .await
        .ok()?;
    let more = games.len() > usize::from(limit);
    games.truncate(usize::from(limit));
    let next = games.last().filter(|_| more).map(|g| g.game.clone());
    let mut others: Vec<_> = games
        .iter()
        .flat_map(|game| &game.chairs)
        .filter_map(|s| s.central)
        .filter(|&who| Some(who) != owner)
        .collect();
    others.sort_unstable();
    others.dedup();
    let mut names = BTreeMap::new();
    if let Some(id) = owner {
        names.insert(id, handle.clone());
        for batch in others.chunks(8) {
            names.extend(bridge.public_names(batch, fresh).await);
        }
    }
    let mut visible = Vec::new();
    for mut game in games {
        if goes_on(state, &game.game) {
            continue;
        }
        let rated = ranked.get(&game.game).filter(|_| game.ranked);
        let roster = match (rated, owner) {
            (Some(rated), _) => ranked_seats(&game, &handle, rated),
            (None, Some(owner)) if !game.ranked => room_seats(&game, owner, &names),
            _ => None,
        };
        // A recording that disagrees with Central about its result is left
        // out, and the others are shown.
        let (Some((seat, seats, delta)), Ok(bytes)) = (roster, u64::try_from(game.bytes)) else {
            continue;
        };
        if let Some(rated) = rated {
            game.format = Some(rated.format.as_str().to_owned());
        }
        let result = if game.winners.is_empty() {
            ReplayResult::Draw
        } else if game.winners.contains(&i16::from(seat)) {
            ReplayResult::Won
        } else {
            ReplayResult::Lost
        };
        visible.push(Visible {
            bytes,
            row: PlayerReplay {
                game: game.game,
                day: game.day,
                // A deck may supply free text in place of a format key.
                format: game.format.filter(|f| {
                    baylee_cards::formats::shape_of(f).is_some()
                        || matches!(f.as_str(), "freeform" | "custom" | "oathbreaker")
                }),
                kind: if game.ranked {
                    ReplayKind::Ranked
                } else {
                    ReplayKind::Room
                },
                game_type: game.table.game_type,
                modes: game.table.modes,
                seat,
                result,
                elo_change: delta,
                seats,
                watchable: state.replay_jobs.on() && bytes <= replays::MAX_RECORD_BYTES,
            },
        });
    }
    Some(Found { visible, next })
}

type Roster = (u8, Vec<PlayerReplaySeat>, Option<i32>);

fn room_seats(game: &Game, id: Uuid, names: &BTreeMap<Uuid, String>) -> Option<Roster> {
    let seat = game
        .chairs
        .iter()
        .position(|c| c.central == Some(id) && c.seated == Seated::Person)?;
    let seats = game
        .chairs
        .iter()
        .map(|chair| {
            let who = match chair.seated {
                Seated::House => ReplayParticipant::House,
                Seated::Model => ReplayParticipant::Model,
                Seated::Unknown | Seated::Person => ReplayParticipant::Player,
            };
            PlayerReplaySeat {
                who,
                name: chair.central.and_then(|id| names.get(&id).cloned()),
            }
        })
        .collect();
    Some((u8::try_from(seat).ok()?, seats, None))
}

fn ranked_seats(
    game: &Game,
    handle: &str,
    rated: &central_api::ranked::PublicPlayedMatch,
) -> Option<Roster> {
    use central_api::ranked::export::Verdict;
    let verdict = match game.winners.as_slice() {
        [] => Verdict::Drawn,
        [winner] if *winner == i16::from(rated.seat) => Verdict::Won,
        [0 | 1] => Verdict::Lost,
        _ => return None,
    };
    if game.chairs.len() != 2 || verdict != rated.result {
        return None;
    }
    let seats = game
        .chairs
        .iter()
        .zip(0..)
        .map(|(chair, index)| {
            let mine = index == rated.seat;
            let ai = chair.seated == Seated::Model || (!mine && rated.opponent.ai);
            PlayerReplaySeat {
                who: if ai {
                    ReplayParticipant::Model
                } else {
                    ReplayParticipant::Player
                },
                name: if mine {
                    Some(handle.to_owned())
                } else {
                    rated.opponent.handle.clone()
                },
            }
        })
        .collect();
    Some((rated.seat, seats, Some(rated.delta)))
}
