//! Who wins: `GET /manage/statistics/balance`.

use std::sync::Arc;

use axum::Router;
use axum::extract::{Query, State};
use axum::response::{Json, Response};
use axum::routing::get;
use baylee_db::manage::balance::{self as store, CardShare, LAST_TURN, SHARE_FROM, Share};
use baylee_db::manage::tallies;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use super::games::unsettled;
use super::period::{Kept, period};
use crate::Shared;
use crate::admin::db_failed;
use crate::blocks::iso;

/// The steps of deck sizes: the fewest cards of each and the most.
const SIZES: [(u16, Option<u16>); 9] = [
    (0, Some(39)),
    (40, Some(45)),
    (46, Some(59)),
    (60, Some(60)),
    (61, Some(79)),
    (80, Some(80)),
    (81, Some(98)),
    (99, Some(100)),
    (101, None),
];

pub(super) fn routes() -> Router<Shared> {
    Router::new().route("/manage/statistics/balance", get(balance))
}

/// Which games `GET /manage/statistics/balance` counts.
/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BalanceAsked {
    /// @description How many UTC days, today the last.
    /// @openapi enum: [7, 30, 90, 365]
    days: u16,
    /// @description Only games in which nobody but people sat.
    #[serde(default)]
    people_only: bool,
}

/// `GET /manage/statistics/balance`.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageBalance {
    /// @description This gateway's clock when it counted.
    /// @openapi format: date-time
    at: String,
    /// @description How many days it covers.
    days: u16,
    /// @description How many finished games are still to be read; the sizes of
    /// decks and who began come from there.
    waiting: i64,
    /// @description How many games a share must be of to be told.
    share_from: i64,
    /// @description Since when a game says who began; `null` while none does.
    /// @openapi format: date-time
    began_since: Option<String>,
    /// @description The period.
    now: BalanceSums,
    /// @description The one before it, which is as long.
    before: BalanceSums,
}

/// A period's shares, over the chairs of games of two that one of them won.
/// @openapi
#[derive(Serialize)]
pub(crate) struct BalanceSums {
    /// @description How many such games there were.
    games: i64,
    /// @description How often the chair won that began; `null` for fewer than
    /// `share_from` games that say it.
    began: Option<WinShare>,
    /// @description The same by format, the most played first.
    began_by_format: Vec<FormatWinShare>,
    /// @description By the colours of the deck, the most played first.
    colours: Vec<ColourWinShare>,
    /// @description By the commander, the most played first, at most forty.
    commanders: Vec<CommanderWinShare>,
    /// @description By the number of cards in the deck.
    deck_sizes: Vec<SizeWinShare>,
    /// @description On which turn every finished game ended, however many sat
    /// there.
    turns: Vec<TurnCounts>,
}

/// How many games, and how many of them were won.
/// @openapi
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct WinShare {
    /// @description How many.
    games: i64,
    /// @description How many were won.
    won: i64,
}

/// A share of one format's games.
/// @openapi
#[derive(Serialize)]
pub(crate) struct FormatWinShare {
    /// @description Which, by Scryfall's key; `null` for games that say none.
    format: Option<String>,
    #[serde(flatten)]
    share: WinShare,
}

/// A share of the decks of one colour identity.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ColourWinShare {
    /// @description `WUBRG` letters; empty for colourless.
    colours: String,
    #[serde(flatten)]
    share: WinShare,
}

/// A share of the decks with one commander.
/// @openapi
#[derive(Serialize)]
pub(crate) struct CommanderWinShare {
    /// @description Its `CardIndex`.
    card: u32,
    /// @description Its English name.
    name: &'static str,
    #[serde(flatten)]
    share: WinShare,
}

/// A share of the decks of one size.
/// @openapi
#[derive(Debug, PartialEq, Eq, Serialize)]
pub(crate) struct SizeWinShare {
    /// @description The fewest cards.
    from: u16,
    /// @description The most; `null` for any number.
    to: Option<u16>,
    #[serde(flatten)]
    share: WinShare,
}

/// The games that ended on one turn.
/// @openapi
#[derive(Serialize)]
pub(crate) struct TurnCounts {
    /// @description The turn.
    turn: i32,
    /// @description Whether every later turn is in it.
    later: bool,
    /// @description Somebody won.
    won: i64,
    /// @description Nobody won, by the rules.
    drawn: i64,
    /// @description Somebody won because the others gave up.
    given_up: i64,
    /// @description Another end.
    other: i64,
}

const fn share(games: i64, won: i64) -> WinShare {
    WinShare { games, won }
}

/// The decks by [`SIZES`], those with enough games.
fn sizes(counts: &[CardShare]) -> Vec<SizeWinShare> {
    SIZES
        .into_iter()
        .filter_map(|(from, to)| {
            let of = counts.iter().filter(|of| {
                of.which >= i32::from(from) && to.is_none_or(|to| of.which <= i32::from(to))
            });
            let (games, won) = of.fold((0, 0), |(games, won), of| (games + of.games, won + of.won));
            (games >= SHARE_FROM).then(|| SizeWinShare {
                from,
                to,
                share: share(games, won),
            })
        })
        .collect()
}

fn sums(counts: store::Balance) -> BalanceSums {
    let Share { games, won } = counts.began;
    BalanceSums {
        games: counts.games,
        began: (games >= SHARE_FROM).then(|| share(games, won)),
        began_by_format: counts
            .formats
            .into_iter()
            .map(|of| FormatWinShare {
                format: of.what,
                share: share(of.games, of.won),
            })
            .collect(),
        colours: counts
            .colours
            .into_iter()
            .filter_map(|of| {
                Some(ColourWinShare {
                    colours: of.what?,
                    share: share(of.games, of.won),
                })
            })
            .collect(),
        commanders: counts
            .commanders
            .iter()
            .filter_map(|of| {
                let card = u32::try_from(of.which).ok()?;
                Some(CommanderWinShare {
                    card,
                    name: crate::blocks::pool_name(card)?,
                    share: share(of.games, of.won),
                })
            })
            .collect(),
        deck_sizes: sizes(&counts.sizes),
        turns: counts
            .turns
            .iter()
            .map(|of| TurnCounts {
                turn: of.turn,
                later: of.turn > LAST_TURN,
                won: of.won,
                drawn: of.drawn,
                given_up: of.given_up,
                other: of.other,
            })
            .collect(),
    }
}

/// `GET /manage/statistics/balance`: who won a period's games.
///
/// @route GET /manage/statistics/balance
/// @scope public
/// @operation-id `manage_balance`
/// @summary Who wins at a gateway, for its administrator
/// @description Shares of wins over the games of two that one of them won in the
/// last 7, 30, 90 or 365 UTC days: of whoever began, by format, colours,
/// commander and size of the deck; and on which turn games ended; beside the same
/// of as many days before. A share of fewer than `share_from` games is left out.
/// Counted at most once a minute for each period, of 90 days or more every ten
/// minutes. A read is not logged.
/// @tag Administration
/// @security bearer
/// @query-params `$BalanceAsked`
/// @return 200: `$ManageBalance` "The period and the one before"
/// @return 400: `$ErrorBody` "Another number of days"
/// @return 500: `$ErrorBody` "It could not be counted"
/// @return 503: `$ErrorBody` "It is still being counted: ask again after `Retry-After` seconds"
/// @insert `ManageRefusals`
async fn balance(
    State(state): State<Shared>,
    Query(asked): Query<BalanceAsked>,
) -> Result<Json<Kept<ManageBalance>>, Response> {
    let days = period(asked.days)?;
    let people_only = asked.people_only;
    let counting = Arc::clone(&state);
    let make = async move {
        let at = OffsetDateTime::now_utc();
        let failed = |e: sea_orm::DbErr| db_failed(&e);
        let [now, before] = store::of(&counting.db, at, days, people_only)
            .await
            .map_err(failed)?;
        Ok(ManageBalance {
            at: iso(at),
            days,
            waiting: tallies::waiting(&counting.db, at, &unsettled(&counting))
                .await
                .map_err(failed)?,
            share_from: SHARE_FROM,
            began_since: tallies::since(&counting.db, "acts").await.map_err(failed)?,
            now: sums(now),
            before: sums(before),
        })
    };
    let counts = &state.manage.sums.balance;
    let kept = counts
        .or(&state.manage.turns, (days, people_only), days, make)
        .await?;
    Ok(Json(Kept(kept)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_size_is_in_one_step_and_few_games_in_none() {
        let mut next = 0;
        for (from, to) in SIZES {
            assert_eq!(from, next);
            next = to.map_or(0, |to| to + 1);
        }
        assert_eq!(next, 0, "the last has no end");
        let of = |which, games, won| CardShare { which, games, won };
        let told = sizes(&[of(40, 12, 5), of(41, 8, 6), of(60, 19, 9), of(250, 20, 0)]);
        let step = |from, to, games, won| SizeWinShare {
            from,
            to,
            share: share(games, won),
        };
        assert_eq!(told, [step(40, Some(45), 20, 11), step(101, None, 20, 0)]);
    }
}
