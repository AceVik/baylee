//! What an administrator opens this for: whether it is well, what wants them,
//! and what happened since they were last here. The notices are the rules'
//! ([`crate::alerts`]); what happened is out of the store: the starts, other
//! administrators' orders, errors nobody saw before, and when most people were
//! here.

use axum::Router;
use axum::extract::{Query, State};
use axum::response::Json;
use axum::routing::get;
use baylee_db::manage::{audit, faults, machine};
use serde::{Deserialize, Serialize};
use time::{Duration, OffsetDateTime};

use super::Administrator;
use super::machine::backup::{self, BackupNow};
use super::minute::Minute;
use super::orders::by;
use crate::Shared;
use crate::admin::{Refusal, db_failed};
use crate::alerts::{Notice, Rule};
use crate::blocks::iso;
use crate::faults::Fault;

/// How far back somebody may have been here last: as far as anything is kept.
const MAX_DAYS: i64 = 90;
/// How many starts and new kinds of error are told.
const MAX_STARTS: u32 = 5;
const MAX_NEW: u32 = 3;

pub(super) fn routes() -> Router<Shared> {
    Router::new().route("/manage/today", get(today))
}

/// Since when `GET /manage/today` tells what happened.
/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TodayAsked {
    /// @description When the administrator was last here, in Unix seconds; the
    /// last day where it is left out, and 90 days back at most.
    since: Option<i64>,
}

/// `GET /manage/today`.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageToday {
    /// @description When this was answered.
    /// @openapi format: date-time
    at: String,
    /// @description What wants an administrator now, the gravest first. Each ends
    /// by itself once what it says is over.
    notices: Vec<NoticeNow>,
    /// @description People here.
    people: ThenAndNow,
    /// @description Running games.
    games: ThenAndNow,
    /// @description How long games took to answer over the last minutes, in
    /// milliseconds.
    answer_ms: ThenAndNow,
    /// @description The requests that failed (`5xx`) in the last hour.
    errors: ThenAndNow,
    /// @description The share of all cores that was busy over the last minutes.
    cpu: ThenAndNow,
    /// @description The share of memory in use.
    memory: ThenAndNow,
    /// @description The share of the fullest disk in use. A day ago it was that of
    /// the disk the system lies on, and is told only where there is one disk.
    disk: ThenAndNow,
    /// @description The last backup, where the operator lets the gateway know
    /// (`BAYLEE_BACKUP_STAMP`).
    backup: Option<BackupNow>,
    /// @description Whether they do.
    backups: bool,
    /// @description Whether the server's helper is to say how the backups stand
    /// and has not yet.
    backup_awaited: bool,
    /// @description Since when `starts`, `orders`, `new_errors` and `peak` are.
    /// @openapi format: date-time
    since: String,
    /// @description When this gateway started, the newest first, 5 at most.
    starts: Vec<StartNow>,
    /// @description What other administrators ordered; `null` for nothing.
    orders: Option<OrdersNow>,
    /// @description Kinds of error that came for the first time in 90 days, the
    /// newest first, 3 at most.
    new_errors: Vec<NewFault>,
    /// @description When most people were here, by the quarter of an hour.
    peak: Option<PeakNow>,
}

/// Something now, and in the same hour of the day before.
/// @openapi
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub(crate) struct ThenAndNow {
    /// @description Now; `null` where nothing was measured.
    now: Option<f64>,
    /// @description The mean of the same hour a day ago.
    before: Option<f64>,
}

/// Something that wants an administrator.
/// @openapi
#[derive(Serialize)]
pub(crate) struct NoticeNow {
    /// @description What it is. A client that does not know the word shows that
    /// there is something.
    rule: Rule,
    /// @description What it is about, where the rule alone does not say: a part
    /// of the gateway, a place on a disk or a game's id.
    object: Option<String>,
    /// @description How much, in the unit the rule names.
    value: Option<f64>,
    /// @description Whether something fails already, and does not merely
    /// threaten to.
    grave: bool,
    /// @description Since when.
    /// @openapi format: date-time
    since: Option<String>,
}

/// A start of the gateway.
/// @openapi
#[derive(Serialize)]
pub(crate) struct StartNow {
    /// @description When.
    /// @openapi format: date-time
    at: String,
    /// @description The version that started.
    version: String,
    /// @description Whether it was another one than before.
    update: bool,
}

/// Other administrators' orders.
/// @openapi
#[derive(Serialize)]
pub(crate) struct OrdersNow {
    /// @description How many.
    orders: i64,
    /// @description When the last was given.
    /// @openapi format: date-time
    last_at: String,
}

/// A kind of error nobody saw before.
/// @openapi
#[derive(Serialize)]
pub(crate) struct NewFault {
    #[serde(flatten)]
    fault: Fault,
    /// @description How often it has come since.
    times: i64,
    /// @description When it came first.
    /// @openapi format: date-time
    at: String,
}

/// When most people were here.
/// @openapi
#[derive(Serialize)]
pub(crate) struct PeakNow {
    /// @description When that quarter of an hour began.
    /// @openapi format: date-time
    at: String,
    /// @description How many, as its mean.
    people: f64,
}

impl From<Notice> for NoticeNow {
    fn from(notice: Notice) -> Self {
        Self {
            rule: notice.rule,
            object: notice.object,
            value: notice.value,
            grave: notice.grave,
            since: moment(notice.since),
        }
    }
}

fn moment(secs: u64) -> Option<String> {
    let secs = i64::try_from(secs).ok()?;
    OffsetDateTime::from_unix_timestamp(secs).ok().map(iso)
}

/// The last that was read for this page.
#[derive(Default)]
pub(crate) struct Held {
    yesterday: Minute<(), Yesterday>,
    /// By who asks and since when they do.
    since: Minute<(String, Option<i64>), Since>,
}

/// What the store tells of the time since somebody was last here.
struct Since {
    at: OffsetDateTime,
    starts: Vec<machine::Start>,
    /// How many orders others gave, and when the last.
    orders: (i64, Option<OffsetDateTime>),
    new: Vec<faults::Kind>,
    peak: Option<(i64, f64)>,
}

impl Since {
    async fn read(
        db: &sea_orm::DatabaseConnection,
        admin: &str,
        at: OffsetDateTime,
    ) -> Result<Self, sea_orm::DbErr> {
        Ok(Self {
            at,
            starts: machine::starts(db, at, MAX_STARTS).await?,
            orders: audit::others(db, admin, at).await?,
            new: faults::new_since(db, at, MAX_NEW).await?,
            peak: machine::highest(db, "people", at).await?,
        })
    }
}

/// `GET /manage/today`: whether this gateway is well, and what happened.
///
/// @route GET /manage/today
/// @scope public
/// @operation-id `manage_today`
/// @summary What wants a gateway's administrator, and what happened since they were last here
/// @description The notices of a closed list of rules, the gateway in a few
/// figures beside those of the same hour a day ago, and since `since`: its
/// starts, how many orders other administrators gave, the errors nobody saw
/// before, and when most people were here. What the store tells of it is read
/// once a minute at most. Nobody is named. A read is not logged.
/// @tag Administration
/// @security bearer
/// @query-params `$TodayAsked`
/// @insert `ManageRefusals`
async fn today(
    State(state): State<Shared>,
    axum::Extension(admin): axum::Extension<Administrator>,
    Query(TodayAsked { since }): Query<TodayAsked>,
) -> Result<Json<ManageToday>, Refusal> {
    let now = OffsetDateTime::now_utc();
    let at = since
        .and_then(|secs| OffsetDateTime::from_unix_timestamp(secs).ok())
        .unwrap_or(now - Duration::days(1))
        .clamp(now - Duration::days(MAX_DAYS), now);
    let held = &state.manage.today;
    let yesterday = held.yesterday.or((), async {
        let yesterday = Yesterday::of(&state, now).await;
        yesterday.map_err(|e| db_failed(&e))
    });
    let yesterday = yesterday.await?;
    let admin = by(&admin).admin;
    let since = held.since.or((admin.clone(), since), async {
        let since = Since::read(&state.db, &admin, at).await;
        since.map_err(|e| db_failed(&e))
    });
    let since = since.await?;
    let (orders, last_at) = since.orders;
    let lately = state.metrics.lately(crate::auth::now_secs());
    let machine = state.metrics.machine();
    let memory = state.metrics.memory();
    let fullest = machine
        .disks
        .iter()
        .map(|disk| share(disk.used, disk.total));
    let running = {
        let lobby = state.lobby.lock();
        lobby.running().count()
    };
    let compared = |now: Option<f64>, what: &str| ThenAndNow {
        now,
        before: yesterday.mean(what),
    };
    let of = |total: Option<u64>, used: ThenAndNow| ThenAndNow {
        // Kept in bytes: the share of what there is now.
        before: used.before.zip(total).map(|(used, of)| used / float(of)),
        ..used
    };
    let one_disk = machine.disks.first().filter(|_| machine.disks.len() == 1);
    let count = |count: usize| u32::try_from(count).ok().map(f64::from);
    let known = backup::known().await;
    Ok(Json(ManageToday {
        at: iso(now),
        notices: state
            .manage
            .alerts
            .now()
            .into_iter()
            .map(Into::into)
            .collect(),
        people: compared(count(crate::admin::online_ids(&state).len()), "people"),
        games: compared(count(running), "games"),
        answer_ms: compared(lately.answer_ms, "answer_ms"),
        errors: ThenAndNow {
            now: Some(float(lately.errors)),
            // Kept as so many a minute.
            before: yesterday.mean("errors").map(|errors| errors * 60.0),
        },
        cpu: compared(lately.cpu, "cpu"),
        memory: of(
            memory.map(|(total, _)| total),
            compared(memory.map(|(total, used)| share(used, total)), "mem_used"),
        ),
        disk: of(
            one_disk.map(|disk| disk.total),
            compared(fullest.reduce(f64::max), "disk_used"),
        ),
        backup: known.last,
        backups: known.told_of,
        backup_awaited: known.awaited,
        since: iso(since.at),
        starts: starts_now(&since.starts, since.at),
        orders: last_at.map(|at| OrdersNow {
            orders,
            last_at: iso(at),
        }),
        new_errors: since
            .new
            .iter()
            .map(|kind| NewFault {
                fault: Fault::read(&kind.what),
                times: kind.times,
                at: iso(kind.first_at),
            })
            .collect(),
        peak: since
            .peak
            .filter(|(_, people)| *people > 0.0)
            .and_then(|(at, people)| {
                let at = OffsetDateTime::from_unix_timestamp(at).ok()?;
                Some(PeakNow {
                    at: iso(at),
                    people,
                })
            }),
    }))
}

#[expect(clippy::cast_precision_loss, reason = "bytes and counts")]
const fn float(of: u64) -> f64 {
    of as f64
}

fn share(used: u64, total: u64) -> f64 {
    float(used) / float(total.max(1))
}

/// The starts after `since`, each beside the one before it.
fn starts_now(starts: &[machine::Start], since: OffsetDateTime) -> Vec<StartNow> {
    starts
        .iter()
        .enumerate()
        .filter(|(_, start)| start.at > since)
        .map(|(n, start)| StartNow {
            at: iso(start.at),
            version: start.version.clone(),
            update: starts
                .get(n + 1)
                .is_some_and(|before| before.version != start.version),
        })
        .collect()
}

/// What the store kept of the hour around this time a day ago.
struct Yesterday(Vec<machine::Kept>);

impl Yesterday {
    async fn of(state: &Shared, now: OffsetDateTime) -> Result<Self, sea_orm::DbErr> {
        let then = now.unix_timestamp() - 86_400;
        let hour = (then - 2_700, then + 900);
        machine::kept(&state.db, hour, machine::QUARTER)
            .await
            .map(Self)
    }

    fn mean(&self, what: &str) -> Option<f64> {
        let of = self.0.iter().filter(|kept| kept.what == what);
        let (sum, count) = of.fold((0.0, 0_u32), |(sum, count), kept| {
            (sum + kept.value, count + 1)
        });
        (count > 0).then(|| sum / f64::from(count))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_start_in_another_version_is_an_update() {
        let at = |hours: i64| OffsetDateTime::UNIX_EPOCH + Duration::hours(hours);
        let start = |hours, version: &str| machine::Start {
            at: at(hours),
            version: version.into(),
        };
        let starts = [
            start(9, "0.5.5"),
            start(8, "0.5.5"),
            start(7, "0.5.4"),
            start(2, "0.5.4"),
        ];
        let told: Vec<bool> = starts_now(&starts, at(5))
            .iter()
            .map(|s| s.update)
            .collect();
        assert_eq!(told, [false, true, false]);
        // The first start of all is no update.
        assert!(!starts_now(&starts[3..], at(1))[0].update);
    }
}
