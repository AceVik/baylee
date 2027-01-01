//! What becomes of an administrator's order in the store's audit
//! (`baylee_db::manage::audit`), whichever door it came through: the game client
//! (`manage/orders.rs`) or the console on this machine ([`crate::admin`]).
//!
//! A line says who, what, to what and with which value, before the order is
//! carried out and afterwards how it ended. It holds ids and the names of
//! things, never what was typed: a reason, a text or a key may name a person or
//! open a door.
//!
//! Nothing is ordered from the client that cannot be written down. The console
//! is the operator's own hand on the machine, and what it is needed for most is
//! a gateway in trouble: there an order whose line cannot be written goes ahead,
//! and the log says so.

use axum::http::StatusCode;
use baylee_db::manage::audit::{self, Begun};
use sea_orm::{DatabaseTransaction, DbErr};

use crate::Shared;
use crate::admin::{Refusal, db_failed};
use crate::moderation::By;

/// Where this module's own trouble is logged. Its path is that of the lines which
/// name whom an order was about, and those are for the operator's eyes alone.
const LOG: &str = "baylee_gateway::orders";
/// The longest name or value a line takes.
const LONGEST: usize = 140;

/// What a line says of an order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Said {
    /// What, `limit.set`.
    pub(crate) action: &'static str,
    /// To what: an id or a name. An account's id stands alone in here or in
    /// [`Said::value`]: only so it can leave with the account.
    pub(crate) object: Option<String>,
    /// The value it gives it.
    pub(crate) value: Option<String>,
}

impl Said {
    /// `action`, about nothing in particular.
    pub(crate) const fn of(action: &'static str) -> Self {
        Self {
            action,
            object: None,
            value: None,
        }
    }

    /// `action` to `object`.
    pub(crate) fn to(action: &'static str, object: &(impl ToString + ?Sized)) -> Self {
        Self {
            object: said(object),
            ..Self::of(action)
        }
    }

    /// With this value.
    pub(crate) fn with(self, value: &(impl ToString + ?Sized)) -> Self {
        Self {
            value: said(value),
            ..self
        }
    }
}

/// `what` as a line takes it: not empty and not too long.
fn said(what: &(impl ToString + ?Sized)) -> Option<String> {
    let mut said = what.to_string();
    if let Some((end, _)) = said.char_indices().nth(LONGEST) {
        said.truncate(end);
    }
    (!said.is_empty()).then_some(said)
}

/// Writes `said` into the audit, lets `work` carry it out for `by` and writes how
/// that ended. A line that says neither is of an order that was interrupted, or
/// whose end nobody has told yet.
///
/// # Errors
///
/// What `work` answers; for an order from the client also `503` when its line
/// cannot be written, and then nothing was done.
pub(crate) async fn written<T>(
    state: &Shared,
    by: &By,
    said: &Said,
    work: impl Future<Output = Result<T, Refusal>>,
) -> Result<T, Refusal> {
    let work = Box::pin(work);
    recorded(state, by, said, async move |_| work.await).await
}

/// A durable request. A database change commits its result in the very
/// transaction that makes the change. For an engine or another process we
/// keep the request pending until the answer comes back.
pub(crate) struct Receipt(Option<uuid::Uuid>);

impl Receipt {
    pub(crate) async fn commit(
        &mut self,
        tx: DatabaseTransaction,
        became: String,
    ) -> Result<(), DbErr> {
        if let Some(line) = self.0 {
            audit::end_seen(&tx, line, Some(true), Some(became)).await?;
        }
        tx.commit().await?;
        self.0 = None;
        Ok(())
    }
}

pub(crate) async fn recorded<T>(
    state: &Shared,
    by: &By,
    said: &Said,
    work: impl AsyncFnOnce(&mut Receipt) -> Result<T, Refusal>,
) -> Result<T, Refusal> {
    let order = Begun {
        admin: &by.admin,
        door: by.door,
        action: said.action,
        object: said.object.as_deref(),
        value: said.value.as_deref(),
    };
    let was = observed(state, said, "requested").await;
    let line = match audit::begin_seen(&state.db, &order, was).await {
        Ok(line) => Some(line),
        Err(why) if by.door == By::CONSOLE => {
            tracing::warn!(
                target: LOG,
                action = said.action,
                "an order from the console could not be written into the audit: {why}"
            );
            None
        }
        Err(why) => return Err(db_failed(&why)),
    };
    let mut receipt = Receipt(line);
    let answer = work(&mut receipt).await;
    let done = match &answer {
        Ok(_) => Some(true),
        // An engine that has the order and has not answered yet. The line is
        // looked at all the same: its account may be gone.
        Err((StatusCode::GATEWAY_TIMEOUT, _)) => None,
        Err(_) => Some(false),
    };
    if let Some(line) = receipt.0
        && let Err(why) = audit::end_seen(
            &state.db,
            line,
            done,
            observed(
                state,
                said,
                match done {
                    Some(true) => "accepted",
                    Some(false) => "refused",
                    None => "pending",
                },
            )
            .await,
        )
        .await
    {
        tracing::warn!(target: LOG, "how an administrator's order ended could not be written: {why}");
    }
    answer
}

/// Snapshot only public state. For requests handed to another process the
/// observable change is whether it accepted the request.
async fn observed(state: &Shared, order: &Said, outcome: &str) -> Option<String> {
    use crate::settings::{Limit, Switch};
    let key = order.object.as_deref().unwrap_or_default();
    let switch = |on| {
        if on {
            "on".to_owned()
        } else {
            "off".to_owned()
        }
    };
    let value = match order.action {
        "limit.set" => state
            .settings
            .limit(Limit::of(key)?)
            .is
            .map_or_else(|| "unlimited".into(), |v| v.to_string()),
        "switch.set" if key == "updates" => crate::parts::update(state).map_or_else(
            || "unavailable".into(),
            |u| crate::manage::updates::mode_word(u.mode).into(),
        ),
        "switch.set" => switch(state.settings.on(Switch::of(key)?)),
        "auth_mode.set" => state.auth_mode().as_str().to_owned(),
        "central.link" | "central.unlink" => switch(state.connected()),
        "terms.publish" if outcome == "accepted" => key.to_owned(),
        "terms.publish" => state
            .terms
            .current()
            .map_or_else(|| "absent".into(), |t| t.version.clone()),
        "maintenance.begin" | "maintenance.end" | "maintenance.plan" | "maintenance.drop" => {
            state.maintenance.planned().map_or_else(
                || "off".into(),
                |p| {
                    format!(
                        "{} to {} end_games={}",
                        p.begins.unix_timestamp(),
                        p.ends.unix_timestamp(),
                        p.end_games
                    )
                },
            )
        }
        "log.level" => state.log.raised().map_or_else(
            || "normal".into(),
            |r| format!("{} until {}", r.part.key(), r.until.unix_timestamp()),
        ),
        "game.close" | "table.remove" => {
            let lobby = state.lobby.lock();
            lobby.games.get(key).map_or_else(
                || "absent".into(),
                |g| {
                    if order.action == "table.remove" {
                        switch(
                            g.seats
                                .iter()
                                .any(|s| s.account_id.is_some() && s.account_id == order.value),
                        )
                    } else {
                        format!("{:?}", g.state)
                    }
                },
            )
        }
        "ai.enable" | "ai.disable" => {
            let (host, id) = key.split_once('/')?;
            let agents = state.seathosts.lock();
            switch(
                agents
                    .hosts
                    .get(host)?
                    .profiles
                    .iter()
                    .find(|p| p.id == id)?
                    .enabled,
            )
        }
        "account.ban"
        | "account.unban"
        | "account.delete"
        | "card.block"
        | "card.unblock"
        | "announcement.make"
        | "announcement.end"
        | "llm.access.policy"
        | "llm.access.allow"
        | "llm.access.disallow" => audit::observed(&state.db, order.action, key)
            .await
            .ok()
            .flatten()?,
        _ => outcome.to_owned(),
    };
    said(&value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_takes_no_empty_name_and_no_longer_one_than_the_table() {
        assert_eq!(Said::to("card.block", "").object, None);
        let long = Said::of("terms.publish").with(&"ß".repeat(200));
        assert_eq!(long.value.map(|value| value.chars().count()), Some(140));
    }
}
