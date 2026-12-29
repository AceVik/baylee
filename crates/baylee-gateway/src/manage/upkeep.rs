//! Tidying up the gateway's store as an administrator orders it: a closed list
//! of tasks, each a function of `baylee_db::manage::upkeep` and none of them a
//! statement anybody sends. One at a time, behind the answer: how the last one
//! of each kind ended stands in the store, and `GET /manage/settings` tells it.

use std::time::Instant;

use axum::http::StatusCode;
use baylee_db::manage::settings::{self as store, Setting};
use baylee_db::manage::upkeep::{self, Anew};
use parking_lot::Mutex;
use sea_orm::DbErr;
use serde::Serialize;
use time::OffsetDateTime;

use crate::admin::{Refusal, db_failed};
use crate::blocks::iso;
use crate::{Shared, err};

/// What can be done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Task {
    /// The database looks anew at what its tables hold.
    Analyse,
    /// The room of rows that are gone goes back to their tables.
    Vacuum,
    /// The sums of the finished games are counted anew.
    Tallies,
}

impl Task {
    const ALL: [Self; 3] = [Self::Analyse, Self::Vacuum, Self::Tallies];

    const fn key(self) -> &'static str {
        match self {
            Self::Analyse => "analyse",
            Self::Vacuum => "vacuum",
            Self::Tallies => "tallies",
        }
    }

    fn row(self) -> String {
        format!("upkeep.{}", self.key())
    }

    async fn run(self, state: &Shared) -> Result<(), DbErr> {
        match self {
            Self::Analyse => upkeep::analyse(&state.db).await,
            Self::Vacuum => upkeep::vacuum(&state.db).await,
            Self::Tallies => match upkeep::count_anew(&state.db).await? {
                Anew::Waits(games) => {
                    tracing::info!(games, "the finished games are counted anew");
                    Ok(())
                }
                Anew::Gone(games) => Err(DbErr::Custom(format!(
                    "the records of {games} counted games are gone"
                ))),
            },
        }
    }
}

/// The task that runs now, and since when.
#[derive(Default)]
pub(crate) struct Upkeep(Mutex<Option<(Task, OffsetDateTime)>>);

/// The store's upkeep, in `GET /manage/settings`.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageUpkeep {
    /// @description The task that runs now, `null` for none. One runs at a time.
    running: Option<UpkeepNow>,
    /// @description What can be ordered.
    tasks: Vec<UpkeepTask>,
}

/// The upkeep that runs now.
/// @openapi
#[derive(Serialize)]
pub(crate) struct UpkeepNow {
    /// @description Which.
    task: &'static str,
    /// @description Since when.
    /// @openapi format: date-time
    since: String,
}

/// A task of the store's upkeep.
/// @openapi
#[derive(Serialize)]
pub(crate) struct UpkeepTask {
    /// @description Which: `analyse` (the database looks anew at what its
    /// tables hold, so that its questions are planned by it), `vacuum` (the
    /// room of rows that are gone is used again; reading and writing go on),
    /// `tallies` (the sums of the finished games are counted anew from their
    /// records).
    key: &'static str,
    /// @description Whether it can be done: `tallies` only while every record
    /// it was counted from is still here.
    possible: bool,
    /// @description When it last ended, `null` for never.
    /// @openapi format: date-time
    last: Option<String>,
    /// @description How long it took then, in milliseconds.
    took_ms: Option<u64>,
    /// @description Whether it was done then; the log says why it was not.
    done: Option<bool>,
}

/// How the last one ended, as its row has it.
fn written(done: bool, took_ms: u128) -> String {
    format!("{} {took_ms}", if done { "done" } else { "failed" })
}

/// Reads [`written`].
fn read(value: &str) -> Option<(bool, u64)> {
    let (how, took) = value.split_once(' ')?;
    let done = match how {
        "done" => true,
        "failed" => false,
        _ => return None,
    };
    Some((done, took.parse().ok()?))
}

/// How the upkeep stands; `rows` is what the store has.
pub(super) async fn stand(state: &Shared, rows: &[Setting]) -> Result<ManageUpkeep, DbErr> {
    let whole = upkeep::gone(&state.db).await? == 0;
    let running = *state.upkeep.0.lock();
    let tasks = Task::ALL.map(|task| {
        let row = rows.iter().find(|row| row.key == task.row());
        let last = row.and_then(|row| Some((row.changed_at, read(&row.value)?)));
        UpkeepTask {
            key: task.key(),
            possible: whole || task != Task::Tallies,
            last: last.map(|(at, _)| iso(at)),
            took_ms: last.map(|(_, (_, took))| took),
            done: last.map(|(_, (done, _))| done),
        }
    });
    Ok(ManageUpkeep {
        running: running.map(|(task, since)| UpkeepNow {
            task: task.key(),
            since: iso(since),
        }),
        tasks: tasks.into(),
    })
}

/// Begins the task called `task` and answers at once.
pub(super) async fn begin(state: &Shared, task: &str) -> Result<(), Refusal> {
    let task = Task::ALL
        .into_iter()
        .find(|of| of.key() == task)
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "there is no such task"))?;
    if task == Task::Tallies && upkeep::gone(&state.db).await.map_err(|e| db_failed(&e))? > 0 {
        return Err(err(
            StatusCode::CONFLICT,
            "the records of some counted games are gone, and counted anew they would be missing",
        ));
    }
    {
        let mut running = state.upkeep.0.lock();
        if running.is_some() {
            return Err(err(StatusCode::CONFLICT, "another task is still at work"));
        }
        *running = Some((task, OffsetDateTime::now_utc()));
    }
    let state = state.clone();
    tokio::spawn(async move {
        let began = Instant::now();
        let ended = task.run(&state).await;
        if let Err(e) = &ended {
            tracing::error!(task = task.key(), "the store's upkeep was not done: {e}");
        }
        let how = written(ended.is_ok(), began.elapsed().as_millis());
        if let Err(e) = store::set(&state.db, &task.row(), &how, None).await {
            tracing::warn!(task = task.key(), "how it ended was not written down: {e}");
        }
        *state.upkeep.0.lock() = None;
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn how_a_task_ended_is_written_and_read_back() {
        for (done, took) in [(true, 0), (false, 86_400_000)] {
            assert_eq!(read(&written(done, took.into())), Some((done, took)));
        }
        for junk in ["", "done", "done x", "maybe 5"] {
            assert_eq!(read(junk), None, "{junk}");
        }
        for task in Task::ALL {
            assert!(task.row().len() <= 80);
        }
    }
}
