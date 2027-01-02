//! Acting on an account or a game from the admin console (beta.8,
//! `docs/protocol/administration.md` §"Acting on an account" and §"Acting
//! on a game"), and the doors those acts close on the public side.
//!
//! - **A ban** (`PUT …/ban`, lifted with `DELETE …/ban`): a reason and an
//!   end, or none for good. An account's sessions are signed out and its
//!   next admission from Baylee Central refused (a bare `403`, as every
//!   refusal of that route is); a guest's session, which is the guest,
//!   stays and is refused with the reason. Either way its chairs,
//!   sockets and chair tickets go at once, as a deleted account's do.
//! - **A deletion** (`DELETE /admin/accounts/{id}`): what `DELETE /account`
//!   does, through [`crate::account::depart`].
//! - **Ending a game** (`POST /admin/games/{id}/close`): the engine is told
//!   (`CloseGame`), tells every seat why (`GameClosed`) and ends the game
//!   as it ends any other. Never a process killed by hand. A waiting room and
//!   a draft have no engine and are gone at once; the lobby's listing says why
//!   ([`crate::closing`]).
//!
//! Every act is an audit line on `baylee_gateway::audit`: the admin, the
//! act and the account or game, never a token or a ban's reason, which may
//! name a person. There is no password to reset: accounts are Baylee
//! Central's (`docs/central-login.md`).

use axum::Router;
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::Json;
use axum::routing::{post, put};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use crate::admin::{Actor, Admin, Refusal, iso};
use crate::audit::{Said, written};
use crate::{Shared, auth, db_down, err, err_saying, store};

/// The longest ban reason, in characters.
pub(crate) const MAX_BAN_REASON: usize = 500;

/// The longest reason a game is ended with, in characters.
pub(crate) const MAX_CLOSE_REASON: usize = 200;

/// How long an engine told to end its game may take before the gateway ends
/// it: long enough for a record that comes over a slow link. The result of a
/// game that had just ended by its rules comes behind that record.
const CLOSE_WAIT: std::time::Duration = std::time::Duration::from_secs(120);

/// How long whoever ends a game waits to hear what came of it. Their client
/// gives one exchange ten seconds.
const CLOSE_ANSWER: std::time::Duration = std::time::Duration::from_secs(7);

/// How a ban reads on a refusal: `{"reason", "until"}`, `until` an RFC 3339
/// moment in UTC or `null` for good.
/// @openapi
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub(crate) struct BanBody {
    /// Why, in the moderator's words.
    reason: String,
    /// When it ends, an RFC 3339 moment in UTC; `null` for good.
    /// @openapi format: date-time
    until: Option<String>,
}

fn iso_secs(secs: u64) -> String {
    i64::try_from(secs)
        .ok()
        .and_then(|s| OffsetDateTime::from_unix_timestamp(s).ok())
        .map_or_else(String::new, iso)
}

/// The refusal a banned account's sign-in or session is answered: `403`,
/// the whole of it in one English sentence for a client that reads only
/// `error`, and the parts in `ban` for one that says it in its own words.
pub(crate) fn ban_refusal(ban: &store::Ban) -> Refusal {
    let until = ban.until.map(iso_secs);
    let sentence = match &until {
        Some(at) => format!("This account is banned until {at}. Reason: {}", ban.reason),
        None => format!("This account is banned. Reason: {}", ban.reason),
    };
    let (status, Json(mut body)) = err_saying(StatusCode::FORBIDDEN, sentence);
    body.refusal = Some(Box::new(baylee_protocol::refusal::Refusal {
        until: ban.until.and_then(|until| i64::try_from(until).ok()),
        text: Some(ban.reason.clone()),
        ..baylee_protocol::refusal::Refusal::new(baylee_protocol::refusal::BANNED)
    }));
    body.ban = Some(Box::new(BanBody {
        reason: ban.reason.clone(),
        until,
    }));
    (status, Json(body))
}

/// Whether a session may be used: not while its account is banned, and not
/// while it must choose a new password (an account an admin reset before
/// the gateway's password routes went; such a session cannot be made since).
///
/// # Errors
///
/// [`ban_refusal`], or `401` for a password still to be chosen.
pub(crate) fn admit(session: &store::Session) -> Result<(), Refusal> {
    if let Some(ban) = &session.ban {
        return Err(ban_refusal(ban));
    }
    if session.must_change_password {
        return Err(err(
            StatusCode::UNAUTHORIZED,
            "choose a new password: sign in again",
        ));
    }
    Ok(())
}

// ------------------------------------------------------------ the console

/// The console's routes for acting on an account or a game; merged into
/// [`crate::admin`]'s router behind its guard.
pub(crate) fn console_routes() -> Router<Admin> {
    Router::new()
        .route("/admin/accounts/{id}/ban", put(ban).delete(unban))
        .route("/admin/games/{id}/close", post(close_game))
}

/// An account's id from a path.
fn account_id(id: &str) -> Result<String, Refusal> {
    uuid::Uuid::parse_str(id)
        .map(|id| id.to_string())
        .map_err(|_| err(StatusCode::BAD_REQUEST, "not an account's id"))
}

fn audit(actor: &str, action: &str, account: &str) {
    tracing::info!(
        target: "baylee_gateway::audit",
        admin = %actor,
        action,
        account = %account,
        "admin console: an account acted on"
    );
}

/// What `PUT /admin/accounts/{id}/ban` takes.
/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BanOrder {
    /// @description Why, in the admin's words, which the player is shown:
    /// 1 to 500 characters after trimming, one line.
    /// @internal
    /// The admin's words, which the player is shown.
    reason: String,
    /// @description When the ban ends, an RFC 3339 moment in the future;
    /// absent or `null` for good.
    /// @openapi format: date-time
    /// @internal
    /// An RFC 3339 moment, or absent/`null` for good.
    #[serde(default)]
    until: Option<String>,
}

/// `PUT /admin/accounts/{id}/ban`.
/// @openapi
#[derive(Serialize)]
pub(crate) struct AccountBanned {
    /// @description The ban now in force.
    ban: BanBody,
}

/// A ban's reason or a game's, trimmed, or why not.
pub(crate) fn reason_of(text: &str, max: usize) -> Result<String, Refusal> {
    one_line("a reason", text, max)
}

/// The words `text` an administrator typed for players to read, trimmed, or why
/// they are none; `what` says what they are.
pub(crate) fn one_line(what: &str, text: &str, max: usize) -> Result<String, Refusal> {
    let refused = |why: String| Err(err_saying(StatusCode::BAD_REQUEST, why));
    let text = text.trim();
    if text.is_empty() {
        return refused(format!("{what} is needed"));
    }
    if text.chars().count() > max {
        return refused(format!("{what} is at most {max} characters"));
    }
    if !plain_line(text) {
        return refused(format!("{what} is one line of text"));
    }
    Ok(text.to_owned())
}

/// Whether players are shown `text` as one line and as it was written: nothing in
/// it breaks the line or turns its order, and it has none of the unseen signs from
/// U+200B to U+200F but the joiner between two pictures of one emoji.
pub(crate) fn plain_line(text: &str) -> bool {
    let mut picture = false;
    let mut signs = text.chars().peekable();
    while let Some(sign) = signs.next() {
        let fine = match sign {
            '\u{200D}' => picture && signs.peek().is_some_and(|next| pictures(*next)),
            '\u{200B}'..='\u{200F}' | '\u{2028}' | '\u{2029}' => false,
            _ => !sign.is_control() && !crate::is_bidi_control(sign),
        };
        if !fine {
            return false;
        }
        // The sign that asks for the coloured form belongs to the picture before it.
        picture = pictures(sign) || (picture && sign == '\u{FE0F}');
    }
    true
}

/// Whether `sign` is in the blocks that emoji are made of.
const fn pictures(sign: char) -> bool {
    matches!(sign, '\u{2190}'..='\u{2BFF}' | '\u{1F000}'..='\u{1FAFF}')
}

/// `until` as unix seconds, in the future, or why not.
fn until_of(until: Option<&str>, now: u64) -> Result<Option<u64>, Refusal> {
    let Some(until) = until.map(str::trim).filter(|u| !u.is_empty()) else {
        return Ok(None);
    };
    let at = OffsetDateTime::parse(until, &time::format_description::well_known::Rfc3339).map_err(
        |_| {
            err(
                StatusCode::BAD_REQUEST,
                "until is an RFC 3339 moment, 2026-10-20T18:00:00Z",
            )
        },
    )?;
    let secs = u64::try_from(at.unix_timestamp()).unwrap_or(0);
    if secs <= now {
        return Err(err(StatusCode::BAD_REQUEST, "until has already passed"));
    }
    Ok(Some(secs))
}

/// `PUT /admin/accounts/{id}/ban {"reason", "until"?}`: bans an account,
/// replacing any ban it had; `200 {"ban": {"reason", "until"}}`.
///
/// @route PUT /admin/accounts/{id}/ban
/// @scope admin
/// @summary Ban an account
/// @description Bans an account, registered or guest, for good or until a
/// moment, replacing any ban it had. It leaves every room and game, its
/// sockets close and its chair tickets are spent; a registered account's
/// sessions are signed out, and its admission from Baylee Central is
/// refused. A guest keeps its session, which is refused with the reason
/// while the ban holds.
/// @tag Admin
/// @security `adminToken`
/// @server <http://127.0.0.1:28767> "The admin listener (loopback only)"
/// @header-param X-Baylee-Admin: String required `pattern=^[\w.-]{1,64}$` "The acting admin's name, for the audit line and the ban's `by`; ignored when the bearer is a Central admin session, whose account acts"
/// @path-param id: String format=uuid "The account's id"
/// @body `$BanOrder`
/// @return 400: `$ErrorBody` "No valid `X-Baylee-Admin`, an id that is not a UUID, not a ban (an unknown field included), no reason or one over 500 characters or of two lines, or an `until` that is not RFC 3339 or has passed"
/// @return 401: `$ErrorBody` "The bearer token is neither `BAYLEE_ADMIN_TOKEN` nor a live Central admin session"
/// @return 403: `$ErrorBody` "A browser's request (`Origin`, `Sec-Fetch-Site` or `Sec-Fetch-Mode`) or a `Host` that is not this machine, refused before the token is read"
/// @return 404: `$ErrorBody` "No such account"
/// @return 413: "The body is over 16 KiB"
/// @return 429: `$ErrorBody` "Ten wrong tokens in five minutes, or 600 requests in a minute; the right token is refused too until the window passes"
/// @return-header 429 Retry-After: u64 "Seconds to wait: 300"
/// @return 503: `$ErrorBody` "The gateway's database is unavailable"
async fn ban(
    State(console): State<Admin>,
    axum::Extension(Actor(actor)): axum::Extension<Actor>,
    Path(id): Path<String>,
    body: Bytes,
) -> Result<Json<AccountBanned>, Refusal> {
    let id = account_id(&id)?;
    let order: BanOrder = serde_json::from_slice(&body).map_err(|_| {
        err(
            StatusCode::BAD_REQUEST,
            "send {\"reason\": \"…\", \"until\": \"2026-10-20T18:00:00Z\" or null}",
        )
    })?;
    let by = By::console(actor);
    let ban = ban_of(&order.reason, order.until.as_deref())?;
    let work = ban_account(&console.app, &id, ban, &by);
    let ban = written(&console.app, &by, &Said::to("account.ban", &id), work).await?;
    Ok(Json(AccountBanned { ban }))
}

/// A ban's reason and end, or why they are none.
pub(crate) fn ban_of(reason: &str, until: Option<&str>) -> Result<(String, Option<u64>), Refusal> {
    Ok((
        reason_of(reason, MAX_BAN_REASON)?,
        until_of(until, auth::now_secs())?,
    ))
}

/// Bans the account `id` as [`ban_of`] read it, by `by`: at the console and from
/// the client alike.
pub(crate) async fn ban_account(
    app: &Shared,
    id: &str,
    (reason, until): (String, Option<u64>),
    by: &By,
) -> Result<BanBody, Refusal> {
    let banned = store::ban(&app.db, id, &reason, until, &by.admin)
        .await
        .map_err(|e| db_down(&e))?;
    if banned == store::Banned::Nobody {
        return Err(err(StatusCode::NOT_FOUND, "no such account"));
    }
    // Its sockets close saying why, before anything else moves.
    app.sessions.end_account(id, crate::sessions::Ended::Banned);
    // Out of every room and game, its sockets closed and its chair tickets
    // spent, as a deleted account's are.
    crate::account::forget_accounts(app, &[id.to_owned()]);
    let until = until.map(iso_secs);
    tracing::info!(
        target: "baylee_gateway::audit",
        admin = %by.admin,
        door = by.door,
        action = "account.ban",
        account = %id,
        guest = banned == store::Banned::Guest,
        until = %until.as_deref().unwrap_or("never"),
        "an administrator banned an account"
    );
    Ok(BanBody { reason, until })
}

/// Lifts the ban on the account `id`, by `by`.
pub(crate) async fn lift_ban(app: &Shared, id: &str, by: &By) -> Result<(), Refusal> {
    if !store::unban(&app.db, id, &by.admin)
        .await
        .map_err(|e| db_down(&e))?
    {
        return Err(err(StatusCode::NOT_FOUND, "no banned account by that id"));
    }
    by.did("account.unban", id);
    Ok(())
}

/// `DELETE /admin/accounts/{id}/ban`: lifts a ban; `204`, `404` for an
/// account with none.
///
/// @route DELETE /admin/accounts/{id}/ban
/// @scope admin
/// @summary Lift an account's ban
/// @description Lifts the ban on an account; one whose end has passed
/// counts as none.
/// @tag Admin
/// @security `adminToken`
/// @server <http://127.0.0.1:28767> "The admin listener (loopback only)"
/// @header-param X-Baylee-Admin: String required `pattern=^[\w.-]{1,64}$` "The acting admin's name, for the audit line; ignored when the bearer is a Central admin session, whose account acts"
/// @path-param id: String format=uuid "The account's id"
/// @return 204: "Lifted"
/// @return 400: `$ErrorBody` "No valid `X-Baylee-Admin`, or an id that is not a UUID"
/// @return 401: `$ErrorBody` "The bearer token is neither `BAYLEE_ADMIN_TOKEN` nor a live Central admin session"
/// @return 403: `$ErrorBody` "A browser's request (`Origin`, `Sec-Fetch-Site` or `Sec-Fetch-Mode`) or a `Host` that is not this machine, refused before the token is read"
/// @return 404: `$ErrorBody` "No banned account by that id"
/// @return 429: `$ErrorBody` "Ten wrong tokens in five minutes, or 600 requests in a minute; the right token is refused too until the window passes"
/// @return-header 429 Retry-After: u64 "Seconds to wait: 300"
/// @return 503: `$ErrorBody` "The gateway's database is unavailable"
async fn unban(
    State(console): State<Admin>,
    axum::Extension(Actor(actor)): axum::Extension<Actor>,
    Path(id): Path<String>,
) -> Result<StatusCode, Refusal> {
    let id = account_id(&id)?;
    let by = By::console(actor);
    let work = lift_ban(&console.app, &id, &by);
    written(&console.app, &by, &Said::to("account.unban", &id), work).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// `DELETE /admin/accounts/{id}` (routed in [`crate::admin`], beside its
/// `GET`): deletes an account and everything
/// it owns, as `DELETE /account` does (`account::depart`); `204`, `404`
/// for none.
///
/// @route DELETE /admin/accounts/{id}
/// @scope admin
/// @operation-id `admin_delete_account`
/// @summary Delete an account
/// @description Deletes an account, registered or guest, and everything
/// it owns, exactly as the player's own `DELETE /account` does: its decks,
/// sessions and settings, the pictures nobody else claims, its chairs and
/// sockets.
/// @tag Admin
/// @security `adminToken`
/// @server <http://127.0.0.1:28767> "The admin listener (loopback only)"
/// @header-param X-Baylee-Admin: String required `pattern=^[\w.-]{1,64}$` "The acting admin's name, for the audit line; ignored when the bearer is a Central admin session, whose account acts"
/// @path-param id: String format=uuid "The account's id"
/// @return 204: "Deleted"
/// @return 400: `$ErrorBody` "No valid `X-Baylee-Admin`, or an id that is not a UUID"
/// @return 401: `$ErrorBody` "The bearer token is neither `BAYLEE_ADMIN_TOKEN` nor a live Central admin session"
/// @return 403: `$ErrorBody` "A browser's request (`Origin`, `Sec-Fetch-Site` or `Sec-Fetch-Mode`) or a `Host` that is not this machine, refused before the token is read"
/// @return 404: `$ErrorBody` "No such account"
/// @return 429: `$ErrorBody` "Ten wrong tokens in five minutes, or 600 requests in a minute; the right token is refused too until the window passes"
/// @return-header 429 Retry-After: u64 "Seconds to wait: 300"
/// @return 503: `$ErrorBody` "The gateway's database is unavailable"
pub(crate) async fn delete_account(
    State(console): State<Admin>,
    axum::Extension(Actor(actor)): axum::Extension<Actor>,
    Path(id): Path<String>,
) -> Result<StatusCode, Refusal> {
    let id = account_id(&id)?;
    let app = &console.app;
    let work = async {
        let gone = crate::account::depart(app, store::delete_account(&app.db, &id))
            .await
            .map_err(|e| db_down(&e))?;
        if gone.accounts.is_empty() {
            return Err(err(StatusCode::NOT_FOUND, "no such account"));
        }
        audit(&actor, "account.delete", &id);
        Ok(StatusCode::NO_CONTENT)
    };
    // Its line loses the account's id with everything else of the account's.
    let by = By::console(actor.clone());
    written(app, &by, &Said::to("account.delete", &id), work).await
}

/// What `POST /admin/games/{id}/close` takes.
/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CloseOrder {
    /// @description Why, in the admin's words, which the players are
    /// shown: 1 to 200 characters after trimming, one line.
    /// @internal
    /// The admin's words, which the players are shown.
    reason: String,
}

/// `POST /admin/games/{id}/close {"reason"}`: ends a running game through
/// its engine (`CloseGame`), or closes a waiting room or a draft; `202` once
/// that is done. `404` for no such table, `409` for one that is neither, or
/// that ended by its rules before the order came ([`close`]).
///
/// @route POST /admin/games/{id}/close
/// @scope admin
/// @summary End a running game or close a waiting table
/// @description Closes a table. A running game ends the way games end, through
/// its engine: every seat is told why, nobody wins or loses, and the record
/// ends there. A waiting room of the lobby and a draft are gone at once: nobody
/// can join or start them, and for two minutes the lobby's listing says why to
/// whoever sat there (`closed`). The matches a draft's players are in end with
/// it. A game that ended by its rules before the order came keeps its
/// result. An engine that has not ended it after two minutes, or a game with
/// no engine attached, is ended by the gateway itself.
/// @tag Admin
/// @security `adminToken`
/// @server <http://127.0.0.1:28767> "The admin listener (loopback only)"
/// @header-param X-Baylee-Admin: String required `pattern=^[\w.-]{1,64}$` "The acting admin's name, for the audit line; ignored when the bearer is a Central admin session, whose account acts"
/// @path-param id: String "The game's id, or the draft's"
/// @body `$CloseOrder`
/// @return 202: "The table was closed, or the game ended, by this order"
/// @return 400: `$ErrorBody` "No valid `X-Baylee-Admin`, not a reason to close (an unknown field included), or no reason, one over 200 characters or of two lines"
/// @return 401: `$ErrorBody` "The bearer token is neither `BAYLEE_ADMIN_TOKEN` nor a live Central admin session"
/// @return 403: `$ErrorBody` "A browser's request (`Origin`, `Sec-Fetch-Site` or `Sec-Fetch-Mode`) or a `Host` that is not this machine, refused before the token is read"
/// @return 404: `$ErrorBody` "No such table"
/// @return 409: `$ErrorBody` "The table is neither being played nor a waiting room, the game ended by its rules before the order came, or another order for it is on its way"
/// @return 413: "The body is over 16 KiB"
/// @return 429: `$ErrorBody` "Ten wrong tokens in five minutes, or 600 requests in a minute; the right token is refused too until the window passes"
/// @return-header 429 Retry-After: u64 "Seconds to wait: 300"
/// @return 503: `$ErrorBody` "The gateway's database is unavailable"
/// @return 504: `$ErrorBody` "The engine has the order and did not answer within seven seconds; the game ends as soon as it does, or after two minutes"
async fn close_game(
    State(console): State<Admin>,
    axum::Extension(Actor(actor)): axum::Extension<Actor>,
    Path(game_id): Path<String>,
    body: Bytes,
) -> Result<StatusCode, Refusal> {
    let order: CloseOrder = serde_json::from_slice(&body)
        .map_err(|_| err(StatusCode::BAD_REQUEST, "send {\"reason\": \"…\"}"))?;
    let reason = reason_of(&order.reason, MAX_CLOSE_REASON)?;
    let by = By::console(actor);
    let work = close(&console.app, &game_id, &reason, by.clone());
    written(&console.app, &by, &Said::to("game.close", &game_id), work).await?;
    Ok(StatusCode::ACCEPTED)
}

/// Who ends a game, and at which door of the administration.
#[derive(Clone)]
pub(crate) struct By {
    /// The account's id at Central, or the name the console's caller gave.
    pub(crate) admin: String,
    /// [`By::CONSOLE`] or [`By::CLIENT`].
    pub(crate) door: &'static str,
}

/// What an administrator closed, for the audit.
#[derive(Clone, Copy)]
enum Closed {
    /// A game that was being played.
    Game,
    /// A waiting room.
    Room,
    /// A draft.
    Draft,
}

impl By {
    /// The door on this machine.
    pub(crate) const CONSOLE: &str = "console";
    /// The game client.
    pub(crate) const CLIENT: &str = "client";

    /// Whoever ordered it at the console.
    pub(crate) const fn console(admin: String) -> Self {
        Self {
            admin,
            door: Self::CONSOLE,
        }
    }

    /// Says that they did `action` to `object`, by its id. What they typed is
    /// not said: it may name a person.
    pub(crate) fn did(&self, action: &str, object: &str) {
        tracing::info!(
            target: "baylee_gateway::audit",
            admin = %self.admin,
            action,
            object = %object,
            door = self.door,
            "an administrator's order"
        );
    }

    /// Says that they gave an order about the gateway itself and it was carried
    /// out: `action`, to what and with which value.
    pub(crate) fn gave(&self, action: &str, object: Option<&str>, value: Option<&str>) {
        tracing::info!(
            target: "baylee_gateway::audit",
            admin = %self.admin,
            action,
            object,
            value,
            door = self.door,
            "an administrator's order"
        );
    }

    /// Says that they closed `game`: once it is closed, and by their order.
    fn closed(&self, what: Closed, game: &str) {
        let action = match what {
            Closed::Game => "game.close",
            Closed::Room => "table.close",
            Closed::Draft => "draft.close",
        };
        tracing::info!(
            target: "baylee_gateway::audit",
            admin = %self.admin,
            action,
            game = %game,
            door = self.door,
            "an administrator closed a table"
        );
    }
}

/// Whether `game` is a ranked match two hosts run together.
pub(crate) fn two_hosts(game: &crate::lobby::LobbyGame) -> bool {
    game.ranked.is_some_and(|binding| binding.replica.is_some())
}

/// Whether `game` is a room of the lobby that still waits for its players, and
/// so may be closed. The other kinds that wait (a table of the lab, a ranked
/// match) wait for what they were made with, and are left to it.
pub(crate) fn waiting_room(game: &crate::lobby::LobbyGame) -> bool {
    game.state == crate::lobby::LobbyState::Waiting
        && crate::admin::TableKind::of(game) == crate::admin::TableKind::Room
}

/// What an order to close a table found there.
enum Found {
    /// A waiting room, which is gone now, and who sat in it.
    Room(Vec<String>),
    /// A game its engine was told to end, and will say what came of it.
    Told(tokio::sync::oneshot::Receiver<bool>),
    /// A game nothing runs, or not yet.
    Unrun,
}

/// Closes the table `game_id`, telling the people there `reason`, and answers
/// once it is known what came of it. Both doors of the administration close
/// tables here and nowhere else.
///
/// - A waiting room of the lobby is gone at once: nobody can join or start it.
///   The people in it are told through the lobby's listing
///   ([`crate::closing`]).
/// - A draft goes the same way, whether it waits or has begun, and the matches
///   its players are in end with it, each as a running game.
/// - A game being played ends through its engine.
///
/// What it finds is decided under the lobby's lock, which a start takes as
/// well. So a room that is started in the same moment is closed before the
/// start, which then finds none, or its game is ended right after; either way
/// the table is closed.
///
/// A game that ended by its rules before the order reached its engine keeps its
/// result: the engine passes over the order, and that is a `409`, not a game
/// somebody ended. An engine that has not ended the game after [`CLOSE_WAIT`]
/// is let go and the game marked over, as a lost engine's is. What came of an
/// order is written down also when whoever gave it no longer waits.
///
/// A ranked match ended here has no result: Central voids it, and nobody's
/// rating moves.
pub(crate) async fn close(
    app: &Shared,
    game_id: &str,
    reason: &str,
    by: By,
) -> Result<(), Refusal> {
    if let Some(matches) = app.drafts.close(game_id, reason, &app.closings) {
        by.closed(Closed::Draft, game_id);
        dissolved(app, game_id, &[]);
        for game in matches {
            let (app, reason, by) = (app.clone(), reason.to_owned(), by.clone());
            // One that is over by now has its result.
            tokio::spawn(async move { end(&app, &game, &reason, by).await });
        }
        return Ok(());
    }
    end(app, game_id, reason, by).await
}

/// Closes the room or ends the game `game_id`.
async fn end(app: &Shared, game_id: &str, reason: &str, by: By) -> Result<(), Refusal> {
    let found = {
        let mut lobby = app.lobby.lock();
        let game = lobby
            .games
            .get_mut(game_id)
            .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such table"))?;
        if waiting_room(game) {
            let seated = told(app, game, reason);
            lobby.games.remove(game_id);
            Found::Room(seated)
        } else if let Some(word) = order(game, reason)? {
            Found::Told(word)
        } else {
            // No engine to say why.
            told(app, game, reason);
            Found::Unrun
        }
    };
    match found {
        Found::Room(seated) => {
            by.closed(Closed::Room, game_id);
            dissolved(app, game_id, &seated);
            Ok(())
        }
        Found::Unrun => {
            crate::engine::end_game(app, game_id);
            by.closed(Closed::Game, game_id);
            Ok(())
        }
        Found::Told(word) => settled(app, game_id, word, by).await,
    }
}

/// Whose table `game` is: who sits there, who answers for a seat bridge there,
/// and its host. Each once.
pub(crate) fn people(game: &crate::lobby::LobbyGame) -> Vec<String> {
    let bridged = |seat: &crate::lobby::LobbySeat| seat.delegate.as_ref().map(|d| d.by.clone());
    let mut people: Vec<String> = game
        .seats
        .iter()
        .flat_map(|seat| [seat.account_id.clone(), bridged(seat)])
        .flatten()
        .chain(game.host.clone())
        .collect();
    people.sort_unstable();
    people.dedup();
    people
}

/// Notes for the [`people`] of `game` that it was closed and why, and says who
/// they are.
fn told(app: &Shared, game: &crate::lobby::LobbyGame, reason: &str) -> Vec<String> {
    let seated = people(game);
    let table = crate::closing::ClosedTable {
        id: game.id.clone(),
        name: game.name.clone(),
        reason: reason.to_owned(),
    };
    app.closings.note(table, seated.clone());
    seated
}

/// What else goes with a room or a draft that is gone: the invites to it, the
/// chair tickets of who sat there and the hosted models in its chairs. Then
/// every list is told.
fn dissolved(app: &Shared, id: &str, seated: &[String]) {
    let tell = app.social.invites.lock().close_started(id);
    app.social.tell(tell);
    for account in seated {
        crate::chair::revoke(app, id, account);
    }
    crate::seathost::stop_unseated(app);
    app.lobby_moved();
}

/// Tells the engine of the running `game` to end it. `None` if it has none to
/// tell.
fn order(
    game: &mut crate::lobby::LobbyGame,
    reason: &str,
) -> Result<Option<tokio::sync::oneshot::Receiver<bool>>, Refusal> {
    if game.state != crate::lobby::LobbyState::Playing {
        return Err(err(StatusCode::CONFLICT, "that table is not being played"));
    }
    // Its two hosts agree on every step, so neither can end it alone: the
    // other would only take the match over.
    if two_hosts(game) {
        return Err(err(
            StatusCode::CONFLICT,
            "that match runs on two hosts and only Baylee Central can end it",
        ));
    }
    if game.ending.ordered.is_some() {
        return Err(err(
            StatusCode::CONFLICT,
            "that game is being ended already",
        ));
    }
    let (tell, word) = tokio::sync::oneshot::channel();
    game.ending.ordered = Some(tell);
    let order = baylee_protocol::v1::Envelope {
        msg: Some(baylee_protocol::v1::envelope::Msg::CloseGame(
            baylee_protocol::v1::CloseGame {
                game_id: game.id.clone(),
                reason: reason.to_owned(),
            },
        )),
    };
    let link = game.engine.as_ref();
    Ok(link
        .is_some_and(|link| link.send(order).is_ok())
        .then_some(word))
}

/// Waits for `word` of what came of an order to end `game_id`.
async fn settled(
    app: &Shared,
    game_id: &str,
    word: tokio::sync::oneshot::Receiver<bool>,
    by: By,
) -> Result<(), Refusal> {
    let (app, game_id) = (app.clone(), game_id.to_owned());
    let settled = tokio::spawn(async move {
        let ended = came_of(word, |last| give_up(&app, &game_id, last)).await;
        if ended {
            by.closed(Closed::Game, &game_id);
        }
        ended
    });
    match tokio::time::timeout(CLOSE_ANSWER, settled).await {
        Ok(Ok(true)) => Ok(()),
        Ok(Ok(false)) => Err(err(
            StatusCode::CONFLICT,
            "that game had just ended by its rules, and its result stands",
        )),
        Ok(Err(_)) | Err(_) => Err(err(
            StatusCode::GATEWAY_TIMEOUT,
            "its engine has the order and has not answered yet",
        )),
    }
}

/// Whether the order whose engine answers with `word` ended its game.
///
/// `give_up` is asked when the engine took longer than [`CLOSE_WAIT`], and for
/// the last time after as long again: whether the game was ended without it. A
/// word that never comes because the engine is gone leaves a game that ended
/// without a result, as ordered.
async fn came_of(
    mut word: tokio::sync::oneshot::Receiver<bool>,
    give_up: impl Fn(bool) -> bool,
) -> bool {
    for last in [false, true] {
        if let Ok(said) = tokio::time::timeout(CLOSE_WAIT, &mut word).await {
            return said.unwrap_or(true);
        }
        if give_up(last) {
            return true;
        }
    }
    // Its end came in between.
    word.await.unwrap_or(true)
}

/// Ends a game whose engine did not, and says whether it did: unless this is
/// the `last` time, not one whose record is here to its last piece, for the
/// engine's `GameEnded` comes next on that link.
fn give_up(app: &Shared, game_id: &str, last: bool) -> bool {
    let hung = app.lobby.lock().games.get_mut(game_id).is_some_and(|game| {
        (last || !game.ending.recorded) && game.ending.ordered.take().is_some()
    });
    if hung {
        tracing::warn!(game_id, "the engine did not end its game; ended here");
        crate::engine::end_game(app, game_id);
    }
    hung
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reason_is_one_line_of_bounded_text() {
        assert_eq!(reason_of("  spam  ", 10).ok().unwrap(), "spam");
        assert!(reason_of("   ", 10).is_err());
        assert!(reason_of(&"x".repeat(11), 10).is_err());
        assert!(reason_of(&"ü".repeat(10), 10).is_ok());
        assert!(reason_of("two\nlines", 100).is_err());
        assert!(reason_of("a \u{202e}reversed\u{202c} one", 100).is_err());
    }

    #[test]
    fn a_line_holds_nothing_unseen_but_the_joiner_of_an_emoji() {
        for fine in [
            "Grüße, 祝, שלום",
            "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467} family",
            "\u{2764}\u{FE0F}\u{200D}\u{1F525} on fire",
            "\u{1F469}\u{1F3FD}\u{200D}\u{2695}\u{FE0F} a doctor",
        ] {
            assert!(plain_line(fine), "{fine}");
        }
        for hidden in '\u{200B}'..='\u{200F}' {
            assert!(!plain_line(&format!("a{hidden}b")), "{hidden:?}");
            assert!(!plain_line(&format!("\u{1F468}{hidden}b")), "{hidden:?}");
        }
        for broken in [
            "two\u{2028}lines",
            "two\u{2029}parts",
            "\u{200D}\u{1F468}",
            "\u{1F468}\u{200D}",
            "\u{1F468}\u{200D}\u{200D}\u{1F469}",
            "a\u{FE0F}\u{200D}\u{1F469}",
            "a\tb",
        ] {
            assert!(!plain_line(broken), "{broken:?}");
        }
    }

    /// Whoever answers for a seat bridge has a stake in the table without a
    /// chair of their own.
    #[test]
    fn the_owner_of_a_seat_bridge_is_among_a_tables_people() {
        use crate::lobby::{Delegate, LobbyGame, LobbySeat};
        let mut game = LobbyGame::blank("waiting".into(), 0);
        game.host = Some("ava".into());
        game.seats = (0..4).map(LobbySeat::open).collect();
        game.seats[0].account_id = Some("ava".into());
        game.seats[1].account_id = Some("bruno".into());
        game.seats[2].delegate = Some(Delegate {
            mcp: false,
            by: "clio".into(),
            name: "LLM-bot".into(),
            ready: true,
            reported: false,
        });
        assert_eq!(people(&game), ["ava", "bruno", "clio"]);
    }

    #[test]
    fn an_end_is_a_moment_still_to_come() {
        let now = 1_790_000_000;
        assert_eq!(until_of(None, now).ok(), Some(None));
        assert_eq!(until_of(Some(""), now).ok(), Some(None));
        assert_eq!(
            until_of(Some("2026-09-21T14:13:21Z"), now).ok(),
            Some(Some(now + 1))
        );
        assert!(until_of(Some("2026-09-21T14:13:20Z"), now).is_err());
        assert!(until_of(Some("tomorrow"), now).is_err());
    }

    /// A game that ended by its rules just before the order came keeps its
    /// result however long its record takes to arrive.
    #[tokio::test(start_paused = true)]
    async fn a_result_that_comes_late_is_waited_for() {
        use std::time::Duration;
        let after = |late: Duration, said: Option<bool>| {
            let (tell, word) = tokio::sync::oneshot::channel();
            tokio::spawn(async move {
                tokio::time::sleep(late).await;
                match said {
                    Some(said) => drop(tell.send(said)),
                    None => drop(tell),
                }
            });
            word
        };
        let never = |_| panic!("it answers in time");
        for late in [Duration::ZERO, Duration::from_secs(11), CLOSE_WAIT / 2] {
            assert!(!came_of(after(late, Some(false)), never).await, "{late:?}");
            assert!(came_of(after(late, Some(true)), never).await, "{late:?}");
        }
        assert!(
            came_of(after(Duration::ZERO, None), never).await,
            "the engine is gone, and the game with it"
        );
        // The last of the record is here, so the end is on its way.
        let late = CLOSE_WAIT * 3 / 2;
        assert!(!came_of(after(late, Some(false)), |last| last).await);
        // An engine that hangs keeps nobody waiting for ever.
        for (behind_its_record, waited) in [(false, CLOSE_WAIT), (true, CLOSE_WAIT * 2)] {
            let begun = tokio::time::Instant::now();
            let word = after(CLOSE_WAIT * 5, Some(false));
            assert!(came_of(word, |last| last || !behind_its_record).await);
            assert_eq!(begun.elapsed(), waited);
        }
    }

    #[test]
    fn a_ban_reads_as_one_sentence_and_its_parts() {
        let ban = store::Ban {
            reason: "cheating".into(),
            until: Some(1_790_000_000),
            at: 1,
            by: "vesper".into(),
        };
        let (status, Json(body)) = ban_refusal(&ban);
        assert_eq!(status, StatusCode::FORBIDDEN);
        let json = serde_json::to_value(&body).unwrap();
        assert_eq!(
            json["error"],
            "This account is banned until 2026-09-21T14:13:20Z. Reason: cheating"
        );
        assert_eq!(json["ban"]["reason"], "cheating");
        assert_eq!(json["ban"]["until"], "2026-09-21T14:13:20Z");
        let forever = store::Ban { until: None, ..ban };
        let (_, Json(body)) = ban_refusal(&forever);
        let json = serde_json::to_value(&body).unwrap();
        assert_eq!(json["error"], "This account is banned. Reason: cheating");
        assert!(json["ban"]["until"].is_null());
    }
}
