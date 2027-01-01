//! The gateway's accounts: `GET /manage/players`, `GET /manage/players/{id}`,
//! and a ban or its end. No sign-in name, address or e-mail is in any of
//! it, and nobody is found by their sign-in name.

use std::collections::BTreeMap;

use axum::Router;
use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::Json;
use axum::routing::{get, post};
use baylee_db::manage::games as played;
use baylee_db::manage::players::{self as store, Sought};
use central_crypto::jwt::OrderClaim;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use zeroize::Zeroizing;

use super::games::{FinishedGame, shown, unsettled};
use super::orders::{Just, by, carried, id_of, read};
use super::secret;
use crate::admin::{Refusal, db_failed};
use crate::central::Administrator;
use crate::{Shared, err};

/// The longest text a search takes, in characters: a name and a tag.
pub(super) const MAX_TEXT: usize = 64;
/// How far a list is paged.
pub(super) const MAX_OFFSET: u32 = 100_000;
/// The games on one person's page.
const LATEST: u32 = 10;

pub(super) fn routes() -> Router<Shared> {
    Router::new()
        .route("/manage/players", get(players))
        .route("/manage/players/{id}", get(player))
        .route("/manage/players/{id}/ban", post(ban))
        .route("/manage/players/{id}/unban", post(unban))
}

/// What those who ordered something are called. The store keeps an order's hand
/// as the audit names it: an account at Baylee Central, or the name the
/// console's caller gave.
pub(super) struct Hands(BTreeMap<String, String>);

impl Hands {
    pub(super) async fn of(state: &Shared, mut hands: Vec<String>) -> Result<Self, Refusal> {
        hands.retain(|hand| uuid::Uuid::parse_str(hand).is_ok());
        hands.sort_unstable();
        hands.dedup();
        let db = store::searching(&state.db)
            .await
            .map_err(|e| db_failed(&e))?;
        let known = store::known(&db, hands).await.map_err(|e| db_failed(&e))?;
        db.commit().await.map_err(|e| db_failed(&e))?;
        Ok(Self(
            known
                .into_iter()
                .map(|(hand, (name, tag))| (hand, crate::handle::handle(&name, tag)))
                .collect(),
        ))
    }

    /// What `hand` is called; nothing for an id nobody here has, which would
    /// tell a reader as little.
    pub(super) fn named(&self, hand: &str) -> Option<String> {
        self.0.get(hand).cloned().or_else(|| {
            let id = hand.is_empty() || uuid::Uuid::parse_str(hand).is_ok();
            (!id).then(|| hand.to_owned())
        })
    }
}

/// Which accounts `GET /manage/players` lists.
/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PlayersAsked {
    /// @description A part of a display name, a tag as `#af03`, or both; none for
    /// all of them. At most 64 characters.
    #[serde(default)]
    q: String,
    /// @description How many to skip: at most 100000.
    #[serde(default)]
    offset: u32,
}

/// `GET /manage/players`.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManagePlayers {
    /// @description At most fifty, those who were here last first.
    players: Vec<PlayerShown>,
    /// @description How many the search finds.
    total: i64,
}

/// One account, as the administration sees it from the client.
/// @openapi
#[derive(Serialize)]
pub(crate) struct PlayerShown {
    /// @description Its id at this gateway.
    /// @openapi format: uuid
    id: String,
    /// @description `Name#Tag`.
    handle: String,
    /// @description Whether it is a guest.
    guest: bool,
    /// @description Since when it is here.
    /// @openapi format: date-time
    since: String,
    /// @description The last UTC day it was here, or `null`. A moment is not
    /// kept.
    /// @openapi format: date
    last_here: Option<String>,
    /// @description Whether it is here now.
    online: bool,
    /// @description The games it sat in. A ranked game is not among them: whose
    /// its chairs were, only Baylee Central knows.
    games: i64,
    /// @description The ban in force on it.
    ban: Option<BanShown>,
}

/// A ban, as the administration sees it.
/// @openapi
#[derive(Serialize)]
pub(crate) struct BanShown {
    /// @description Why, which its player reads.
    reason: String,
    /// @description Since when.
    /// @openapi format: date-time
    at: String,
    /// @description Until when; `null` for good.
    /// @openapi format: date-time
    until: Option<String>,
    /// @description Who ordered it: `Name#Tag`, or the name the console's caller
    /// gave; `null` where this gateway cannot name them.
    by: Option<String>,
    /// @description When it was lifted, or replaced by the next one.
    /// @openapi format: date-time
    lifted_at: Option<String>,
    /// @description Who lifted it.
    lifted_by: Option<String>,
}

pub(super) fn ban_shown(ban: &store::Ban, hands: &Hands) -> BanShown {
    BanShown {
        reason: ban.reason.clone(),
        at: ban.at.clone(),
        until: ban.until.clone(),
        by: hands.named(&ban.by),
        lifted_at: ban.lifted_at.clone(),
        lifted_by: ban.lifted_by.as_deref().and_then(|who| hands.named(who)),
    }
}

fn player_shown(state: &Shared, row: &store::Player, hands: &Hands) -> PlayerShown {
    let id = row.id.to_string();
    let online = state.presence.here(&id);
    PlayerShown {
        handle: crate::handle::handle(&row.display_name, row.tag),
        guest: row.guest,
        since: row.since.clone(),
        last_here: if online {
            Some(OffsetDateTime::now_utc().date().to_string())
        } else {
            row.last_here.clone()
        },
        online,
        games: row.games,
        ban: row.ban.as_ref().map(|ban| ban_shown(ban, hands)),
        id,
    }
}

/// Everybody who banned one of `bans` or lifted it.
pub(super) fn ordering<'a>(bans: impl Iterator<Item = &'a store::Ban>) -> Vec<String> {
    let mut hands = Vec::new();
    for ban in bans {
        hands.push(ban.by.clone());
        hands.extend(ban.lifted_by.clone());
    }
    hands
}

/// `GET /manage/players`: the accounts here, searched and paged.
///
/// @route GET /manage/players
/// @scope public
/// @summary A gateway's accounts, for its administrator
/// @description The accounts of this gateway, guests among them, fifty a page:
/// their names, since when they are here, the day they were here last, how many
/// games they sat in and a ban. A sign-in name is neither shown nor searched. A
/// read is not logged.
/// @tag Administration
/// @security bearer
/// @query-params `$PlayersAsked`
/// @return 400: `$ErrorBody` "A text over 64 characters, or an offset over 100000"
/// @insert `ManageRefusals`
async fn players(
    State(state): State<Shared>,
    Query(asked): Query<PlayersAsked>,
) -> Result<Json<ManagePlayers>, Refusal> {
    if asked.q.chars().count() > MAX_TEXT || asked.offset > MAX_OFFSET {
        return Err(err(StatusCode::BAD_REQUEST, "not a search"));
    }
    let now = OffsetDateTime::now_utc();
    let sought = Sought::parse(&asked.q);
    let _turn = if asked.q.trim().is_empty() {
        None
    } else {
        Some(state.manage.searches.turn().await?)
    };
    let (rows, total) = store::search(&state.db, &sought, now, asked.offset)
        .await
        .map_err(|e| db_failed(&e))?;
    let hands = ordering(rows.iter().filter_map(|row| row.ban.as_ref()));
    let hands = Hands::of(&state, hands).await?;
    Ok(Json(ManagePlayers {
        players: rows
            .iter()
            .map(|row| player_shown(&state, row, &hands))
            .collect(),
        total,
    }))
}

/// `GET /manage/players/{id}`.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManagePlayer {
    /// @description The account, as the list shows it.
    player: PlayerShown,
    /// @description How many decks it keeps.
    decks: i64,
    /// @description Its latest ten games, the newest first; the rest are at `GET
    /// /manage/games?player=`.
    games: Vec<FinishedGame>,
    /// @description Its latest twenty bans, the newest first, those that ended
    /// or were lifted among them.
    bans: Vec<BanShown>,
    /// @description Whether it is the caller's own, which they cannot ban.
    yourself: bool,
}

/// `GET /manage/players/{id}`: one account's page.
///
/// @route GET /manage/players/{id}
/// @scope public
/// @operation-id `manage_player`
/// @summary One account of a gateway, for its administrator
/// @description One account: what the list says of it, how many decks it keeps,
/// its latest games and its bans. No address, e-mail or sign-in name; its decks
/// have a page of their own. A read is not logged.
/// @tag Administration
/// @security bearer
/// @path-param id: String format=uuid "The account's id at this gateway"
/// @return 404: `$ErrorBody` "No such account"
/// @insert `ManageRefusals`
async fn player(
    State(state): State<Shared>,
    axum::Extension(admin): axum::Extension<Administrator>,
    Path(id): Path<String>,
) -> Result<Json<ManagePlayer>, Refusal> {
    const NONE: &str = "no such account";
    let id = id_of(&id, NONE)?;
    let now = OffsetDateTime::now_utc();
    let (row, bans) = store::one(&state.db, id, now)
        .await
        .map_err(|e| db_failed(&e))?
        .ok_or_else(|| err(StatusCode::NOT_FOUND, NONE))?;
    let sought = played::Sought {
        player: Some(id),
        ..played::Sought::default()
    };
    let games = played::finished(&state.db, &sought, &unsettled(&state), LATEST)
        .await
        .map_err(|e| db_failed(&e))?;
    let hands = ordering(bans.iter().chain(&row.ban));
    let hands = Hands::of(&state, hands).await?;
    Ok(Json(ManagePlayer {
        yourself: id.to_string() == admin.live.account(),
        decks: row.decks,
        player: player_shown(&state, &row, &hands),
        games: games.into_iter().map(shown).collect(),
        bans: bans.iter().map(|ban| ban_shown(ban, &hands)).collect(),
    }))
}

/// What `POST /manage/players/{id}/ban` takes.
/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ManageBan {
    /// @description A token Baylee Central signed for banning exactly this
    /// account from this session within the last 30 seconds, not used before.
    /// @openapi type: string
    #[serde(deserialize_with = "secret")]
    token: Zeroizing<String>,
    /// @description Why, which the player is shown: 1 to 500 characters after
    /// trimming, one line.
    reason: String,
    /// @description When the ban ends, an RFC 3339 moment in the future; absent
    /// or `null` for good.
    /// @openapi format: date-time
    #[serde(default)]
    until: Option<String>,
}

/// `POST /manage/players/{id}/ban`: bans an account.
///
/// @route POST /manage/players/{id}/ban
/// @scope public
/// @operation-id `manage_ban`
/// @summary Ban an account, as its gateway's administrator
/// @description Bans an account the way `PUT /admin/accounts/{id}/ban` does,
/// replacing any ban it had: it leaves every room and game, its sockets close
/// and its sessions here end. Nobody bans their own account from here, nor that of
/// another administrator of this gateway or of its owner: Baylee Central is asked
/// whether it is one, and nobody is banned while it does not answer. Asked for
/// with a token Central signed at that moment for this account. Logged with the
/// administrator's account at Central, without the reason.
/// @tag Administration
/// @security bearer
/// @path-param id: String format=uuid "The account's id at this gateway"
/// @body `$ManageBan`
/// @return 204: "Banned"
/// @return 400: `$ErrorBody` "Not a ban (an unknown field included), no reason, one over 500 characters or of two lines, or an end that is not RFC 3339 or has passed"
/// @return 404: `$ErrorBody` "No such account"
/// @return 409: `$ErrorBody` "It is the caller's own account, or this gateway's administrator or owner, or `BAYLEE_ADMIN_ORDERS` leaves this order out"
/// @insert `ManageOrderRefusals`
async fn ban(
    State(state): State<Shared>,
    axum::Extension(admin): axum::Extension<Administrator>,
    Path(id): Path<String>,
    body: Bytes,
) -> Result<StatusCode, Refusal> {
    let order: ManageBan = read(
        &body,
        "send {\"token\": \"…\", \"reason\": \"…\", \"until\": \"2027-01-15T08:00:00Z\" or null}",
    )?;
    let ban = crate::moderation::ban_of(&order.reason, order.until.as_deref())?;
    let id = id_of(&id, "no such account")?;
    if id.to_string() == admin.live.account() {
        return Err(err(
            StatusCode::CONFLICT,
            "you cannot ban your own account from here",
        ));
    }
    let account = id.into_bytes();
    let work = async {
        let id = id.to_string();
        if crate::central::administers(&state, &id).await? {
            return Err(err(
                StatusCode::CONFLICT,
                "this account administers this gateway",
            ));
        }
        crate::moderation::ban_account(&state, &id, ban, &by(&admin)).await?;
        Ok(StatusCode::NO_CONTENT)
    };
    let claim = OrderClaim::Ban { account };
    carried(&state, &admin, &order.token, &claim, work).await
}

/// `POST /manage/players/{id}/unban`: lifts an account's ban.
///
/// @route POST /manage/players/{id}/unban
/// @scope public
/// @operation-id `manage_unban`
/// @summary Lift an account's ban, as its gateway's administrator
/// @description Lifts the ban on an account the way `DELETE
/// /admin/accounts/{id}/ban` does. Asked for with a token Central signed at that
/// moment for this account. Logged with the administrator's account at Central.
/// @tag Administration
/// @security bearer
/// @path-param id: String format=uuid "The account's id at this gateway"
/// @body `$Just`
/// @return 204: "Lifted"
/// @return 400: `$ErrorBody` "Not an order (an unknown field included)"
/// @return 404: `$ErrorBody` "No banned account by that id"
/// @return 409: `$ErrorBody` "`BAYLEE_ADMIN_ORDERS` leaves this order out"
/// @insert `ManageOrderRefusals`
async fn unban(
    State(state): State<Shared>,
    axum::Extension(admin): axum::Extension<Administrator>,
    Path(id): Path<String>,
    body: Bytes,
) -> Result<StatusCode, Refusal> {
    let order: Just = read(&body, "send {\"token\": \"…\"}")?;
    let id = id_of(&id, "no banned account by that id")?;
    let account = id.into_bytes();
    let work = async {
        crate::moderation::lift_ban(&state, &id.to_string(), &by(&admin)).await?;
        Ok(StatusCode::NO_CONTENT)
    };
    let claim = OrderClaim::LiftBan { account };
    carried(&state, &admin, &order.token, &claim, work).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hand_is_named_and_never_shown_as_an_id() {
        const ID: &str = "019b2f6e-1c00-7b00-8b00-00000000002a";
        let hands = Hands([(ID.to_owned(), "Ada#af03".to_owned())].into());
        assert_eq!(hands.named(ID).as_deref(), Some("Ada#af03"));
        assert_eq!(hands.named("ops").as_deref(), Some("ops"));
        assert_eq!(hands.named("019b2f6e-1c00-7b00-8b00-00000000002b"), None);
        assert_eq!(hands.named(""), None);
    }
}
