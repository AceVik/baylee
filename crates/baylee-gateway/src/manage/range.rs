//! An inclusive range of UTC days, and the same number immediately before.
use crate::{
    Shared,
    admin::{Refusal, db_failed},
    err,
};
use axum::{
    Json, Router,
    extract::{Query, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use serde::{Deserialize, Serialize};
use std::{fmt::Write as _, sync::Arc};
use time::{Date, Duration, format_description::well_known::Iso8601};

pub(super) type Cache = super::Held<(Date, Date), Arc<RangeCounts>>;
const KEEP: std::time::Duration = std::time::Duration::from_secs(60);
const MAX_ROWS: usize = 32_000;
const MAX_BYTES: usize = 8 * 1024 * 1024;

pub(super) fn routes() -> Router<Shared> {
    Router::new().route("/manage/statistics/range", get(range))
}
/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Dates {
    /// @openapi format: date
    from: String,
    /// @openapi format: date
    until: String,
    #[serde(default)]
    csv: bool,
}

/// @openapi
#[derive(Serialize)]
pub(super) struct RangeCounts {
    from: String,
    until: String,
    before_from: String,
    before_until: String,
    listed_from: i64,
    /// @description No link between guests and accounts is stored.
    conversions: Option<u64>,
    more: bool,
    rows: Vec<RangeRow>,
}

/// @openapi
#[derive(Serialize)]
struct RangeRow {
    current: bool,
    series: String,
    day: Option<String>,
    label: String,
    n: i64,
    eligible: Option<i64>,
    seconds: Option<f64>,
    turns: Option<f64>,
}

fn date(text: &str) -> Option<Date> {
    if text.len() != 10 || !super::games::is_day(text) {
        return None;
    }
    Date::parse(text, &Iso8601::DEFAULT)
        .ok()
        .filter(|d| d.year() >= 1900)
}

fn cell(text: &str) -> String {
    let safe = if text.trim_start().starts_with(['=', '+', '-', '@'])
        || text.starts_with(['\r', '\n', '\t'])
    {
        "'"
    } else {
        ""
    };
    format!("\"{safe}{}\"", text.replace('"', "\"\""))
}

impl RangeCounts {
    /// Charge the vector's full allocation, including unused slots,
    /// then each string's allocation. No truncated label is shown.
    fn fill(&mut self, rows: impl ExactSizeIterator<Item = RangeRow>) {
        self.rows = Vec::with_capacity(rows.len().min(MAX_ROWS));
        let mut bytes = size_of::<Self>()
            + self.from.capacity()
            + self.until.capacity()
            + self.before_from.capacity()
            + self.before_until.capacity()
            + self.rows.capacity() * size_of::<RangeRow>();
        for row in rows {
            bytes += row.series.capacity()
                + row.label.capacity()
                + row.day.as_ref().map_or(0, String::capacity);
            if bytes > MAX_BYTES || self.rows.len() == MAX_ROWS {
                self.more = true;
                break;
            }
            self.rows.push(row);
        }
    }

    fn csv(&self) -> String {
        let mut out = String::from("from,until,series,day,label,n,eligible,seconds,turns\r\n");
        for r in &self.rows {
            let (start, end) = if r.current {
                (&self.from, &self.until)
            } else {
                (&self.before_from, &self.before_until)
            };
            let _ = write!(
                out,
                "{start},{end},{},{},{},{},{},{},{}\r\n",
                r.series,
                r.day.as_deref().unwrap_or_default(),
                cell(&r.label),
                r.n,
                r.eligible.as_ref().map_or_default(ToString::to_string),
                r.seconds.as_ref().map_or_default(ToString::to_string),
                r.turns.as_ref().map_or_default(ToString::to_string)
            );
        }
        out
    }
}

fn shown(r: baylee_db::manage::range::Row) -> RangeRow {
    let card = matches!(&*r.series, "commander" | "card")
        .then(|| r.label.parse().ok().and_then(crate::blocks::pool_name))
        .flatten();
    RangeRow {
        current: r.current,
        series: r.series,
        day: r.day,
        label: card.map_or(r.label, str::to_owned),
        n: r.n,
        eligible: r.eligible,
        seconds: r.seconds,
        turns: r.turns,
    }
}

/// @route GET /manage/statistics/range
/// @scope public
/// @operation-id `manage_statistics_range`
/// @summary Compare up to 400 UTC days with the period before, as JSON or CSV
/// @tag Administration
/// @security bearer
/// @query-params `$Dates`
/// @return 200: `$RangeCounts` "Both periods, or CSV when requested"
/// @return 400: `$ErrorBody` "Invalid date range"
/// @insert `ManageRefusals`
async fn range(State(state): State<Shared>, Query(q): Query<Dates>) -> Result<Response, Refusal> {
    let refused = || err(StatusCode::BAD_REQUEST, "expected one to 400 UTC days");
    let from = date(&q.from).ok_or_else(refused)?;
    let until = date(&q.until).ok_or_else(refused)?;
    let days = (until - from).whole_days() + 1;
    if !(1..=400).contains(&days) {
        return Err(refused());
    }
    let data = state
        .manage
        .range
        .for_time((from, until), KEEP, async {
            let listed_from = state.manage.listed_from();
            let result = baylee_db::manage::range::compare(
                &state.db,
                from,
                until,
                listed_from,
                super::games::unsettled(&state),
            )
            .await
            .map_err(|e| db_failed(&e))?;
            let mut counts = RangeCounts {
                from: q.from,
                until: q.until,
                before_from: (from - Duration::days(days)).to_string(),
                before_until: (from - Duration::DAY).to_string(),
                listed_from,
                conversions: None,
                more: result.missing_returns,
                rows: Vec::new(),
            };
            counts.fill(result.rows.into_iter().map(shown));
            Ok::<_, Refusal>(Arc::new(counts))
        })
        .await?;
    if q.csv {
        Ok((
            [
                (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
                (
                    header::CONTENT_DISPOSITION,
                    "attachment; filename=statistics.csv",
                ),
            ],
            data.csv(),
        )
            .into_response())
    } else {
        Ok(Json(data.as_ref()).into_response())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty() -> RangeCounts {
        RangeCounts {
            from: String::new(),
            until: String::new(),
            before_from: String::new(),
            before_until: String::new(),
            listed_from: 5,
            conversions: None,
            more: false,
            rows: Vec::new(),
        }
    }

    #[tokio::test(start_paused = true)]
    async fn one_range_is_held_and_expires_even_without_another_reader() {
        let held = Cache::new();
        let ask = |from| {
            held.for_time((from, Date::MAX), KEEP, async {
                Ok::<_, ()>(Arc::new(empty()))
            })
        };
        let first = ask(Date::MIN).await.unwrap();
        assert!(Arc::ptr_eq(&first, &ask(Date::MIN).await.unwrap()));
        let last = ask(Date::MAX).await.unwrap();
        assert_eq!(Arc::strong_count(&first), 1);
        assert_eq!(Arc::strong_count(&last), 2);
        tokio::time::sleep(KEEP + std::time::Duration::from_secs(1)).await;
        assert_eq!(Arc::strong_count(&last), 1);
    }

    #[test]
    fn a_long_label_cannot_grow_the_cached_range_past_its_budget() {
        let mut data = empty();
        data.fill([1, MAX_BYTES].into_iter().map(|n| RangeRow {
            current: true,
            series: "model".into(),
            day: None,
            label: String::with_capacity(n),
            n: 1,
            eligible: None,
            seconds: None,
            turns: None,
        }));
        assert!(data.more);
        assert_eq!(data.rows.len(), 1);
    }

    #[test]
    fn text_cannot_start_a_formula() {
        assert_eq!(super::cell("  =4,\"x\""), "\"'  =4,\"\"x\"\"\"");
    }
}
