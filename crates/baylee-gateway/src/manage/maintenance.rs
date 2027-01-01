//! The orders that begin and end a maintenance (`crate::maintenance`), and how
//! one stands for the page.

use crate::audit::Receipt;
use axum::http::StatusCode;
use serde::Serialize;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::admin::{Refusal, db_failed};
use crate::blocks::iso;
use crate::maintenance::{self, NotBegun, Planned};
use crate::moderation::By;
use crate::{Shared, err};

/// The maintenance, in `GET /manage/settings`.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageMaintenance {
    /// @description The one that is planned or under way, `null` for none.
    planned: Option<MaintenanceNow>,
    /// @description How many of the games that run now one that ends games
    /// would end: those in rooms, against the AI among them, and the lab's.
    ends: usize,
    /// @description How many it would leave: ranked games, challenges, the
    /// Tower, a draft's and the Adventure's. They go on whatever is ordered.
    stays: usize,
}

/// A maintenance that is planned or under way.
/// @openapi
#[derive(Serialize)]
pub(crate) struct MaintenanceNow {
    /// @description The announcement also identifies the plan an administrator can cancel.
    plan: String,
    /// @description From when on no new game starts.
    /// @openapi format: date-time
    begins: String,
    /// @description When it is over by itself.
    /// @openapi format: date-time
    ends: String,
    /// @description Whether the games that count for nothing are ended when it
    /// begins.
    end_games: bool,
}

impl From<Planned> for MaintenanceNow {
    fn from(planned: Planned) -> Self {
        Self {
            plan: planned.said.to_string(),
            begins: iso(planned.begins),
            ends: iso(planned.ends),
            end_games: planned.end_games,
        }
    }
}

/// How it stands, and what one would do now.
pub(super) fn stand(state: &Shared) -> ManageMaintenance {
    let fate = maintenance::fate(state);
    ManageMaintenance {
        planned: state.maintenance.planned().map(Into::into),
        ends: fate.end.len(),
        stays: fate.stay,
    }
}

/// Plans one. How long it may take and how far ahead it may be is said by the
/// order's own list.
pub(super) async fn begin(
    state: &Shared,
    begins: OffsetDateTime,
    minutes: u16,
    end_games: bool,
    text: Option<&str>,
    by: &By,
    receipt: &mut Receipt,
) -> Result<(), Refusal> {
    let begun = maintenance::begin(state, begins, minutes, end_games, text, by, receipt).await;
    begun.map_err(|why| match why {
        NotBegun::Date => err(StatusCode::BAD_REQUEST, "choose a future maintenance time"),
        NotBegun::Another => err(
            StatusCode::CONFLICT,
            "a maintenance is planned already: end that one first",
        ),
        NotBegun::Untold => err(
            StatusCode::CONFLICT,
            "as many announcements hold as may: take one back, so that this one can be told",
        ),
        NotBegun::Store(e) => db_failed(&e),
    })
}

/// Ends it, or calls the planned one off.
pub(super) async fn end(
    state: &Shared,
    by: &By,
    plan: Option<Uuid>,
    receipt: &mut Receipt,
) -> Result<(), Refusal> {
    if maintenance::end(state, &by.admin, plan, Some(receipt))
        .await
        .map_err(|e| db_failed(&e))?
    {
        Ok(())
    } else {
        Err(err(StatusCode::CONFLICT, "there is no maintenance to end"))
    }
}
