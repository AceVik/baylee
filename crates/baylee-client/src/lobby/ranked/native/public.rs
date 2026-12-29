//! Only one public board read is in flight. Changes of filter replace the
//! queued read (canceling any in-flight smart probe), and an old reply can
//! never replace the newly selected board.
use super::{super::Ui, Error, Request, Response, Worker};
use baylee_account::ranked::{Cursor, Format, Id, League, Season, Track, ai::BoardPlayers};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};
use std::time::Duration;
use web_time::Instant;

const MAX_SELF_PAGES: usize = 25;
const REFRESH: Duration = Duration::from_secs(15);
const RETRY: Duration = Duration::from_secs(30);

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ResolvedBoard {
    pub(crate) season: Option<Id>,
    pub(crate) format: Format,
    pub(crate) track: Track,
    pub(crate) players: BoardPlayers,
    pub(crate) league: League,
    pub(crate) division: Option<u8>,
    pub(crate) pages: Vec<(Cursor, usize)>,
    pub(crate) found_self: bool,
    pub(crate) explicit_jump: bool,
    pub(crate) response_season: Option<Season>,
}

#[derive(Clone, Debug)]
pub(crate) struct BoardOutcome {
    pub(crate) response: Response,
    pub(crate) resolved: Option<ResolvedBoard>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum BoardJob {
    Direct(Request),
    HighestPopulated {
        season: Option<Id>,
        format: Format,
        track: Track,
        players: BoardPlayers,
    },
    FindSelf {
        season: Option<Id>,
        format: Format,
        track: Track,
        league: League,
        division: Option<u8>,
        players: BoardPlayers,
        account: Id,
        deck: Option<[u8; 32]>,
        explicit: bool,
    },
    JumpToLast {
        season: Option<Id>,
        format: Format,
        track: Track,
        league: League,
        division: Option<u8>,
        players: BoardPlayers,
        known: Vec<(Cursor, usize)>,
    },
}

pub(super) type Inbox = Arc<Mutex<Option<Result<BoardOutcome, Error>>>>;

fn queue_job(worker: &mut Worker, job: BoardJob) {
    if let Some(cancel) = &worker.read_cancel {
        cancel.store(true, Ordering::Release);
    }
    // Keep the last complete response until the new filter has a result.
    worker.read_wanted = Some(job);
    worker.discard_read = worker.reading.is_some();
    worker.board_busy = true;
    worker.board_error = None;
    worker.board_resolved = None;
    worker.changed();
}

pub(super) fn request(worker: &mut Worker, request: Request) {
    if !matches!(request, Request::Board { .. } | Request::Seasons { .. }) {
        return;
    }
    queue_job(worker, BoardJob::Direct(request));
}

pub(super) fn request_highest_populated(
    worker: &mut Worker,
    season: Option<Id>,
    format: Format,
    track: Track,
    players: BoardPlayers,
) {
    queue_job(
        worker,
        BoardJob::HighestPopulated {
            season,
            format,
            track,
            players,
        },
    );
}

#[allow(clippy::too_many_arguments)]
pub(super) fn request_find_self(
    worker: &mut Worker,
    season: Option<Id>,
    format: Format,
    track: Track,
    league: League,
    division: Option<u8>,
    players: BoardPlayers,
    account: Id,
    deck: Option<[u8; 32]>,
    explicit: bool,
) {
    queue_job(
        worker,
        BoardJob::FindSelf {
            season,
            format,
            track,
            league,
            division,
            players,
            account,
            deck,
            explicit,
        },
    );
}

#[allow(clippy::too_many_arguments)]
pub(super) fn request_jump_to_last(
    worker: &mut Worker,
    season: Option<Id>,
    format: Format,
    track: Track,
    league: League,
    division: Option<u8>,
    players: BoardPlayers,
    known: Vec<(Cursor, usize)>,
) {
    queue_job(
        worker,
        BoardJob::JumpToLast {
            season,
            format,
            track,
            league,
            division,
            players,
            known,
        },
    );
}

/// User actions own `board_busy`. A timer read shares their worker and
/// cancellation path but leaves the rows, spinner and controls untouched.
pub(super) fn next_job(worker: &mut Worker, page: Option<&Ui>, now: Instant) -> Option<BoardJob> {
    let live = page.filter(|ui| ui.selected_season.is_none() && !ui.browsing_seasons);
    if let Some(inbox) = &worker.reading {
        let done = inbox.try_lock().ok()?.take()?;
        worker.reading = None;
        worker.read_cancel = None;
        if !std::mem::take(&mut worker.discard_read) && (worker.board_busy || live.is_some()) {
            complete(worker, done, now);
        }
    }
    if let Some(job) = worker.read_wanted.take() {
        return Some(job);
    }
    let ui = live?;
    if worker.board_busy
        || worker.next_board_refresh? > now
        || (worker.board.is_none() && worker.board_error.is_none())
    {
        return None;
    }
    Some(BoardJob::Direct(ui.board_request()))
}

fn complete(worker: &mut Worker, result: Result<BoardOutcome, Error>, now: Instant) {
    let foreground = std::mem::take(&mut worker.board_busy);
    match result {
        Ok(outcome) => {
            worker.next_board_refresh = Some(now + REFRESH);
            if !foreground && worker.board.as_ref() == Some(&outcome.response) {
                return;
            }
            worker.board = Some(outcome.response);
            worker.board_resolved = outcome.resolved;
            worker.board_error = None;
        }
        Err(error) => {
            worker.next_board_refresh = Some(now + RETRY);
            if !foreground {
                return;
            }
            worker.board = None;
            worker.board_error = Some(error);
            worker.board_resolved = None;
        }
    }
    worker.changed();
}

pub(super) fn poll(worker: &mut Worker, page: Option<&Ui>) {
    let now = Instant::now();
    if let Some(job) = next_job(worker, page, now) {
        let inbox: Inbox = Arc::default();
        let writer = Arc::clone(&inbox);
        let cancel = Arc::new(AtomicBool::new(false));
        let job_cancel = Arc::clone(&cancel);
        if crate::beside::run("ranked-leaderboard", async move || {
            let result = match crate::lobby::central::errands() {
                Ok(errands) => {
                    execute_job(job, &job_cancel, async |request| {
                        errands.ranked_read(request).await
                    })
                    .await
                }
                Err(error) => Err(error),
            };
            if let Ok(mut slot) = writer.lock() {
                *slot = Some(result);
            }
        }) {
            worker.reading = Some(inbox);
            worker.read_cancel = Some(cancel);
        } else {
            complete(worker, Err(Error::Unavailable), now);
        }
    }
}

pub(super) async fn execute_job(
    job: BoardJob,
    cancel: &AtomicBool,
    mut fetch: impl AsyncFnMut(Request) -> Result<Response, Error>,
) -> Result<BoardOutcome, Error> {
    match job {
        BoardJob::Direct(request) => fetch(request).await.map(|response| BoardOutcome {
            response,
            resolved: None,
        }),
        BoardJob::HighestPopulated {
            season,
            format,
            track,
            players,
        } => resolve_highest_populated(season, format, track, players, cancel, fetch).await,
        BoardJob::FindSelf {
            season,
            format,
            track,
            league,
            division,
            players,
            account,
            deck,
            explicit,
        } => {
            resolve_find_self_with_flag(
                season, format, track, league, division, players, account, deck, explicit, cancel,
                fetch,
            )
            .await
        }
        BoardJob::JumpToLast {
            season,
            format,
            track,
            league,
            division,
            players,
            known,
        } => {
            resolve_jump_to_last(
                season, format, track, league, division, players, known, cancel, fetch,
            )
            .await
        }
    }
}

pub(super) async fn resolve_highest_populated(
    season: Option<Id>,
    format: Format,
    track: Track,
    players: BoardPlayers,
    cancel: &AtomicBool,
    mut fetch: impl AsyncFnMut(Request) -> Result<Response, Error>,
) -> Result<BoardOutcome, Error> {
    let mut champion_empty: Option<(Response, Option<Season>)> = None;
    for league in League::PLACED.into_iter().rev() {
        if cancel.load(Ordering::Acquire) {
            return Err(Error::Busy);
        }
        let response = fetch(Request::Board {
            season,
            format,
            track,
            league,
            division: None,
            after: None,
            players,
        })
        .await?;
        match response {
            Response::Board {
                season: resp_season,
                entries,
                next,
            } => {
                if !entries.is_empty() {
                    return Ok(BoardOutcome {
                        response: Response::Board {
                            season: resp_season.clone(),
                            entries,
                            next,
                        },
                        resolved: Some(ResolvedBoard {
                            season,
                            format,
                            track,
                            players,
                            league,
                            division: None,
                            pages: Vec::new(),
                            found_self: false,
                            explicit_jump: false,
                            response_season: Some(resp_season),
                        }),
                    });
                }
                if champion_empty.is_none() {
                    champion_empty = Some((
                        Response::Board {
                            season: resp_season.clone(),
                            entries,
                            next,
                        },
                        Some(resp_season),
                    ));
                }
            }
            other => {
                return Ok(BoardOutcome {
                    response: other,
                    resolved: None,
                });
            }
        }
    }
    let (response, response_season) = champion_empty.ok_or(Error::Unavailable)?;
    Ok(BoardOutcome {
        response,
        resolved: Some(ResolvedBoard {
            season,
            format,
            track,
            players,
            league: League::Champion,
            division: None,
            pages: Vec::new(),
            found_self: false,
            explicit_jump: false,
            response_season,
        }),
    })
}

struct BoardQuery {
    season: Option<Id>,
    format: Format,
    track: Track,
    league: League,
    division: Option<u8>,
    players: BoardPlayers,
}

impl BoardQuery {
    fn board_request(&self, after: Option<Cursor>) -> Request {
        Request::Board {
            season: self.season,
            format: self.format,
            track: self.track,
            league: self.league,
            division: self.division,
            after,
            players: self.players,
        }
    }

    fn outcome(
        &self,
        response: Response,
        pages: Vec<(Cursor, usize)>,
        found_self: bool,
        explicit_jump: bool,
        response_season: Option<Season>,
    ) -> BoardOutcome {
        BoardOutcome {
            response,
            resolved: Some(ResolvedBoard {
                season: self.season,
                format: self.format,
                track: self.track,
                players: self.players,
                league: self.league,
                division: self.division,
                pages,
                found_self,
                explicit_jump,
                response_season,
            }),
        }
    }
}

#[allow(clippy::too_many_arguments)]
#[cfg_attr(not(test), allow(dead_code))]
pub(super) async fn resolve_find_self(
    season: Option<Id>,
    format: Format,
    track: Track,
    league: League,
    division: Option<u8>,
    players: BoardPlayers,
    account: Id,
    deck: Option<[u8; 32]>,
    cancel: &AtomicBool,
    fetch: impl AsyncFnMut(Request) -> Result<Response, Error>,
) -> Result<BoardOutcome, Error> {
    resolve_find_self_with_flag(
        season, format, track, league, division, players, account, deck, false, cancel, fetch,
    )
    .await
}

#[allow(clippy::too_many_arguments)]
async fn resolve_find_self_with_flag(
    season: Option<Id>,
    format: Format,
    track: Track,
    league: League,
    division: Option<u8>,
    players: BoardPlayers,
    account: Id,
    deck: Option<[u8; 32]>,
    explicit_jump: bool,
    cancel: &AtomicBool,
    mut fetch: impl AsyncFnMut(Request) -> Result<Response, Error>,
) -> Result<BoardOutcome, Error> {
    let query = BoardQuery {
        season,
        format,
        track,
        league,
        division,
        players,
    };
    let mut after: Option<Cursor> = None;
    let mut trail: Vec<(Cursor, usize)> = Vec::new();
    let mut offset: usize = 0;
    let mut first_page: Option<(Response, Option<Season>)> = None;

    for page_idx in 0..MAX_SELF_PAGES {
        if cancel.load(Ordering::Acquire) {
            return Err(Error::Busy);
        }
        let response = match fetch(query.board_request(after)).await {
            Ok(r) => r,
            Err(err) => {
                if let Some((resp, resp_season)) = first_page {
                    return Ok(query.outcome(resp, Vec::new(), false, explicit_jump, resp_season));
                }
                return Err(err);
            }
        };
        let Response::Board {
            season: resp_season,
            entries,
            next,
        } = response
        else {
            return Ok(BoardOutcome {
                response,
                resolved: None,
            });
        };
        if entries
            .iter()
            .any(|row| row.account == account && (deck.is_none() || row.standing.deck == deck))
        {
            return Ok(query.outcome(
                Response::Board {
                    season: resp_season.clone(),
                    entries,
                    next,
                },
                trail,
                true,
                explicit_jump,
                Some(resp_season),
            ));
        }
        let count = entries.len();
        if page_idx == 0 {
            first_page = Some((
                Response::Board {
                    season: resp_season.clone(),
                    entries,
                    next,
                },
                Some(resp_season),
            ));
        }
        let Some(cursor) = next else {
            break;
        };
        offset += count;
        trail.push((cursor, offset));
        after = Some(cursor);
    }

    let (response, response_season) = first_page.ok_or(Error::Unavailable)?;
    Ok(query.outcome(response, Vec::new(), false, explicit_jump, response_season))
}

type LastBoardPage = (Response, Vec<(Cursor, usize)>, Option<Season>);

#[allow(clippy::too_many_arguments)]
pub(super) async fn resolve_jump_to_last(
    season: Option<Id>,
    format: Format,
    track: Track,
    league: League,
    division: Option<u8>,
    players: BoardPlayers,
    known: Vec<(Cursor, usize)>,
    cancel: &AtomicBool,
    mut fetch: impl AsyncFnMut(Request) -> Result<Response, Error>,
) -> Result<BoardOutcome, Error> {
    let query = BoardQuery {
        season,
        format,
        track,
        league,
        division,
        players,
    };
    let mut trail = known;
    let mut after = trail.last().map(|(cursor, _)| *cursor);
    let mut offset = trail.last().map_or(0, |(_, off)| *off);
    let mut last_ok: Option<LastBoardPage> = None;

    for step in 0..MAX_SELF_PAGES {
        if cancel.load(Ordering::Acquire) {
            return Err(Error::Busy);
        }
        let response = match fetch(query.board_request(after)).await {
            Ok(r) => r,
            Err(err) => {
                if let Some((resp, pages, resp_season)) = last_ok {
                    return Ok(query.outcome(resp, pages, false, true, resp_season));
                }
                return Err(err);
            }
        };
        let Response::Board {
            season: resp_season,
            entries,
            next,
        } = response
        else {
            return Ok(BoardOutcome {
                response,
                resolved: None,
            });
        };
        let count = entries.len();
        if let Some(cursor) = next
            && step + 1 < MAX_SELF_PAGES
        {
            last_ok = Some((
                Response::Board {
                    season: resp_season.clone(),
                    entries,
                    next,
                },
                trail.clone(),
                Some(resp_season),
            ));
            offset += count;
            trail.push((cursor, offset));
            after = Some(cursor);
            continue;
        }
        return Ok(query.outcome(
            Response::Board {
                season: resp_season.clone(),
                entries,
                next,
            },
            trail,
            false,
            true,
            Some(resp_season),
        ));
    }

    let (resp, pages, resp_season) = last_ok.ok_or(Error::Unavailable)?;
    Ok(query.outcome(resp, pages, false, true, resp_season))
}
