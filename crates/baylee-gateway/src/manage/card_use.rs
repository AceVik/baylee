//! What became of the cards of a period: `GET /manage/statistics/cards`. The
//! sums are the background's (`crate::tallies`); no deck and no player is in
//! them, and a card that a few decks had is in the sums alone: its row would
//! tell of a person.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use std::sync::Arc;

use axum::Router;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse as _, Json, Response};
use axum::routing::get;
use baylee_db::manage::balance::SHARE_FROM;
use baylee_db::manage::card_use::{self as store, Uses};
use baylee_db::manage::tallies;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use super::games::unsettled;
use super::period::period;
use crate::admin::db_failed;
use crate::blocks::iso;
use crate::{Shared, err, sets};

/// The cards on a page.
const PAGE: usize = 50;
/// How far a card can be played, in the order the sums are listed.
const COVERAGES: [&str; 4] = ["implemented", "generated", "partial", "unimplemented"];

pub(super) fn routes() -> Router<Shared> {
    Router::new().route("/manage/statistics/cards", get(cards))
}

/// Which cards `GET /manage/statistics/cards` lists.
/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CardUseAsked {
    /// @description How many UTC days, today the last.
    /// @openapi enum: [7, 30, 90, 365]
    days: u16,
    /// @description In which order and which: `played` those in the most decks
    /// first, `won` and `lost` those with the highest and the lowest share of
    /// wins that have one, `cast` those cast most often, `faults` those in the
    /// most stopped or reported games, `never` those no counted deck ever held,
    /// by name. All but `never` list what a deck had in the period.
    #[serde(default)]
    list: List,
    /// @description Only those this gateway plays so far.
    /// @openapi enum: [implemented, generated, partial, unimplemented]
    coverage: Option<String>,
    /// @description How many to leave out from the first.
    #[serde(default)]
    offset: u32,
}

/// Which cards are listed, and in which order.
/// @openapi
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum List {
    /// In the most decks first.
    #[default]
    Played,
    /// Won the largest share of their games first.
    Won,
    /// Won the smallest share first.
    Lost,
    /// Cast most often first.
    Cast,
    /// In the most stopped or reported games first.
    Faults,
    /// In no counted deck ever.
    Never,
}

/// `GET /manage/statistics/cards`.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageCardUse {
    /// @description This gateway's clock when it counted.
    /// @openapi format: date-time
    at: String,
    /// @description How many days it covers.
    days: u16,
    /// @description How many finished games are still to be read before every
    /// game is in it.
    waiting: i64,
    /// @description Since when a game says which cards were cast and used;
    /// `null` while none does.
    /// @openapi format: date-time
    acts_since: Option<String>,
    /// @description Since when a reported game is counted.
    /// @openapi format: date-time
    reports_since: Option<String>,
    /// @description How many decided decks a card must have been in for `won` to
    /// be told.
    share_from: i64,
    /// @description The cards of each coverage together.
    coverage: Vec<CoverageUseCounts>,
    /// @description The cards that were asked for, at most fifty.
    cards: Vec<CardUseRow>,
    /// @description How many the list has.
    total: usize,
}

/// All cards of one coverage together.
/// @openapi
#[derive(Clone, Debug, Default, Serialize)]
pub(crate) struct CoverageUseCounts {
    /// @description Which.
    /// @openapi enum: [implemented, generated, partial, unimplemented]
    coverage: &'static str,
    /// @description The cards of it there are.
    cards: usize,
    /// @description Those no counted deck ever held.
    never: usize,
    /// @description Those in a deck in the period, listed or not.
    played: usize,
    /// @description Those in a deck in the one before.
    played_before: usize,
    /// @description The sums of its cards in the period.
    now: UseCounts,
    /// @description In the one before.
    before: UseCounts,
}

/// One card.
/// @openapi
#[derive(Clone, Debug, Serialize)]
pub(crate) struct CardUseRow {
    /// @description Its `CardIndex`.
    card: u32,
    /// @description Its English name.
    name: &'static str,
    /// @description How far this gateway's build plays it.
    /// @openapi enum: [implemented, generated, partial, unimplemented, absent]
    coverage: &'static str,
    /// @description What became of it in the period.
    now: UseCounts,
    /// @description In the one before.
    before: UseCounts,
}

/// What became of a card. A deck counts once for each game it was played in, and
/// only people's decks do.
/// @openapi
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub(crate) struct UseCounts {
    /// @description The decks it was in.
    decks: i64,
    /// @description Those that won or lost.
    decided: i64,
    /// @description Those that won; `null` for fewer than `share_from` decided
    /// ones.
    won: Option<i64>,
    /// @description How often it was cast or played as a land, by anybody at the
    /// table; counted since `acts_since`.
    cast: i64,
    /// @description How often an ability of it went on the stack.
    used: i64,
    /// @description Games of its decks that stopped without an end.
    cut_off: i64,
    /// @description Games of its decks somebody reported a fault in; counted
    /// since `reports_since`.
    reported: i64,
}

impl UseCounts {
    fn of(uses: Uses) -> Self {
        Self {
            decks: uses.decks,
            decided: uses.decided,
            won: (uses.decided >= SHARE_FROM).then_some(uses.won),
            cast: uses.cast_times,
            used: uses.used,
            cut_off: uses.cut_off,
            reported: uses.reported,
        }
    }

    const fn faults(&self) -> i64 {
        self.cut_off + self.reported
    }
}

/// Every card of both periods, from which each list is taken.
pub(crate) struct Table {
    at: String,
    waiting: i64,
    acts_since: Option<String>,
    reports_since: Option<String>,
    coverage: Vec<CoverageUseCounts>,
    /// Those something happened with in either period.
    rows: Vec<CardUseRow>,
    /// Those no counted deck ever held, by name.
    never: Vec<CardUseRow>,
}

fn add(to: &mut Uses, of: Uses) {
    to.decks += of.decks;
    to.decided += of.decided;
    to.won += of.won;
    to.cast_times += of.cast_times;
    to.used += of.used;
    to.cut_off += of.cut_off;
    to.reported += of.reported;
}

/// The cards of a pool, `(index, name, coverage)` each, with what became of
/// them: the sums of each coverage, the cards something happened with, and those
/// never played.
fn tabled(
    pool: impl Iterator<Item = (u32, &'static str, &'static str)>,
    cards: &store::Cards,
) -> (Vec<CoverageUseCounts>, Vec<CardUseRow>, Vec<CardUseRow>) {
    let by_card = |uses: &[Uses]| -> BTreeMap<u32, Uses> {
        uses.iter()
            .filter_map(|of| Some((u32::try_from(of.card).ok()?, *of)))
            .collect()
    };
    let (now, before) = (by_card(&cards.now), by_card(&cards.before));
    let ever: BTreeSet<u32> = cards
        .ever
        .iter()
        .filter_map(|card| u32::try_from(*card).ok())
        .collect();
    let mut sums = COVERAGES.map(|coverage| {
        let counts = CoverageUseCounts {
            coverage,
            ..CoverageUseCounts::default()
        };
        (counts, Uses::default(), Uses::default())
    });
    let (mut rows, mut never) = (Vec::new(), Vec::new());
    for (card, name, coverage) in pool {
        let of = |uses: &BTreeMap<u32, Uses>| uses.get(&card).copied();
        let (was, had) = (of(&now), of(&before));
        let row = CardUseRow {
            card,
            name,
            coverage,
            now: was.map_or_default(UseCounts::of),
            before: had.map_or_default(UseCounts::of),
        };
        if let Some((counts, sum, sum_before)) =
            sums.iter_mut().find(|(of, ..)| of.coverage == coverage)
        {
            counts.cards += 1;
            counts.never += usize::from(!ever.contains(&card));
            counts.played += usize::from(row.now.decks > 0);
            counts.played_before += usize::from(row.before.decks > 0);
            add(sum, was.unwrap_or_default());
            add(sum_before, had.unwrap_or_default());
        }
        if was.is_some() || had.is_some() {
            rows.push(row.clone());
        }
        // A card this build does not have at all is in no deck.
        if !ever.contains(&card) && COVERAGES.contains(&coverage) {
            never.push(CardUseRow {
                now: UseCounts::default(),
                before: UseCounts::default(),
                ..row
            });
        }
    }
    never.sort_unstable_by_key(|row| (row.name, row.card));
    let coverage = sums
        .into_iter()
        .map(|(counts, now, before)| CoverageUseCounts {
            now: UseCounts::of(now),
            before: UseCounts::of(before),
            ..counts
        })
        .collect();
    (coverage, rows, never)
}

impl Table {
    /// The rows of `list` with `coverage`, in its order, of the cards that were in
    /// `from` decks or more.
    fn listed(&self, list: List, coverage: Option<&str>, from: i64) -> Vec<&CardUseRow> {
        let rows = if list == List::Never {
            &self.never
        } else {
            &self.rows
        };
        let mut rows: Vec<&CardUseRow> = rows
            .iter()
            .filter(|row| coverage.is_none_or(|coverage| row.coverage == coverage))
            .filter(|row| list == List::Never || row.now.decks >= from)
            .filter(|row| match list {
                List::Played | List::Never => true,
                List::Won | List::Lost => row.now.won.is_some(),
                List::Cast => row.now.cast > 0,
                List::Faults => row.now.faults() > 0,
            })
            .collect();
        // Two shares compare as fractions do, without a rounding.
        let share = |a: &CardUseRow, b: &CardUseRow| {
            let of = |row: &CardUseRow| (i128::from(row.now.won.unwrap_or(0)), row.now.decided);
            let ((a_won, a_of), (b_won, b_of)) = (of(a), of(b));
            (a_won * i128::from(b_of)).cmp(&(b_won * i128::from(a_of)))
        };
        let by = |count: fn(&UseCounts) -> i64| {
            move |a: &&CardUseRow, b: &&CardUseRow| {
                (Reverse(count(&a.now)), a.card).cmp(&(Reverse(count(&b.now)), b.card))
            }
        };
        let decided = |a: &CardUseRow, b: &CardUseRow| {
            (Reverse(a.now.decided), a.card).cmp(&(Reverse(b.now.decided), b.card))
        };
        match list {
            List::Played => rows.sort_unstable_by(by(|now| now.decks)),
            List::Won => rows.sort_unstable_by(|a, b| share(b, a).then(decided(a, b))),
            List::Lost => rows.sort_unstable_by(|a, b| share(a, b).then(decided(a, b))),
            List::Cast => rows.sort_unstable_by(by(|now| now.cast)),
            List::Faults => rows.sort_unstable_by(by(UseCounts::faults)),
            List::Never => {}
        }
        rows
    }
}

/// `GET /manage/statistics/cards`: what became of the cards of a period.
///
/// @route GET /manage/statistics/cards
/// @scope public
/// @operation-id `manage_card_use`
/// @summary What became of a gateway's cards, for its administrator
/// @description The cards people's decks held in the games of the last 7, 30, 90
/// or 365 UTC days: how many decks, how many of them won, how often a card was
/// cast and used, and how many of its games stopped or were reported, for each
/// card and for all of one coverage together, beside the same of as many days
/// before. Added up from the finished games one by one in the background; no
/// deck and no player is in it. Counted at most once a minute for each period,
/// of 90 days or more every ten minutes. A read is not logged.
/// @tag Administration
/// @security bearer
/// @query-params `$CardUseAsked`
/// @return 400: `$ErrorBody` "Another number of days, or no such coverage"
/// @return 500: `$ErrorBody` "It could not be counted"
/// @return 503: `$ErrorBody` "It is still being counted: ask again after `Retry-After` seconds"
/// @insert `ManageRefusals`
async fn cards(
    State(state): State<Shared>,
    Query(asked): Query<CardUseAsked>,
) -> Result<Json<ManageCardUse>, Response> {
    let days = period(asked.days)?;
    if let Some(coverage) = &asked.coverage
        && !COVERAGES.contains(&coverage.as_str())
    {
        return Err(err(StatusCode::BAD_REQUEST, "not a coverage").into_response());
    }
    let counting = Arc::clone(&state);
    let make = async move {
        let now = OffsetDateTime::now_utc();
        let failed = |e: sea_orm::DbErr| db_failed(&e);
        let cards = store::listed(&counting.db, now, days, counting.manage.listed_from())
            .await
            .map_err(failed)?;
        let pool = baylee_cards_index::ROWS.iter().map(|row| {
            let card = row.index.get();
            (card, row.name, sets::coverage(card))
        });
        let (coverage, rows, never) = tabled(pool, &cards);
        let waiting = tallies::waiting(&counting.db, now, &unsettled(&counting))
            .await
            .map_err(failed)?;
        let since = async |what| tallies::since(&counting.db, what).await.map_err(failed);
        Ok(Table {
            at: iso(now),
            waiting,
            acts_since: since("acts").await?,
            reports_since: since("reports").await?,
            coverage,
            rows,
            never,
        })
    };
    let table = state
        .manage
        .sums
        .cards
        .or(&state.manage.turns, days, days, make)
        .await?;
    let listed = table.listed(
        asked.list,
        asked.coverage.as_deref(),
        state.manage.listed_from(),
    );
    let offset = usize::try_from(asked.offset).unwrap_or(usize::MAX);
    Ok(Json(ManageCardUse {
        at: table.at.clone(),
        days,
        waiting: table.waiting,
        acts_since: table.acts_since.clone(),
        reports_since: table.reports_since.clone(),
        share_from: SHARE_FROM,
        coverage: table.coverage.clone(),
        total: listed.len(),
        cards: listed
            .into_iter()
            .skip(offset)
            .take(PAGE)
            .cloned()
            .collect(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn uses(card: i32, decks: i64, decided: i64, won: i64) -> Uses {
        Uses {
            card,
            decks,
            decided,
            won,
            cast_times: 100 - decks,
            ..Uses::default()
        }
    }

    fn table() -> Table {
        let pool = [
            (1, "Bear", "implemented"),
            (7, "Gnu", "implemented"),
            (2, "Ant", "generated"),
            (3, "Cat", "generated"),
            (4, "Dog", "implemented"),
            (5, "Eel", "unimplemented"),
            (6, "Fox", "absent"),
        ];
        let mut broken = uses(3, 5, 0, 0);
        (broken.cut_off, broken.reported) = (2, 1);
        // Four decks are listed like any other, and are too few for a share.
        let mut few = uses(7, 4, 4, 4);
        few.reported = 4;
        let cards = store::Cards {
            now: vec![
                uses(1, 40, 40, 20),
                uses(2, 30, 30, 20),
                broken,
                few,
                uses(9, 9, 9, 9),
            ],
            before: vec![uses(4, 19, 19, 1)],
            ever: vec![1, 2, 3, 4, 7, 9],
        };
        let (coverage, rows, never) = tabled(pool.into_iter(), &cards);
        Table {
            at: String::new(),
            waiting: 0,
            acts_since: None,
            reports_since: None,
            coverage,
            rows,
            never,
        }
    }

    #[test]
    fn each_list_has_its_cards_in_its_order() {
        let table = table();
        let names = |list, coverage| -> Vec<&str> {
            let rows = table.listed(list, coverage, 1);
            rows.iter().map(|row| row.name).collect()
        };
        assert_eq!(names(List::Played, None), ["Bear", "Ant", "Cat", "Gnu"]);
        assert_eq!(names(List::Won, None), ["Ant", "Bear"]);
        assert_eq!(names(List::Lost, None), ["Bear", "Ant"]);
        assert_eq!(names(List::Cast, None), ["Gnu", "Cat", "Ant", "Bear"]);
        assert_eq!(names(List::Faults, None), ["Gnu", "Cat"]);
        assert_eq!(names(List::Never, None), ["Eel"]);
        assert_eq!(names(List::Played, Some("generated")), ["Ant", "Cat"]);
        assert_eq!(names(List::Never, Some("generated")), [""; 0]);
        // Where the operator shows no cards, a list says nothing of a few decks,
        // whatever it is sorted by.
        for list in [
            List::Played,
            List::Won,
            List::Lost,
            List::Cast,
            List::Faults,
        ] {
            for row in table.listed(list, None, 5) {
                assert!(row.now.decks >= 5, "{list:?}: {}", row.name);
            }
        }
        assert!(
            table.listed(List::Played, None, 5).len() < table.listed(List::Played, None, 1).len()
        );
        assert_eq!(
            table.listed(List::Never, None, 5).len(),
            1,
            "that is no deck's"
        );
    }

    #[test]
    fn a_coverage_is_the_sum_of_its_cards_and_a_few_games_make_no_share() {
        let table = table();
        let [ours, generated, _, none] = &table.coverage[..] else {
            panic!("four coverages");
        };
        assert_eq!(
            (generated.cards, generated.never, generated.played),
            (2, 0, 2)
        );
        assert_eq!((generated.now.decks, generated.now.won), (35, Some(20)));
        assert_eq!(generated.now.faults(), 3);
        assert_eq!((ours.played, ours.played_before), (2, 1), "a few count too");
        assert_eq!((ours.now.decks, ours.now.won), (44, Some(24)));
        assert_eq!((ours.before.decided, ours.before.won), (19, None));
        assert_eq!((none.cards, none.never, none.now.decks), (1, 1, 0));
    }
}
