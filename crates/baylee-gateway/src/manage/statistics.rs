//! A period in counts: `GET /manage/statistics`. Every number is a sum over the
//! store (`baylee_db::manage::statistics`); nobody is named, and a commander or
//! a colour identity a handful of decks had is left out.

use std::collections::BTreeMap;

use std::sync::Arc;

use axum::Router;
use axum::extract::{Query, State};
use axum::response::{Json, Response};
use axum::routing::get;
use baylee_db::manage::statistics::{self as store, Counted};
use serde::Serialize;
use time::OffsetDateTime;

use super::games::{KINDS, unsettled};
use super::period::{Kept, PeriodAsked, period};
use crate::Shared;
use crate::admin::db_failed;
use crate::blocks::iso;

/// The formats that have a column of their own; the rest are one.
const FORMATS: usize = 8;

pub(super) fn routes() -> Router<Shared> {
    Router::new().route("/manage/statistics", get(statistics))
}

/// `GET /manage/statistics`.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageStatistics {
    /// @description This gateway's clock when it counted.
    /// @openapi format: date-time
    at: String,
    /// @description How many days it covers.
    days: u16,
    /// @description Since when every game says its kind and its format. One from
    /// before it is `unknown` unless a ledger of this gateway names it.
    /// @openapi format: date-time
    kinds_since: Option<String>,
    /// @description The accounts, guests among them, that sat in any of its
    /// games; as for a day, a ranked chair is not among them.
    players: i64,
    /// @description Day by day.
    daily: DailyCounts,
    /// @description How long the games were that began in the period and ended.
    lengths: LengthCounts,
    /// @description The same for each kind that was played.
    kinds: Vec<KindLengthCounts>,
    /// @description How they ended.
    ends: EndCounts,
    /// @description Against whom people played.
    against: AgainstCounts,
    /// @description The commanders people played most, at most twenty, the most
    /// played first.
    commanders: Vec<CommanderCount>,
    /// @description The colours of the decks people played, the most played
    /// first.
    colours: Vec<ColourCount>,
    /// @description How many decks a commander or a colour identity must have
    /// been played with to be listed.
    listed_from: i64,
    /// @description The same sums of the period before, which is as long.
    before: StatisticsBefore,
}

/// The sums of the period before.
/// @openapi
#[derive(Serialize)]
pub(crate) struct StatisticsBefore {
    /// @description The games begun, for each kind that was played.
    kinds: Vec<KindCount>,
    /// @description The accounts that sat in them.
    players: i64,
    /// @description How long those were that ended.
    lengths: LengthCounts,
    /// @description How they ended.
    ends: EndCounts,
    /// @description Against whom people played.
    against: AgainstCounts,
}

/// How many games of one kind were begun.
/// @openapi
#[derive(Serialize)]
pub(crate) struct KindCount {
    /// @description Which, as in `GET /manage/games`.
    kind: String,
    /// @description How many.
    games: i64,
}

/// Counts for each day: every list has one number a day.
/// @openapi
#[derive(Serialize)]
pub(crate) struct DailyCounts {
    /// @description The days, the oldest first, none left out.
    day: Vec<String>,
    /// @description The accounts, guests among them, that sat in a game begun
    /// that day. A ranked chair has no account here and is not among them.
    players: Vec<i64>,
    /// @description The games begun that day, by kind.
    kinds: Vec<KindDays>,
    /// @description The games begun that day, by format, the most played first;
    /// the last may be `null`, for the formats not listed and the games that say
    /// none.
    formats: Vec<FormatDays>,
}

/// One kind's games for each day.
/// @openapi
#[derive(Serialize)]
pub(crate) struct KindDays {
    /// @description Which, as in `GET /manage/games`.
    kind: String,
    /// @description Begun that day.
    games: Vec<i64>,
}

/// One format's games for each day.
/// @openapi
#[derive(Serialize)]
pub(crate) struct FormatDays {
    /// @description Which, by Scryfall's key.
    format: Option<String>,
    /// @description Begun that day.
    games: Vec<i64>,
}

/// How long games were. One that was cut off has no end and is not among them.
/// @openapi
#[derive(Clone, Copy, Default, Serialize)]
pub(crate) struct LengthCounts {
    /// @description How many games.
    games: i64,
    /// @description The median of their length.
    median_secs: Option<i64>,
    /// @description Nine of ten took at most this long.
    p90_secs: Option<i64>,
    /// @description The median of their turns.
    median_turns: Option<i32>,
    /// @description Nine of ten had at most this many.
    p90_turns: Option<i32>,
}

/// How long one kind's games were.
/// @openapi
#[derive(Serialize)]
pub(crate) struct KindLengthCounts {
    /// @description Which, as in `GET /manage/games`.
    kind: String,
    #[serde(flatten)]
    lengths: LengthCounts,
}

/// How games ended, in counts; the words are those of `GET /manage/games`.
/// @openapi
#[derive(Default, Serialize)]
pub(crate) struct EndCounts {
    /// @description Somebody won.
    won: i64,
    /// @description Nobody won, by the rules.
    drawn: i64,
    /// @description Somebody won because the others gave up; `null` where the
    /// engines of the period did not say so, and those games are in `won`.
    given_up: Option<i64>,
    /// @description Everybody left.
    abandoned: i64,
    /// @description Ended by an administrator.
    closed: i64,
    /// @description The engine or the gateway stopped.
    cut_off: i64,
    /// @description Another way.
    other: i64,
}

/// Against whom people played, in games; each is counted once.
/// @openapi
#[derive(Default, Serialize)]
pub(crate) struct AgainstCounts {
    /// @description Two people or more sat there.
    people: i64,
    /// @description One person, and a language model or an AI player of the
    /// ladder.
    models: i64,
    /// @description One person and the house AI alone.
    house: i64,
    /// @description No person.
    nobody: i64,
    /// @description Nothing says who sat there.
    unknown: i64,
}

/// A commander and how often people played it.
/// @openapi
#[derive(Serialize)]
pub(crate) struct CommanderCount {
    /// @description Its `CardIndex`.
    card: u32,
    /// @description Its English name.
    name: String,
    /// @description Decks: one for each game it was played in.
    decks: i64,
}

/// A colour identity and how often people played it.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ColourCount {
    /// @description `WUBRG` letters; empty for colourless.
    colours: String,
    /// @description Decks: one for each game one was played in.
    decks: i64,
}

/// One row for each thing counted, with a number for every day.
fn by_day(rows: &[Counted], days: usize) -> BTreeMap<Option<&str>, Vec<i64>> {
    let mut found: BTreeMap<Option<&str>, Vec<i64>> = BTreeMap::new();
    for row in rows {
        let counts = found
            .entry(row.what.as_deref())
            .or_insert_with(|| vec![0; days]);
        // A game that began in the instant after the count did is on a day the
        // answer does not have.
        if let Some(at) = usize::try_from(row.day)
            .ok()
            .and_then(|at| counts.get_mut(at))
        {
            *at += row.n;
        }
    }
    found
}

/// The kinds' rows, in the order a page lists them.
fn kinds(rows: &[Counted], days: usize) -> Vec<KindDays> {
    let mut found = by_day(rows, days);
    KINDS
        .into_iter()
        .filter_map(|kind| {
            Some(KindDays {
                kind: kind.to_owned(),
                games: found.remove(&Some(kind))?,
            })
        })
        .collect()
}

/// The [`FORMATS`] most played formats, and one row for all else.
fn formats(rows: &[Counted], days: usize) -> Vec<FormatDays> {
    let mut found: Vec<_> = by_day(rows, days).into_iter().collect();
    found.sort_by_key(|(format, games)| {
        (
            format.is_none(),
            std::cmp::Reverse(games.iter().sum::<i64>()),
        )
    });
    let named = found
        .iter()
        .filter(|(format, _)| format.is_some())
        .count()
        .min(FORMATS);
    let rest = found.split_off(named);
    let mut listed: Vec<FormatDays> = found
        .into_iter()
        .map(|(format, games)| FormatDays {
            format: format.map(str::to_owned),
            games,
        })
        .collect();
    if !rest.is_empty() {
        let mut games = vec![0; days];
        for (_, more) in &rest {
            for (sum, n) in games.iter_mut().zip(more) {
                *sum += n;
            }
        }
        listed.push(FormatDays {
            format: None,
            games,
        });
    }
    listed
}

fn count(sums: &[store::Sum], what: &str) -> i64 {
    sums.iter()
        .find(|sum| sum.what == what)
        .map_or(0, |sum| sum.n)
}

fn lengths(of: &store::Lengths) -> LengthCounts {
    LengthCounts {
        games: of.games,
        median_secs: of.median_secs,
        p90_secs: of.p90_secs,
        median_turns: of.median_turns,
        p90_turns: of.p90_turns,
    }
}

/// How long all games were.
fn all_lengths(counts: &[store::Lengths]) -> LengthCounts {
    let all = counts.iter().find(|of| of.kind.is_none());
    all.map_or_default(lengths)
}

/// How they ended. Who gave up is told where some did, or where the engines of
/// the whole period `said` so.
fn ends(counts: &[store::Sum], said: bool) -> EndCounts {
    let given_up = count(counts, "given_up");
    EndCounts {
        won: count(counts, "won"),
        drawn: count(counts, "drawn"),
        given_up: (said || given_up > 0).then_some(given_up),
        abandoned: count(counts, "abandoned"),
        closed: count(counts, "closed"),
        cut_off: count(counts, "cut_off"),
        other: count(counts, "other"),
    }
}

fn against(counts: &[store::Sum]) -> AgainstCounts {
    AgainstCounts {
        people: count(counts, "people"),
        models: count(counts, "models"),
        house: count(counts, "house"),
        nobody: count(counts, "nobody"),
        unknown: count(counts, "unknown"),
    }
}

fn before(first: time::Date, days: u16, counts: &store::Statistics) -> StatisticsBefore {
    let of = &counts.before;
    let first = first - time::Duration::days(i64::from(days));
    StatisticsBefore {
        kinds: KINDS
            .into_iter()
            .filter_map(|kind| {
                let games = count(&of.kinds, kind);
                (games > 0).then(|| KindCount {
                    kind: kind.to_owned(),
                    games,
                })
            })
            .collect(),
        players: of.accounts,
        lengths: all_lengths(&of.lengths),
        ends: ends(&of.ends, said_from(counts, first)),
        against: against(&of.against),
    }
}

/// Whether every game since `first` says when a side gave up: engines say it
/// since the same release that keeps a game's kind.
fn said_from(counts: &store::Statistics, first: time::Date) -> bool {
    counts
        .kinds_since
        .as_deref()
        .is_some_and(|since| since < first.to_string().as_str())
}

/// The counts as they are shown.
fn shown(
    at: OffsetDateTime,
    days: u16,
    counts: &store::Statistics,
    listed_from: i64,
) -> ManageStatistics {
    let length = usize::from(days);
    let first = counts.first.unwrap_or_else(|| at.date());
    ManageStatistics {
        at: iso(at),
        days,
        kinds_since: counts.kinds_since.clone(),
        players: counts.accounts,
        daily: DailyCounts {
            day: (0..i64::from(days))
                .map(|day| (first + time::Duration::days(day)).to_string())
                .collect(),
            players: by_day(&counts.players, length)
                .remove(&None)
                .unwrap_or_else(|| vec![0; length]),
            kinds: kinds(&counts.kinds, length),
            formats: formats(&counts.formats, length),
        },
        lengths: all_lengths(&counts.lengths),
        kinds: KINDS
            .into_iter()
            .filter_map(|kind| {
                let of = counts
                    .lengths
                    .iter()
                    .find(|of| of.kind.as_deref() == Some(kind))?;
                Some(KindLengthCounts {
                    kind: kind.to_owned(),
                    lengths: lengths(of),
                })
            })
            .collect(),
        ends: ends(&counts.ends, said_from(counts, first)),
        against: against(&counts.against),
        commanders: counts
            .commanders
            .iter()
            .filter_map(|of| {
                let card = u32::try_from(of.card).ok()?;
                Some(CommanderCount {
                    card,
                    name: crate::blocks::pool_name(card)?.to_owned(),
                    decks: of.n,
                })
            })
            .collect(),
        colours: counts
            .colours
            .iter()
            .map(|of| ColourCount {
                colours: of.what.clone(),
                decks: of.n,
            })
            .collect(),
        listed_from,
        before: before(first, days, counts),
    }
}

/// `GET /manage/statistics`: the games and players of a period, in counts.
///
/// @route GET /manage/statistics
/// @scope public
/// @operation-id `manage_statistics`
/// @summary A period of a gateway in counts, for its administrator
/// @description The games begun in the last 7, 30, 90 or 365 UTC days: how many
/// a day by kind and by format, how many people played, how long the games were,
/// how they ended, against whom people played, and which commanders and colours
/// they played most; and the same of as many days before. Sums only: nobody is
/// named, and what fewer than `listed_from` decks had is not listed. A period is
/// counted at most once a minute, one of 90 days or more every ten minutes. A
/// read is not logged.
/// @tag Administration
/// @security bearer
/// @query-params `$PeriodAsked`
/// @return 200: `$ManageStatistics` "The period"
/// @return 400: `$ErrorBody` "Another number of days"
/// @return 500: `$ErrorBody` "It could not be counted"
/// @return 503: `$ErrorBody` "It is still being counted: ask again after `Retry-After` seconds"
/// @insert `ManageRefusals`
async fn statistics(
    State(state): State<Shared>,
    Query(asked): Query<PeriodAsked>,
) -> Result<Json<Kept<ManageStatistics>>, Response> {
    let days = period(asked.days)?;
    let counting = Arc::clone(&state);
    let make = async move {
        let now = OffsetDateTime::now_utc();
        let listed_from = counting.manage.listed_from();
        let counts = store::of(&counting.db, now, days, &unsettled(&counting), listed_from)
            .await
            .map_err(|e| db_failed(&e))?;
        Ok(shown(now, days, &counts, listed_from))
    };
    let counts = &state.manage.sums.statistics;
    Ok(Json(Kept(
        counts.or(&state.manage.turns, days, days, make).await?,
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn counted(day: i32, what: Option<&str>, n: i64) -> Counted {
        Counted {
            day,
            what: what.map(str::to_owned),
            n,
        }
    }

    #[test]
    fn every_day_has_a_number_and_a_game_after_the_count_has_none() {
        let rows = [
            counted(0, Some("room"), 2),
            counted(2, Some("room"), 1),
            counted(1, Some("ranked"), 4),
            counted(3, Some("ranked"), 9),
            counted(-1, Some("ranked"), 9),
        ];
        let kinds = kinds(&rows, 3);
        let all: Vec<_> = kinds.iter().map(|k| (&*k.kind, &*k.games)).collect();
        assert_eq!(all, [("ranked", &[0, 4, 0][..]), ("room", &[2, 0, 1][..])]);
    }

    #[test]
    fn the_formats_that_are_not_listed_are_one_row_with_the_games_that_say_none() {
        let names: Vec<String> = (0..10).map(|n| format!("format-{n}")).collect();
        let mut rows: Vec<Counted> = names
            .iter()
            .zip(1..)
            .map(|(name, n)| counted(0, Some(name), n))
            .collect();
        rows.push(counted(1, None, 100));
        let formats = formats(&rows, 2);
        assert_eq!(formats.len(), FORMATS + 1);
        assert_eq!(formats[0].format.as_deref(), Some("format-9"));
        assert_eq!(formats[0].games, [10, 0]);
        let last = formats.last().expect("the rest");
        assert_eq!(
            (last.format.as_deref(), &*last.games),
            (None, &[3, 100][..])
        );
    }

    #[test]
    fn what_was_not_said_then_is_not_shown_as_none() {
        let at = OffsetDateTime::from_unix_timestamp(1_800_000_000).expect("a moment");
        let first = at.date() - time::Duration::days(6);
        let counts = |since: &str, n: i64| store::Statistics {
            first: Some(first),
            kinds_since: Some(since.to_owned()),
            ends: vec![store::Sum {
                what: "given_up".into(),
                n,
            }],
            ..store::Statistics::default()
        };
        let given_up = |since, n| shown(at, 7, &counts(since, n), 1).ends.given_up;
        assert_eq!(given_up("2027-01-12T08:00:00Z", 0), None);
        assert_eq!(given_up("2027-01-12T08:00:00Z", 2), Some(2));
        assert_eq!(given_up("2027-01-01T08:00:00Z", 0), Some(0));
        let shown = shown(at, 7, &counts("2027-01-01T08:00:00Z", 0), 1);
        assert_eq!(shown.daily.day.len(), 7);
        assert_eq!(
            shown.daily.day.last().map(String::as_str),
            Some("2027-01-15")
        );
        assert_eq!(shown.daily.players, [0; 7]);
    }
}
