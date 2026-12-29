//! How the house's levels and the language models did: `GET
//! /manage/statistics/ai`.

use std::collections::BTreeMap;

use std::sync::Arc;

use axum::Router;
use axum::extract::{Query, State};
use axum::response::{Json, Response};
use axum::routing::get;
use baylee_db::manage::ai_results::{self as store, Results};
use baylee_db::manage::tallies;
use serde::Serialize;
use time::OffsetDateTime;

use super::games::unsettled;
use super::period::{Kept, PeriodAsked, period};
use crate::Shared;
use crate::admin::db_failed;
use crate::blocks::iso;

pub(super) fn routes() -> Router<Shared> {
    Router::new().route("/manage/statistics/ai", get(ais))
}

/// `GET /manage/statistics/ai`.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageAiResults {
    /// @description This gateway's clock when it counted.
    /// @openapi format: date-time
    at: String,
    /// @description How many days it covers.
    days: u16,
    /// @description How many finished games are still to be read before every
    /// game is in it.
    waiting: i64,
    /// @description Each AI that played in either period, the most played first,
    /// at most a hundred of each.
    ais: Vec<AiResultRow>,
}

/// One AI.
/// @openapi
#[derive(Serialize)]
pub(crate) struct AiResultRow {
    /// @description `house` for a level of the house AI, `model` for a language
    /// model or another program at the chair.
    /// @openapi enum: [house, model]
    kind: String,
    /// @description The level, or what the program says it is, which nobody
    /// checked; `null` where nothing says it.
    name: Option<String>,
    /// @description The period.
    now: AiCounts,
    /// @description The one before it.
    before: AiCounts,
}

/// One AI's games that ended with a result, one for each chair it had.
/// @openapi
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub(crate) struct AiCounts {
    /// @description Those with a person at the table.
    people: ResultCounts,
    /// @description Those with nobody but AIs.
    ais: ResultCounts,
    /// @description The median of their length.
    median_secs: Option<i64>,
    /// @description The median of their turns.
    median_turns: Option<i32>,
    /// @description The answers given at its chairs.
    answers: i64,
    /// @description Those the house gave because its program was gone. A model's
    /// program that answers without its model says so nowhere.
    stood_in: i64,
    /// @description Games with such an answer.
    games_stood_in: i64,
}

/// Games and how they went; the rest were lost.
/// @openapi
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub(crate) struct ResultCounts {
    /// @description How many.
    games: i64,
    /// @description Won.
    won: i64,
    /// @description Drawn.
    drawn: i64,
}

fn counts(of: &Results) -> AiCounts {
    AiCounts {
        people: ResultCounts {
            games: of.people,
            won: of.people_won,
            drawn: of.people_drawn,
        },
        ais: ResultCounts {
            games: of.ais,
            won: of.ais_won,
            drawn: of.ais_drawn,
        },
        median_secs: of.median_secs,
        median_turns: of.median_turns,
        answers: of.answers,
        stood_in: of.stood_in,
        games_stood_in: of.games_stood_in,
    }
}

/// Both periods of each AI, those with the most games in the period first.
fn rows([now, before]: [Vec<Results>; 2]) -> Vec<AiResultRow> {
    let mut rows: BTreeMap<(String, Option<String>), [AiCounts; 2]> = BTreeMap::new();
    for (at, results) in [now, before].into_iter().enumerate() {
        for of in results {
            let counted = counts(&of);
            rows.entry((of.who, of.name)).or_default()[at] = counted;
        }
    }
    let mut rows: Vec<AiResultRow> = rows
        .into_iter()
        .map(|((kind, name), [now, before])| AiResultRow {
            kind,
            name,
            now,
            before,
        })
        .collect();
    let games = |of: &AiCounts| of.people.games + of.ais.games;
    rows.sort_by_key(|row| std::cmp::Reverse((games(&row.now), games(&row.before))));
    rows
}

/// `GET /manage/statistics/ai`: how the AIs did in a period.
///
/// @route GET /manage/statistics/ai
/// @scope public
/// @operation-id `manage_ai_results`
/// @summary How the AIs do at a gateway, for its administrator
/// @description Each level of the house AI and each language model that played in
/// the last 7, 30, 90 or 365 UTC days or in as many before: its games against
/// people and against other AIs, how many it won, how long they were, and how
/// often the house answered because its program was gone. The AI players of the
/// ladder are Baylee Central's to name; here they are models. Counted at most once
/// a minute for each period, of 90 days or more every ten minutes. A read is not
/// logged.
/// @tag Administration
/// @security bearer
/// @query-params `$PeriodAsked`
/// @return 200: `$ManageAiResults` "The period and the one before"
/// @return 400: `$ErrorBody` "Another number of days"
/// @return 500: `$ErrorBody` "It could not be counted"
/// @return 503: `$ErrorBody` "It is still being counted: ask again after `Retry-After` seconds"
/// @insert `ManageRefusals`
async fn ais(
    State(state): State<Shared>,
    Query(asked): Query<PeriodAsked>,
) -> Result<Json<Kept<ManageAiResults>>, Response> {
    let days = period(asked.days)?;
    let counting = Arc::clone(&state);
    let make = async move {
        let at = OffsetDateTime::now_utc();
        let failed = |e: sea_orm::DbErr| db_failed(&e);
        let both = store::of(&counting.db, at, days).await.map_err(failed)?;
        Ok(ManageAiResults {
            at: iso(at),
            days,
            waiting: tallies::waiting(&counting.db, at, &unsettled(&counting))
                .await
                .map_err(failed)?,
            ais: rows(both),
        })
    };
    let counts = &state.manage.sums.ais;
    Ok(Json(Kept(
        counts.or(&state.manage.turns, days, days, make).await?,
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_ai_of_either_period_has_one_row() {
        let of = |who: &str, name: Option<&str>, people, ais| Results {
            who: who.into(),
            name: name.map(str::to_owned),
            people,
            people_won: 1,
            people_drawn: 0,
            ais,
            ais_won: 0,
            ais_drawn: 0,
            median_secs: None,
            median_turns: None,
            answers: 5,
            stood_in: 0,
            games_stood_in: 0,
        };
        let now = vec![of("house", Some("steady"), 2, 0), of("model", None, 1, 4)];
        let before = vec![
            of("model", Some("old"), 9, 0),
            of("house", Some("steady"), 7, 0),
        ];
        let rows = rows([now, before]);
        let told: Vec<_> = rows
            .iter()
            .map(|row| {
                (
                    &*row.kind,
                    row.name.as_deref(),
                    row.now.people.games,
                    row.before.people.games,
                )
            })
            .collect();
        assert_eq!(
            told,
            [
                ("model", None, 1, 0),
                ("house", Some("steady"), 2, 7),
                ("model", Some("old"), 0, 9)
            ]
        );
    }
}
