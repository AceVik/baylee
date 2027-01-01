//! What the administration tells players: `GET` and `POST
//! /manage/announcements`, `POST /manage/announcements/{id}/end` and `POST
//! /manage/games/{id}/say`. The players read it in the lobby's listing
//! (`announce.rs`).

use axum::Router;
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::Json;
use axum::routing::{get, post};
use baylee_db::manage::notices::{self, NewAnnouncement};
use central_crypto::jwt::OrderClaim;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use zeroize::Zeroizing;

use super::orders::{Just, by, carried, id_of, read};
use super::players::Hands;
use super::{ranked_match, secret};
use crate::admin::{Refusal, db_failed};
use crate::announce::Announcement;
use crate::blocks::iso;
use crate::central::Administrator;
use crate::moderation::one_line;
use crate::{Shared, err};

/// The longest announcement, in characters.
const MAX_ANNOUNCEMENT: usize = 300;
/// The longest line to a table, in characters.
const MAX_LINE: usize = 200;
/// How far ahead an announcement may end, in days.
const MAX_DAYS: i64 = 14;

pub(super) fn routes() -> Router<Shared> {
    Router::new()
        .route("/manage/announcements", get(announcements).post(announce))
        .route("/manage/announcements/{id}/end", post(end))
        .route("/manage/games/{id}/say", post(say))
}

/// `GET /manage/announcements`.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageAnnouncements {
    /// @description The newest fifty, whether they hold or are over.
    announcements: Vec<Announced>,
}

/// An announcement as the administration reads it.
/// @openapi
#[derive(Serialize)]
pub(crate) struct Announced {
    #[serde(flatten)]
    said: Announcement,
    /// @description When it was made.
    /// @openapi format: date-time
    at: String,
    /// @description Who made it, `Name#Tag`; `null` for an account that is not
    /// at this gateway any more.
    by: Option<String>,
    /// @description When it was taken back, if it was.
    /// @openapi format: date-time
    ended_at: Option<String>,
    /// @description Who took it back.
    ended_by: Option<String>,
    /// @description Whether it is shown now.
    shown: bool,
}

/// `GET /manage/announcements`: what everybody here is told and was told.
///
/// @route GET /manage/announcements
/// @scope public
/// @summary The announcements of a gateway, for its administrator
/// @description What everybody on this gateway is told now and was told last,
/// the newest first. A read is not logged.
/// @tag Administration
/// @security bearer
/// @insert `ManageRefusals`
async fn announcements(State(state): State<Shared>) -> Result<Json<ManageAnnouncements>, Refusal> {
    let rows = notices::newest(&state.db)
        .await
        .map_err(|e| db_failed(&e))?;
    let mut hands = Vec::new();
    for row in &rows {
        hands.push(row.created_by.clone());
        hands.extend(row.ended_by.clone());
    }
    let hands = Hands::of(&state, hands).await?;
    let now = OffsetDateTime::now_utc();
    let announcements = rows
        .iter()
        .map(|row| Announced {
            said: row.into(),
            at: iso(row.created_at),
            by: hands.named(&row.created_by),
            ended_at: row.ended_at.map(iso),
            ended_by: row.ended_by.as_deref().and_then(|who| hands.named(who)),
            shown: row.holds(now),
        })
        .collect();
    Ok(Json(ManageAnnouncements { announcements }))
}

/// What `POST /manage/announcements` takes.
/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Announce {
    /// @description A token Baylee Central signed for making one announcement
    /// from this session within the last 30 seconds, not used before.
    /// @openapi type: string
    #[serde(deserialize_with = "secret")]
    token: Zeroizing<String>,
    /// @description The text, which everybody here reads: 1 to 300 characters
    /// after trimming, one line.
    text: String,
    /// @description How grave it is.
    /// @openapi enum: [note, warning, maintenance]
    weight: String,
    /// @description When the maintenance begins, an RFC 3339 moment before
    /// `until`. Needed for a `maintenance`, and refused for anything else.
    /// @openapi format: date-time
    #[serde(default)]
    starts_at: Option<String>,
    /// @description Until when it is shown, an RFC 3339 moment at most 14 days
    /// ahead.
    /// @openapi format: date-time
    until: String,
}

fn moment(text: &str) -> Result<OffsetDateTime, Refusal> {
    OffsetDateTime::parse(text.trim(), &time::format_description::well_known::Rfc3339).map_err(
        |_| {
            err(
                StatusCode::BAD_REQUEST,
                "a moment is in RFC 3339, such as 2027-01-15T08:00:00Z",
            )
        },
    )
}

/// When an announcement of `weight` begins and ends, or why it cannot.
fn span(
    weight: &str,
    starts_at: Option<&str>,
    until: &str,
    now: OffsetDateTime,
) -> Result<(&'static str, Option<OffsetDateTime>, OffsetDateTime), Refusal> {
    let refused = |why| Err(err(StatusCode::BAD_REQUEST, why));
    let weight = match weight {
        "note" => "note",
        "warning" => "warning",
        "maintenance" => "maintenance",
        _ => return refused("an announcement is a note, a warning or a maintenance"),
    };
    let until = moment(until)?;
    if until <= now {
        return refused("until has already passed");
    }
    if until > now + time::Duration::days(MAX_DAYS) {
        return refused("an announcement is shown for at most 14 days");
    }
    let starts_at = starts_at.map(moment).transpose()?;
    match (weight, starts_at) {
        ("maintenance", None) => refused("a maintenance says when it begins"),
        ("maintenance", Some(begins)) if begins > until => {
            refused("a maintenance begins before its announcement ends")
        }
        ("maintenance", begins) => Ok((weight, begins, until)),
        (_, Some(_)) => refused("only a maintenance has a beginning"),
        (_, None) => Ok((weight, None, until)),
    }
}

/// `POST /manage/announcements`: tells everybody on this gateway something.
///
/// @route POST /manage/announcements
/// @scope public
/// @summary Tell everybody on a gateway something, as its administrator
/// @description Makes an announcement: every client with a lobby socket has it
/// in its listing (`announcements`) at once, at a table as well as in the lobby,
/// until it ends or is taken back. At most ten hold at a time. Asked for with a
/// token Central signed at that moment for one announcement. Logged with the
/// administrator's account at Central, without the text.
/// @tag Administration
/// @security bearer
/// @body `$Announce`
/// @return 204: "Everybody is told"
/// @return 400: `$ErrorBody` "Not an announcement (an unknown field included): no text, one over 300 characters or of two lines, another weight, a moment that is none, an end that has passed or is over 14 days ahead, or a beginning where there is none or none where one is needed"
/// @return 409: `$ErrorBody` "Ten announcements hold already, or `BAYLEE_ADMIN_ORDERS` leaves this order out"
/// @insert `ManageOrderRefusals`
async fn announce(
    State(state): State<Shared>,
    axum::Extension(admin): axum::Extension<Administrator>,
    body: Bytes,
) -> Result<StatusCode, Refusal> {
    let order: Announce = read(
        &body,
        "send {\"token\", \"text\", \"weight\", \"starts_at\"?, \"until\"}",
    )?;
    let now = OffsetDateTime::now_utc();
    let said = one_line("an announcement", &order.text, MAX_ANNOUNCEMENT)?;
    let (weight, starts_at, until) =
        span(&order.weight, order.starts_at.as_deref(), &order.until, now)?;
    let work = async {
        let by = by(&admin);
        let new = NewAnnouncement {
            weight,
            said,
            starts_at,
            until,
            by: by.admin.clone(),
        };
        let id = notices::make(&state.db, &new, now)
            .await
            .map_err(|e| db_failed(&e))?
            .ok_or_else(|| {
                err(
                    StatusCode::CONFLICT,
                    "ten announcements hold already; take one back first",
                )
            })?;
        by.did("announcement.make", &id.to_string());
        told(&state).await;
        Ok(StatusCode::NO_CONTENT)
    };
    carried(&state, &admin, &order.token, &OrderClaim::Announce {}, work).await
}

/// Reads the announcements after a change and tells the lists; a failure leaves
/// the periodic refresh to catch up.
async fn told(state: &Shared) {
    match state.board.reload(&state.db).await {
        Ok(true) => state.lobby_moved(),
        Ok(false) => {}
        Err(e) => {
            tracing::error!("announcements: could not read them again after a change: {e}");
        }
    }
}

/// `POST /manage/announcements/{id}/end`: takes an announcement back.
///
/// @route POST /manage/announcements/{id}/end
/// @scope public
/// @operation-id `manage_end_announcement`
/// @summary Take an announcement back, as a gateway's administrator
/// @description The announcement leaves every client's listing at once. Asked
/// for with a token Central signed at that moment for this announcement. Logged
/// with the administrator's account at Central.
/// @tag Administration
/// @security bearer
/// @path-param id: String format=uuid "The announcement's id"
/// @body `$Just`
/// @return 204: "It is shown no more"
/// @return 400: `$ErrorBody` "Not an order (an unknown field included)"
/// @return 404: `$ErrorBody` "No such announcement holds"
/// @return 409: `$ErrorBody` "`BAYLEE_ADMIN_ORDERS` leaves this order out"
/// @insert `ManageOrderRefusals`
async fn end(
    State(state): State<Shared>,
    axum::Extension(admin): axum::Extension<Administrator>,
    Path(id): Path<String>,
    body: Bytes,
) -> Result<StatusCode, Refusal> {
    const NONE: &str = "no such announcement holds";
    let order: Just = read(&body, "send {\"token\": \"…\"}")?;
    let id = id_of(&id, NONE)?;
    let claim = OrderClaim::EndAnnouncement {
        announcement: id.into_bytes(),
    };
    let work = async {
        if state
            .maintenance
            .planned()
            .is_some_and(|planned| planned.said == id)
        {
            return Err(err(
                StatusCode::CONFLICT,
                "end the maintenance to withdraw this notice",
            ));
        }
        let by = by(&admin);
        if !notices::end(&state.db, id, &by.admin, OffsetDateTime::now_utc())
            .await
            .map_err(|e| db_failed(&e))?
        {
            return Err(err(StatusCode::NOT_FOUND, NONE));
        }
        by.did("announcement.end", &id.to_string());
        told(&state).await;
        Ok(StatusCode::NO_CONTENT)
    };
    carried(&state, &admin, &order.token, &claim, work).await
}

/// What `POST /manage/games/{id}/say` takes.
/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Say {
    /// @description A token Baylee Central signed for saying one line to exactly
    /// this table from this session within the last 30 seconds, not used before.
    /// @openapi type: string
    #[serde(deserialize_with = "secret")]
    token: Zeroizing<String>,
    /// @description The line, which the people of the table read: 1 to 200
    /// characters after trimming.
    text: String,
}

/// Why the administrator `account` can say no line to `game`; `None` when they
/// can. The players of a ranked table are not known here by their accounts, so
/// nobody would read it, and at a table of their own they are one of the players
/// and not the server.
pub(super) fn silent(game: &crate::lobby::LobbyGame, account: &str) -> Option<&'static str> {
    if ranked_match(game).is_some() {
        Some("the players of a ranked table are not known here")
    } else if crate::moderation::people(game)
        .iter()
        .any(|who| who == account)
    {
        Some("you are at this table yourself")
    } else {
        None
    }
}

/// `POST /manage/games/{id}/say {"token","text"}`: a line to one table, as the
/// administration.
///
/// @route POST /manage/games/{id}/say
/// @scope public
/// @summary Say a line to a table, as its gateway's administrator
/// @description The people of a waiting room or a running game have the line in
/// their lobby listing (`lines`) for two minutes. It is no chat: nobody can
/// answer it, and it says that the administration speaks, not who. Not to a
/// ranked table, whose chairs have only pseudonyms here, nor to one the caller is
/// at. Asked for with a token Central signed at that moment for this table. Logged
/// with the administrator's account at Central, without the line.
/// @tag Administration
/// @security bearer
/// @path-param id: String "The game's id"
/// @body `$Say`
/// @return 204: "The table is told"
/// @return 400: `$ErrorBody` "Not a line (an unknown field included), none, one over 200 characters or of two lines"
/// @return 404: `$ErrorBody` "No such table"
/// @return 409: `$ErrorBody` "It is a ranked table, or one the caller sits at or hosts, or `BAYLEE_ADMIN_ORDERS` leaves this order out"
/// @insert `ManageOrderRefusals`
async fn say(
    State(state): State<Shared>,
    axum::Extension(admin): axum::Extension<Administrator>,
    Path(game_id): Path<String>,
    body: Bytes,
) -> Result<StatusCode, Refusal> {
    const NONE: &str = "no such table";
    let order: Say = read(&body, "send {\"token\": \"…\", \"text\": \"…\"}")?;
    let text = one_line("a line", &order.text, MAX_LINE)?;
    let game = id_of(&game_id, NONE)?.into_bytes();
    let work = async {
        {
            let lobby = state.lobby.lock();
            let game = lobby
                .games
                .get(&game_id)
                .filter(|game| game.state != crate::lobby::LobbyState::Over)
                .ok_or_else(|| err(StatusCode::NOT_FOUND, NONE))?;
            if let Some(why) = silent(game, admin.live.account()) {
                return Err(err(StatusCode::CONFLICT, why));
            }
            state.board.tell(game, text);
        }
        by(&admin).did("table.say", &game_id);
        state.lobby_moved();
        Ok(StatusCode::NO_CONTENT)
    };
    carried(
        &state,
        &admin,
        &order.token,
        &OrderClaim::Say { game },
        work,
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_maintenance_counts_down_and_nothing_is_shown_for_ever() {
        let now = OffsetDateTime::from_unix_timestamp(1_800_000_000).expect("a moment");
        let at = |hours: i64| iso(now + time::Duration::hours(hours));
        let of = |weight: &str, starts: Option<i64>, until: i64| {
            span(weight, starts.map(at).as_deref(), &at(until), now).ok()
        };
        assert_eq!(
            of("note", None, 1),
            Some(("note", None, now + time::Duration::hours(1)))
        );
        assert!(of("maintenance", Some(1), 2).is_some());
        assert!(of("maintenance", Some(2), 2).is_some());
        assert!(of("maintenance", Some(-1), 2).is_some(), "it has begun");
        assert!(of("maintenance", None, 2).is_none());
        assert!(of("maintenance", Some(3), 2).is_none());
        assert!(of("warning", Some(1), 2).is_none());
        assert!(of("urgent", None, 2).is_none());
        assert!(of("note", None, 0).is_none());
        assert!(of("note", None, 24 * 14).is_some());
        assert!(of("note", None, 24 * 14 + 1).is_none());
        assert!(span("note", None, "tomorrow", now).is_err());
    }
}
