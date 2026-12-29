//! What every order of an administrator goes through, whatever it is about
//! ([`carried`]), in this order:
//!
//! 1. the operator's cap (`BAYLEE_ADMIN_ORDERS`, [`Cap`]): an order it leaves
//!    out is refused before anything is counted or spent;
//! 2. ten orders a minute of one session, ending and following games among
//!    them;
//! 3. the token Baylee Central signed for this very order. Central looks at the
//!    account, its session and its right when it signs, and for an order that
//!    changes which programs run here also at how long ago the password was
//!    entered. The token names this session, the order, the one thing it is
//!    about and the value it gives it, is good for [`super::FRESH_SECS`] seconds
//!    and once;
//! 4. a line in the audit (`baylee_db::manage::audit`), and no order without
//!    one. How it ended is written behind it.
//!
//! An order is one word of `OrderClaim`, a closed list. A limit, a switch, a
//! part or a task in it is a name: whoever carries the order out looks it up in
//! a closed list of this gateway's own and refuses the rest. Nothing here
//! executes a text.

use axum::body::Bytes;
use axum::http::StatusCode;
use baylee_db::manage::audit::{self, Begun};
use central_crypto::jwt::OrderClaim;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use super::{FRESH_SECS, secret};
use crate::admin::{Refusal, db_failed};
use crate::central::Administrator;
use crate::moderation::By;
use crate::{Shared, auth, err};

/// How much the operator lets be ordered from the game client
/// (`BAYLEE_ADMIN_ORDERS`). Following a game is no order and has a switch of
/// its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Cap {
    /// Nothing: the pages are read.
    Off,
    /// What is about play and people: a ban, a card's block, an announcement, a
    /// line to a table, taking somebody out of a waiting one, ending a game.
    Play,
    /// Also what is about the gateway itself: maintenance, limits, switches,
    /// its log, upkeep, updates, restarts and backups.
    All,
}

impl Cap {
    /// From `BAYLEE_ADMIN_ORDERS`. Unset it is `all` where a supervisor looks
    /// after this gateway's programs and `play` where its operator does.
    ///
    /// # Errors
    /// A sentence for the operator when it says anything else; the gateway does
    /// not start.
    pub(super) fn from_env(said: Option<&str>, supervised: bool) -> Result<Self, String> {
        match said.map(str::trim) {
            None | Some("") if supervised => Ok(Self::All),
            None | Some("" | "play") => Ok(Self::Play),
            Some("all") => Ok(Self::All),
            Some("off") => Ok(Self::Off),
            Some(other) => Err(format!(
                "BAYLEE_ADMIN_ORDERS: {other:?} is neither unset, \"all\", \"play\" nor \"off\""
            )),
        }
    }

    /// Whether games may be ended here.
    pub(super) fn ends_games(self) -> bool {
        self != Self::Off
    }

    /// Whether `order` may be given here.
    fn takes(self, order: &OrderClaim) -> bool {
        match self {
            Self::Off => false,
            Self::Play => about_play(order),
            Self::All => true,
        }
    }
}

/// Whether `order` is about play and people rather than the gateway itself. A
/// new word is asked here where it belongs.
pub(super) const fn about_play(order: &OrderClaim) -> bool {
    match order {
        OrderClaim::Ban { .. }
        | OrderClaim::LiftBan { .. }
        | OrderClaim::BlockCard { .. }
        | OrderClaim::LiftBlock { .. }
        | OrderClaim::Announce {}
        | OrderClaim::EndAnnouncement { .. }
        | OrderClaim::Say { .. }
        | OrderClaim::Remove { .. } => true,
        OrderClaim::BeginMaintenance { .. }
        | OrderClaim::EndMaintenance {}
        | OrderClaim::SetLimit { .. }
        | OrderClaim::SetSwitch { .. }
        | OrderClaim::SetThreshold { .. }
        | OrderClaim::RaiseLog { .. }
        | OrderClaim::Upkeep { .. }
        | OrderClaim::SetProfile { .. }
        | OrderClaim::LookForUpdate {}
        | OrderClaim::InstallUpdate { .. }
        | OrderClaim::AgreeToUpdate { .. }
        | OrderClaim::HoldUpdate { .. }
        | OrderClaim::GoBack { .. }
        | OrderClaim::RestartPart { .. }
        | OrderClaim::StartBackup {} => false,
    }
}

/// What the audit says of an order.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Said {
    /// What, `limit.set`.
    pub(super) action: &'static str,
    /// To what: an id or a name.
    pub(super) object: Option<String>,
    /// The value it gives it.
    pub(super) value: Option<String>,
}

impl Said {
    const fn of(action: &'static str) -> Self {
        Self {
            action,
            object: None,
            value: None,
        }
    }

    /// `action` to `object`.
    pub(super) fn to(action: &'static str, object: &(impl ToString + ?Sized)) -> Self {
        Self {
            object: Some(object.to_string()),
            ..Self::of(action)
        }
    }

    fn with(self, value: &(impl ToString + ?Sized)) -> Self {
        Self {
            value: Some(value.to_string()),
            ..self
        }
    }
}

/// What the audit says of `order`: its word, what it is about and the value,
/// and never what was typed beside it.
fn said(order: &OrderClaim) -> Said {
    let id = |bytes: &[u8; 16]| uuid::Uuid::from_bytes(*bytes);
    match order {
        OrderClaim::Ban { account } => Said::to("account.ban", &id(account)),
        OrderClaim::LiftBan { account } => Said::to("account.unban", &id(account)),
        OrderClaim::BlockCard { card } => Said::to("card.block", card),
        OrderClaim::LiftBlock { block } => Said::to("card.unblock", &id(block)),
        OrderClaim::Announce {} => Said::of("announcement.make"),
        OrderClaim::EndAnnouncement { announcement } => {
            Said::to("announcement.end", &id(announcement))
        }
        OrderClaim::Say { game } => Said::to("table.say", &id(game)),
        OrderClaim::Remove { game, account } => {
            Said::to("table.remove", &id(game)).with(&id(account))
        }
        OrderClaim::BeginMaintenance {
            starts_in,
            minutes,
            end_games,
        } => Said::of("maintenance.begin").with(&format_args!(
            "in {starts_in} min, for {minutes} min, games {}",
            if *end_games { "end" } else { "are kept" }
        )),
        OrderClaim::EndMaintenance {} => Said::of("maintenance.end"),
        OrderClaim::SetLimit { limit, to } => Said::to("limit.set", limit.as_str()).with(to),
        OrderClaim::SetSwitch { switch, to } => {
            Said::to("switch.set", switch.as_str()).with(to.as_str())
        }
        OrderClaim::SetThreshold { threshold, to } => {
            Said::to("threshold.set", threshold.as_str()).with(to)
        }
        OrderClaim::RaiseLog { part, minutes } => {
            Said::to("log.level", part.as_str()).with(&format_args!("debug for {minutes} min"))
        }
        OrderClaim::Upkeep { task } => Said::to("db.upkeep", task.as_str()),
        OrderClaim::SetProfile {
            host,
            profile,
            enabled,
        } => Said::to(
            if *enabled { "ai.enable" } else { "ai.disable" },
            &format_args!("{}/{}", host.as_str(), profile.as_str()),
        ),
        OrderClaim::LookForUpdate {} => Said::of("update.look"),
        OrderClaim::InstallUpdate { version } => Said::to("update.install", version.as_str()),
        OrderClaim::AgreeToUpdate { version } => Said::to("update.agree", version.as_str()),
        OrderClaim::HoldUpdate { version } => Said::to("update.hold", version.as_str()),
        OrderClaim::GoBack { version } => Said::to("update.back", version.as_str()),
        OrderClaim::RestartPart { part } => Said::to("part.restart", part.as_str()),
        OrderClaim::StartBackup {} => Said::of("backup.start"),
    }
}

/// An order that is about the thing in its address and says no more.
/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Just {
    /// @description A token Baylee Central signed for exactly this order from
    /// this session within the last 30 seconds, not used before.
    /// @openapi type: string
    #[serde(deserialize_with = "secret")]
    pub(super) token: Zeroizing<String>,
}

/// Reads an order; `shape` says what it should have been.
pub(super) fn read<T: DeserializeOwned>(body: &Bytes, shape: &'static str) -> Result<T, Refusal> {
    serde_json::from_slice(body).map_err(|_| err(StatusCode::BAD_REQUEST, shape))
}

/// That this operator does not let it be ordered from here.
pub(super) fn capped() -> Refusal {
    err(
        StatusCode::CONFLICT,
        "this server's operator does not let that be ordered from here",
    )
}

/// Counts one order of `admin`, or refuses the eleventh in a minute.
pub(super) fn counted(state: &Shared, admin: &Administrator) -> Result<(), Refusal> {
    if state.manage.acts.allow(&auth::hex_lower(admin.live.key())) {
        Ok(())
    } else {
        Err(err(StatusCode::TOO_MANY_REQUESTS, "too many attempts"))
    }
}

/// Lets `work` carry `order` out for `admin`, once everything the module's
/// documentation lists holds, and answers with what came of it. Until then
/// `work` has done nothing: it is a future nobody polled.
pub(super) async fn carried<T>(
    state: &Shared,
    admin: &Administrator,
    token: &str,
    order: &OrderClaim,
    work: impl Future<Output = Result<T, Refusal>>,
) -> Result<T, Refusal> {
    if !state.manage.orders.takes(order) {
        return Err(capped());
    }
    counted(state, admin)?;
    match crate::central::orders(state, &admin.live, token, FRESH_SECS, order).await {
        Ok(Some(_)) => {}
        Ok(None) | Err(StatusCode::UNAUTHORIZED) => {
            return Err(err(
                StatusCode::FORBIDDEN,
                "Baylee Central did not confirm your right to order this just now",
            ));
        }
        Err(status) => return Err(err(status, "Baylee Central's keys are not here yet")),
    }
    let said = said(order);
    let answer = written(state, admin, &said, work).await?;
    // The orders about play say it themselves, the console's among them.
    if !about_play(order) {
        by(admin).gave(said.action, said.object.as_deref(), said.value.as_deref());
    }
    Ok(answer)
}

/// Writes `said` into the audit, lets `work` carry it out and writes how that
/// ended. A line that says neither is of an order that was interrupted, or
/// whose end nobody has told yet.
pub(super) async fn written<T>(
    state: &Shared,
    admin: &Administrator,
    said: &Said,
    work: impl Future<Output = Result<T, Refusal>>,
) -> Result<T, Refusal> {
    let by = by(admin);
    let order = Begun {
        admin: &by.admin,
        door: by.door,
        action: said.action,
        object: said.object.as_deref(),
        value: said.value.as_deref(),
    };
    let line = audit::begin(&state.db, &order)
        .await
        .map_err(|e| db_failed(&e))?;
    let answer = work.await;
    let done = match &answer {
        Ok(_) => true,
        // An engine that has the order and has not answered yet.
        Err((StatusCode::GATEWAY_TIMEOUT, _)) => return answer,
        Err(_) => false,
    };
    if let Err(why) = audit::end(&state.db, line, done).await {
        tracing::warn!("how an administrator's order ended could not be written: {why}");
    }
    answer
}

/// Who orders, for the store and the audit.
pub(super) fn by(admin: &Administrator) -> By {
    By {
        admin: admin.central.clone(),
        door: "client",
    }
}

/// The id in an address, or that there is no such `what`.
pub(super) fn id_of(text: &str, what: &'static str) -> Result<uuid::Uuid, Refusal> {
    uuid::Uuid::parse_str(text).map_err(|_| err(StatusCode::NOT_FOUND, what))
}

#[cfg(test)]
mod tests {
    use super::*;
    use central_crypto::jwt::OrderName;

    #[test]
    fn an_operator_says_how_much_is_ordered_from_the_client() {
        for unset in [None, Some(""), Some("  ")] {
            assert_eq!(Cap::from_env(unset, true), Ok(Cap::All), "{unset:?}");
            assert_eq!(Cap::from_env(unset, false), Ok(Cap::Play), "{unset:?}");
        }
        for (said, cap) in [("all", Cap::All), (" play ", Cap::Play), ("off", Cap::Off)] {
            for supervised in [false, true] {
                assert_eq!(Cap::from_env(Some(said), supervised), Ok(cap), "{said}");
            }
        }
        for typo in ["on", "ALL", "none", "0", "all,play"] {
            assert!(Cap::from_env(Some(typo), true).is_err(), "{typo}");
        }
    }

    #[test]
    fn the_cap_parts_play_from_the_gateway_itself() {
        let name = |name: &str| OrderName::new(name).expect("a name");
        let id = [7; 16];
        let play = [
            OrderClaim::Ban { account: id },
            OrderClaim::Say { game: id },
            OrderClaim::Announce {},
        ];
        let own = [
            OrderClaim::EndMaintenance {},
            OrderClaim::SetSwitch {
                switch: name("updates"),
                to: name("off"),
            },
            OrderClaim::RestartPart {
                part: name("agent"),
            },
        ];
        let taken = |order| [Cap::Off, Cap::Play, Cap::All].map(|cap| cap.takes(order));
        for order in &play {
            assert_eq!(taken(order), [false, true, true], "{}", said(order).action);
        }
        for order in &own {
            assert_eq!(taken(order), [false, false, true], "{}", said(order).action);
        }
        assert!(Cap::Play.ends_games() && !Cap::Off.ends_games());
    }

    #[test]
    fn the_audit_names_the_thing_and_the_value() {
        let name = |name: &str| OrderName::new(name).expect("a name");
        let limit = said(&OrderClaim::SetLimit {
            limit: name("tables_a_player"),
            to: 4,
        });
        assert_eq!(limit, Said::to("limit.set", "tables_a_player").with(&4));
        let profile = said(&OrderClaim::SetProfile {
            host: name("home"),
            profile: name("gemma"),
            enabled: false,
        });
        assert_eq!(profile, Said::to("ai.disable", "home/gemma"));
        let maintenance = said(&OrderClaim::BeginMaintenance {
            starts_in: 10,
            minutes: 45,
            end_games: false,
        });
        assert_eq!(
            maintenance.value.as_deref(),
            Some("in 10 min, for 45 min, games are kept")
        );
        // The longest there are fit the table (`char_length … 140`).
        let long = "x".repeat(64);
        let widest = said(&OrderClaim::SetProfile {
            host: name(&long),
            profile: name(&long),
            enabled: true,
        });
        assert!(widest.object.expect("an object").len() <= 140);
    }
}
