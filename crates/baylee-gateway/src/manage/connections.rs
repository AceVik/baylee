//! How connections held and how fast the games answered: `GET
//! /manage/statistics/connections`.

use std::sync::Arc;

use axum::Router;
use axum::extract::{Query, State};
use axum::response::{Json, Response};
use axum::routing::get;
use baylee_db::manage::connections::{self as store, Losses, Step};
use baylee_db::manage::tallies;
use serde::Serialize;
use time::OffsetDateTime;

use super::games::unsettled;
use super::period::{Kept, PeriodAsked, period};
use crate::Shared;
use crate::admin::db_failed;
use crate::blocks::iso;
use crate::metrics::Counted;

pub(super) fn routes() -> Router<Shared> {
    Router::new().route("/manage/statistics/connections", get(connections))
}

/// `GET /manage/statistics/connections`.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageConnections {
    /// @description This gateway's clock when it counted.
    /// @openapi format: date-time
    at: String,
    /// @description How many days it covers.
    days: u16,
    /// @description How many finished games are still to be read before every
    /// game is in it.
    waiting: i64,
    /// @description Since when answers are timed.
    /// @openapi format: date-time
    answers_since: Option<String>,
    /// @description The period.
    now: ConnectionCounts,
    /// @description The one before it.
    before: ConnectionCounts,
    /// @description The answers for each hour of the day in UTC, from midnight,
    /// all days of the period together.
    hours: Vec<AnswerCounts>,
}

/// A period's sums over the chairs of people, from the records of its games.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ConnectionCounts {
    /// @description The games they are of.
    games: i64,
    /// @description Games in which a connection was lost.
    games_with_a_loss: i64,
    /// @description How often one was lost.
    lost: i64,
    /// @description How often its player was back before the house sat down.
    back: i64,
    /// @description How often the house sat down for one who was gone.
    stood_in: i64,
    /// @description Chairs that lost while the house still sat there for them.
    games_lost: i64,
    /// @description How often a decision's clock ran out.
    clocks: i64,
    /// @description Games in which one did.
    games_with_a_clock: i64,
    /// @description How fast the games answered.
    answers: AnswerCounts,
}

/// How long the games took to answer a player's action, without the player's own
/// network.
/// @openapi
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub(crate) struct AnswerCounts {
    /// @description How many were timed.
    count: i64,
    /// @description Half were at least this fast, in milliseconds: the upper end
    /// of a step of a fixed scale, each a third longer than the one before.
    median_ms: Option<u32>,
    /// @description 95 of 100 were at least this fast.
    p95_ms: Option<u32>,
}

impl AnswerCounts {
    fn of(counted: &Counted) -> Self {
        Self {
            count: counted.all(),
            median_ms: counted.within(50),
            p95_ms: counted.within(95),
        }
    }
}

/// The answers of each hour, and all together.
fn answers(steps: &[Step]) -> (Vec<AnswerCounts>, AnswerCounts) {
    let mut hours = vec![Counted::default(); 24];
    let mut all = Counted::default();
    for of in steps {
        all.add(of.step, of.answers);
        if let Some(hour) = usize::try_from(of.hour)
            .ok()
            .and_then(|at| hours.get_mut(at))
        {
            hour.add(of.step, of.answers);
        }
    }
    (
        hours.iter().map(AnswerCounts::of).collect(),
        AnswerCounts::of(&all),
    )
}

fn sums(of: &Losses, answers: AnswerCounts) -> ConnectionCounts {
    ConnectionCounts {
        games: of.games,
        games_with_a_loss: of.games_with_a_loss,
        lost: of.lost,
        back: of.back,
        stood_in: of.sat_down,
        games_lost: of.games_lost,
        clocks: of.clocks,
        games_with_a_clock: of.games_with_a_clock,
        answers,
    }
}

/// `GET /manage/statistics/connections`: how a period's connections held.
///
/// @route GET /manage/statistics/connections
/// @scope public
/// @operation-id `manage_connections`
/// @summary How connections held at a gateway, for its administrator
/// @description Sums over the games of the last 7, 30, 90 or 365 UTC days beside
/// as many days before: how often a player's connection was lost and came back,
/// how often the house sat down and the game was lost, how often a clock ran out,
/// and how fast the games answered by the hour. Nobody is named. Counted at most
/// once a minute for each period, of 90 days or more every ten minutes. A read is
/// not logged.
/// @tag Administration
/// @security bearer
/// @query-params `$PeriodAsked`
/// @return 200: `$ManageConnections` "The period and the one before"
/// @return 400: `$ErrorBody` "Another number of days"
/// @return 500: `$ErrorBody` "It could not be counted"
/// @return 503: `$ErrorBody` "It is still being counted: ask again after `Retry-After` seconds"
/// @insert `ManageRefusals`
async fn connections(
    State(state): State<Shared>,
    Query(asked): Query<PeriodAsked>,
) -> Result<Json<Kept<ManageConnections>>, Response> {
    let days = period(asked.days)?;
    let counting = Arc::clone(&state);
    let make = async move {
        let at = OffsetDateTime::now_utc();
        let failed = |e: sea_orm::DbErr| db_failed(&e);
        let told = store::of(&counting.db, at, days).await.map_err(failed)?;
        let (hours, all) = answers(&told.answers);
        let (_, all_before) = answers(&told.answers_before);
        Ok(ManageConnections {
            at: iso(at),
            days,
            waiting: tallies::waiting(&counting.db, at, &unsettled(&counting))
                .await
                .map_err(failed)?,
            answers_since: told.answers_since,
            now: sums(&told.now, all),
            before: sums(&told.before, all_before),
            hours,
        })
    };
    let counts = &state.manage.sums.connections;
    Ok(Json(Kept(
        counts.or(&state.manage.turns, days, days, make).await?,
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_hour_without_an_answer_has_no_median() {
        let step = |hour, step, answers| Step {
            hour,
            step,
            answers,
        };
        let (hours, all) = answers(&[step(0, 0, 3), step(23, 8, 97), step(24, 8, 1)]);
        let of = |count, median, p95| AnswerCounts {
            count,
            median_ms: median,
            p95_ms: p95,
        };
        assert_eq!(hours.len(), 24);
        assert_eq!(
            (hours[0], hours[23]),
            (of(3, Some(1), Some(1)), of(97, Some(10), Some(10)))
        );
        assert_eq!(hours[1], AnswerCounts::default());
        assert_eq!(all.count, 101);
    }
}
