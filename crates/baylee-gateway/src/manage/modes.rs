//! What people play and how it goes: `GET /manage/statistics/modes`.

use std::sync::Arc;

use axum::Router;
use axum::extract::{Query, State};
use axum::response::{Json, Response};
use axum::routing::get;
use baylee_db::manage::modes::{self as store, Mode};
use serde::Serialize;
use time::OffsetDateTime;

use super::games::{KINDS, unsettled};
use super::period::{Kept, PeriodAsked, period};
use crate::Shared;
use crate::admin::db_failed;
use crate::blocks::iso;

pub(super) fn routes() -> Router<Shared> {
    Router::new().route("/manage/statistics/modes", get(modes))
}

/// `GET /manage/statistics/modes`.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageModes {
    /// @description This gateway's clock when it counted.
    /// @openapi format: date-time
    at: String,
    /// @description How many days it covers.
    days: u16,
    /// @description Each kind played in either period.
    modes: Vec<ModeRow>,
}

/// One kind of game.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ModeRow {
    /// @description Which, as in `GET /manage/games`.
    kind: &'static str,
    /// @description The period.
    now: ModeCounts,
    /// @description The one before it.
    before: ModeCounts,
}

/// What became of the games of one kind a person sat in.
/// @openapi
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub(crate) struct ModeCounts {
    /// @description Begun, those that are being played among them.
    begun: i64,
    /// @description A person won.
    won: i64,
    /// @description Somebody won who is no person.
    lost: i64,
    /// @description Drawn.
    drawn: i64,
    /// @description Of `won` and `lost`, those that ended because a side gave up.
    given_up: i64,
    /// @description Everybody left.
    abandoned: i64,
    /// @description Ended without a result: closed by an administrator, or
    /// stopped.
    void: i64,
    /// @description The median length of those that ended.
    median_secs: Option<i64>,
}

fn counts(modes: &[Mode], kind: &str) -> Option<ModeCounts> {
    let of = modes.iter().find(|of| of.kind == kind)?;
    Some(ModeCounts {
        begun: of.begun,
        won: of.won,
        lost: of.lost,
        drawn: of.drawn,
        given_up: of.given_up,
        abandoned: of.abandoned,
        void: of.void,
        median_secs: of.median_secs,
    })
}

/// `GET /manage/statistics/modes`: what a period's players played.
///
/// @route GET /manage/statistics/modes
/// @scope public
/// @operation-id `manage_modes`
/// @summary What people play at a gateway, for its administrator
/// @description Each kind of game a person sat in during the last 7, 30, 90 or
/// 365 UTC days beside as many days before: how many were begun, won, lost, given
/// up and left. The floors of the Tower and the Daily and Weekly tasks are Baylee
/// Central's to tell. Counted at most once a minute for each period, of 90 days or
/// more every ten minutes. A read is not logged.
/// @tag Administration
/// @security bearer
/// @query-params `$PeriodAsked`
/// @return 200: `$ManageModes` "The period and the one before"
/// @return 400: `$ErrorBody` "Another number of days"
/// @return 500: `$ErrorBody` "It could not be counted"
/// @return 503: `$ErrorBody` "It is still being counted: ask again after `Retry-After` seconds"
/// @insert `ManageRefusals`
async fn modes(
    State(state): State<Shared>,
    Query(asked): Query<PeriodAsked>,
) -> Result<Json<Kept<ManageModes>>, Response> {
    let days = period(asked.days)?;
    let counting = Arc::clone(&state);
    let make = async move {
        let at = OffsetDateTime::now_utc();
        let [now, before] = store::of(&counting.db, at, days, &unsettled(&counting))
            .await
            .map_err(|e| db_failed(&e))?;
        let both = |kind| match (counts(&now, kind), counts(&before, kind)) {
            (None, None) => None,
            (now, before) => Some(ModeRow {
                kind,
                now: now.unwrap_or_default(),
                before: before.unwrap_or_default(),
            }),
        };
        Ok(ManageModes {
            at: iso(at),
            days,
            modes: KINDS.into_iter().filter_map(both).collect(),
        })
    };
    let counts = &state.manage.sums.modes;
    Ok(Json(Kept(
        counts.or(&state.manage.turns, days, days, make).await?,
    )))
}
