//! The finished games: `GET /manage/games`. How a game ran is in its record,
//! which no administrator reads here.

use axum::Router;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::Json;
use axum::routing::get;
use baylee_db::manage::games::{self as store, Sought};
use serde::{Deserialize, Serialize};

use crate::admin::{Refusal, db_failed};
use crate::{Shared, err};

/// The games on a page.
const PAGE: u32 = 25;

/// The kinds a game can be of.
pub(super) const KINDS: [&str; 8] = [
    "ranked",
    "room",
    "draft",
    "tower",
    "adventure",
    "challenge",
    "lab",
    "unknown",
];

pub(super) fn routes() -> Router<Shared> {
    Router::new().route("/manage/games", get(games))
}

/// The games whose record may still lack its end or a part of it: those being
/// played, and those that ended a moment ago. A record without an end is a game
/// that was cut off unless it is one of these.
pub(crate) fn unsettled(state: &Shared) -> Vec<String> {
    let lobby = state.lobby.lock();
    lobby
        .unsettled(crate::auth::now_secs())
        .map(|game| game.id.clone())
        .collect()
}

/// Which finished games `GET /manage/games` lists.
/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GamesAsked {
    /// @description Of this kind; `unknown` for those from before kinds were
    /// kept.
    /// @openapi enum: [ranked, room, draft, tower, adventure, challenge, lab, unknown]
    kind: Option<String>,
    /// @description Of this format, by Scryfall's key.
    format: Option<String>,
    /// @description That this account sat in, by its id at this gateway.
    /// @openapi format: uuid
    player: Option<String>,
    /// @description Another account at the table, with player.
    against: Option<uuid::Uuid>,
    /// @description How the player fared.
    /// @openapi enum: [won, lost, drawn, unfinished]
    result: Option<String>,
    /// @description Restrict to games somebody reported.
    #[serde(default)]
    reported: bool,
    /// @description That somebody of this name sat in: a part of a display name,
    /// a tag as `#af03`, or both, at most 64 characters. A ranked chair has no
    /// name here.
    name: Option<String>,
    /// @description Begun on this UTC day.
    /// @openapi format: date
    day: Option<String>,
    /// @description Older than this one: the `next` of the page before.
    before: Option<String>,
}

impl GamesAsked {
    /// What is sought, or that this is no search.
    fn sought(self) -> Result<Sought, Refusal> {
        let refused = |why| Err(err(StatusCode::BAD_REQUEST, why));
        if let Some(kind) = &self.kind
            && !KINDS.contains(&kind.as_str())
        {
            return refused("not a kind of game");
        }
        if self
            .format
            .as_ref()
            .is_some_and(|format| format.is_empty() || format.chars().count() > 40)
        {
            return refused("not a format");
        }
        let Ok(player) = self
            .player
            .as_deref()
            .map(uuid::Uuid::parse_str)
            .transpose()
        else {
            return refused("not an account's id");
        };
        if self
            .name
            .as_ref()
            .is_some_and(|name| name.chars().count() > super::players::MAX_TEXT)
        {
            return refused("not a name");
        }
        if self.day.as_deref().is_some_and(|day| !is_day(day)) {
            return refused("not a day, such as 2026-12-24");
        }
        if self.before.as_ref().is_some_and(|id| id.len() > 64) {
            return refused("not a game's id");
        }
        if (self.against.is_some() || self.result.is_some()) && player.is_none()
            || self.against.is_some() && self.against == player
            || self
                .result
                .as_deref()
                .is_some_and(|s| !matches!(s, "won" | "lost" | "drawn" | "unfinished"))
        {
            return refused("not a player's result or opponent");
        }
        Ok(Sought {
            against: self.against,
            result: self.result,
            reported: self.reported,
            kind: self.kind,
            format: self.format,
            player,
            named: self
                .name
                .as_deref()
                .map(baylee_db::manage::players::Sought::parse),
            day: self.day,
            before: self.before,
        })
    }
}

/// Whether `text` is a day of the calendar, `2026-12-24`.
pub(super) fn is_day(text: &str) -> bool {
    let mut parts = text.split('-');
    let mut part = |digits: usize| {
        parts
            .next()
            .filter(|part| part.len() == digits && part.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|part| part.parse::<u16>().ok())
    };
    let (Some(year), Some(month), Some(day)) = (part(4), part(2), part(2)) else {
        return false;
    };
    let month = u8::try_from(month)
        .ok()
        .and_then(|month| time::Month::try_from(month).ok());
    let day = u8::try_from(day).unwrap_or(0);
    parts.next().is_none()
        && month.is_some_and(|month| {
            time::Date::from_calendar_date(i32::from(year), month, day).is_ok()
        })
}

/// `GET /manage/games`.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageGames {
    /// @description At most 25, the newest first.
    games: Vec<FinishedGame>,
    /// @description What the next page begins after (`before`); `null` on the
    /// last one.
    next: Option<String>,
}

/// One finished game.
/// @openapi
#[derive(Serialize)]
pub(crate) struct FinishedGame {
    /// @description Its id.
    id: String,
    /// @description What kind it was; `unknown` for one from before kinds were
    /// kept.
    /// @openapi enum: [ranked, room, draft, tower, adventure, challenge, lab, unknown]
    kind: String,
    /// @description Its format, by Scryfall's key, where one is known.
    format: Option<String>,
    /// @description When it began.
    /// @openapi format: date-time
    started_at: String,
    /// @description When it ended; `null` for one that was cut off.
    /// @openapi format: date-time
    ended_at: Option<String>,
    /// @description How long it took.
    length_secs: Option<i64>,
    /// @description Its turns.
    turns: Option<i32>,
    /// @description How it ended. `given_up`: the winners were left because the
    /// others gave up. `abandoned`: everybody left. `closed`: an administrator
    /// ended it. `cut_off`: its engine or the gateway stopped.
    /// @openapi enum: [won, drawn, given_up, abandoned, closed, cut_off, other]
    #[expect(clippy::doc_markdown, reason = "OpenAPI literal wire values")]
    end: String,
    /// @description The build of the engine that played it.
    build: Option<String>,
    /// @description Who sat there, in seat order.
    chairs: Vec<ChairShown>,
}

/// A chair of a finished game.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ChairShown {
    /// @description Which, from 0.
    seat: i16,
    /// @description Who it was. `model`: a language model, or an AI player of
    /// the ranked ladder.
    /// @openapi enum: [person, house, model, unknown]
    sitter: String,
    /// @description `Name#Tag`; `null` for a ranked chair, which only Baylee
    /// Central can name, for one no account held, and for an account that is
    /// gone.
    player: Option<String>,
    /// @description Their account at this gateway, where `player` is one.
    /// @openapi format: uuid
    account_id: Option<String>,
    /// @description Which level of the house AI or which model it was, where the
    /// game's record says so.
    mind: Option<String>,
    /// @description The colours of its deck, as `WUBRG` letters; empty for none.
    colours: Option<String>,
    /// @description Its commander.
    commander: Option<&'static str>,
    /// @description Whether it won.
    won: bool,
}

/// A finished game as it is shown.
pub(super) fn shown(game: store::Game) -> FinishedGame {
    FinishedGame {
        id: game.id,
        kind: game.kind,
        format: game.format,
        started_at: game.started_at,
        ended_at: game.ended_at,
        length_secs: game.length_secs,
        turns: game.turns,
        end: game.end,
        build: game.build,
        chairs: game
            .chairs
            .into_iter()
            .map(|chair| ChairShown {
                seat: chair.seat,
                sitter: chair.seated.unwrap_or_else(|| "unknown".to_owned()),
                player: chair
                    .name
                    .zip(chair.tag)
                    .map(|(name, tag)| crate::handle::handle(&name, tag)),
                account_id: chair.account.map(|id| id.to_string()),
                mind: chair.mind,
                colours: chair.colours,
                commander: chair
                    .commander
                    .and_then(|card| crate::blocks::pool_name(u32::try_from(card).ok()?)),
                won: chair.won,
            })
            .collect(),
    }
}

/// `GET /manage/games`: the finished games, searched and paged.
///
/// @route GET /manage/games
/// @scope public
/// @operation-id `manage_games`
/// @summary A gateway's finished games, for its administrator
/// @description The games that are over, the newest first, 25 a page: what kind
/// they were, their format, length and turns, how they ended, the engine's build
/// and who sat there. A game being played is at `GET /manage/live`. A fight of
/// the Tower is here once it ended. No hand, no action and no chat of any of
/// them. A read is not logged.
/// @tag Administration
/// @security bearer
/// @query-params `$GamesAsked`
/// @return 400: `$ErrorBody` "Not a search: a kind that is none, a format over 40 characters, an id or a day that is none, or an unknown field"
/// @insert `ManageRefusals`
async fn games(
    State(state): State<Shared>,
    Query(asked): Query<GamesAsked>,
) -> Result<Json<ManageGames>, Refusal> {
    let sought = asked.sought()?;
    let _turn = match sought.named {
        Some(_) => Some(state.manage.searches.turn().await?),
        None => None,
    };
    let mut games = store::finished(&state.db, &sought, &unsettled(&state), PAGE + 1)
        .await
        .map_err(|e| db_failed(&e))?;
    let more = games.len() > PAGE as usize;
    games.truncate(PAGE as usize);
    Ok(Json(ManageGames {
        next: games.last().filter(|_| more).map(|game| game.id.clone()),
        games: games.into_iter().map(shown).collect(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_is_one_of_the_calendar() {
        for day in ["2026-12-24", "2028-02-29"] {
            assert!(is_day(day), "{day}");
        }
        for none in [
            "",
            "2026-12",
            "2026-12-24-1",
            "2026-13-01",
            "2026-02-30",
            "26-12-24",
            "2026-1-24",
            "+026-12-24",
            "2026-12-24'; --",
        ] {
            assert!(!is_day(none), "{none}");
        }
    }

    #[test]
    fn what_is_no_search_is_refused_before_the_store_is_asked() {
        let asked = |change: fn(&mut GamesAsked)| {
            let mut asked = GamesAsked {
                kind: None,
                format: None,
                player: None,
                against: None,
                result: None,
                reported: false,
                name: None,
                day: None,
                before: None,
            };
            change(&mut asked);
            asked.sought()
        };
        assert_eq!(asked(|_| {}).ok(), Some(Sought::default()));
        assert!(asked(|a| a.kind = Some("tower".into())).is_ok());
        assert!(asked(|a| a.kind = Some("chess".into())).is_err());
        assert!(asked(|a| a.format = Some(String::new())).is_err());
        assert!(asked(|a| a.player = Some("ava".into())).is_err());
        assert!(asked(|a| a.day = Some("today".into())).is_err());
        assert!(asked(|a| a.before = Some("x".repeat(65))).is_err());
    }
}
