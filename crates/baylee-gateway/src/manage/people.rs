//! When people play, and how many come, come back and stay away: `GET
//! /manage/statistics/people`. Counts only.

use std::sync::Arc;

use axum::Router;
use axum::extract::{Query, State};
use axum::response::{Json, Response};
use axum::routing::get;
use baylee_db::manage::people::{self as store, Hour};
use serde::Serialize;
use time::OffsetDateTime;

use super::period::{ComparedCount, Kept, PeriodAsked, period};
use crate::Shared;
use crate::admin::db_failed;
use crate::blocks::iso;

pub(super) fn routes() -> Router<Shared> {
    Router::new().route("/manage/statistics/people", get(people))
}

/// `GET /manage/statistics/people`.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManagePeople {
    /// @description This gateway's clock when it counted.
    /// @openapi format: date-time
    at: String,
    /// @description How many days it covers.
    days: u16,
    /// @description Games begun with a person at the table, for each day from
    /// Monday to Sunday a number for each hour, in UTC.
    hours: Vec<Vec<i64>>,
    /// @description The same in the period before.
    hours_before: Vec<Vec<i64>>,
    /// @description The accounts, guests among them, that played. A ranked chair
    /// has no account here and is not among them.
    players: ComparedCount,
    /// @description The accounts made, without guests.
    newcomers: ComparedCount,
    /// @description The guests made that still have their account.
    guests: ComparedCount,
    /// @description How often an account, no guest, was here again after more
    /// than 14 days; counted since `back_since`.
    back: ComparedCount,
    /// @description Since when that is counted.
    /// @openapi format: date-time
    back_since: Option<String>,
    /// @description The accounts there are, without guests.
    accounts: i64,
    /// @description Those not here for more than 14 days.
    away_14: i64,
    /// @description Those not here for more than 30 days.
    away_30: i64,
    /// @description Those nothing says it of.
    away_unknown: i64,
}

/// A week of hours.
fn week(hours: &[Hour]) -> Vec<Vec<i64>> {
    let mut week = vec![vec![0; 24]; 7];
    for of in hours {
        let day = usize::try_from(of.weekday - 1).ok();
        let day = day.and_then(|day| week.get_mut(day));
        let hour = usize::try_from(of.hour).ok();
        if let Some(games) = day.and_then(|day| day.get_mut(hour?)) {
            *games += of.games;
        }
    }
    week
}

/// `GET /manage/statistics/people`: when people played and how many came.
///
/// @route GET /manage/statistics/people
/// @scope public
/// @operation-id `manage_people`
/// @summary When people play at a gateway and how many come, for its administrator
/// @description Counts of the last 7, 30, 90 or 365 UTC days beside as many days
/// before: at which hours of the week games began, how many accounts played, were
/// made and came back, and how many are away now. Nobody is named. Counted at most
/// once a minute for each period, of 90 days or more every ten minutes. A read is
/// not logged.
/// @tag Administration
/// @security bearer
/// @query-params `$PeriodAsked`
/// @return 200: `$ManagePeople` "The period and the one before"
/// @return 400: `$ErrorBody` "Another number of days"
/// @return 500: `$ErrorBody` "It could not be counted"
/// @return 503: `$ErrorBody` "It is still being counted: ask again after `Retry-After` seconds"
/// @insert `ManageRefusals`
async fn people(
    State(state): State<Shared>,
    Query(asked): Query<PeriodAsked>,
) -> Result<Json<Kept<ManagePeople>>, Response> {
    let days = period(asked.days)?;
    let counting = Arc::clone(&state);
    let make = async move {
        let at = OffsetDateTime::now_utc();
        let store::People {
            now,
            before,
            back_since,
            away,
        } = store::of(&counting.db, at, days)
            .await
            .map_err(|e| db_failed(&e))?;
        let both = |of: fn(&store::Coming) -> i64| ComparedCount {
            now: of(&now),
            before: of(&before),
        };
        Ok(ManagePeople {
            at: iso(at),
            days,
            hours: week(&now.hours),
            hours_before: week(&before.hours),
            players: both(|of| of.players),
            newcomers: both(|of| of.accounts),
            guests: both(|of| of.guests),
            back: both(|of| of.back),
            back_since,
            accounts: away.accounts,
            away_14: away.away_14,
            away_30: away.away_30,
            away_unknown: away.away_unknown,
        })
    };
    let counts = &state.manage.sums.people;
    Ok(Json(Kept(
        counts.or(&state.manage.turns, days, days, make).await?,
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_week_begins_on_monday_at_midnight() {
        let of = |weekday, hour, games| Hour {
            weekday,
            hour,
            games,
        };
        let week = week(&[
            of(1, 0, 3),
            of(7, 23, 4),
            of(8, 0, 9),
            of(0, 0, 9),
            of(1, 24, 9),
        ]);
        assert_eq!((week[0][0], week[6][23]), (3, 4));
        assert_eq!(week.iter().flatten().sum::<i64>(), 7);
    }
}
