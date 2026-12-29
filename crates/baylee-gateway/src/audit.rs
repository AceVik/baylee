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
    let order = Begun {
        admin: &by.admin,
        door: by.door,
        action: said.action,
        object: said.object.as_deref(),
        value: said.value.as_deref(),
    };
    let line = match audit::begin(&state.db, &order).await {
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
    let answer = work.await;
    let done = match &answer {
        Ok(_) => Some(true),
        // An engine that has the order and has not answered yet. The line is
        // looked at all the same: its account may be gone.
        Err((StatusCode::GATEWAY_TIMEOUT, _)) => None,
        Err(_) => Some(false),
    };
    if let Some(line) = line
        && let Err(why) = audit::end(&state.db, line, done).await
    {
        tracing::warn!(target: LOG, "how an administrator's order ended could not be written: {why}");
    }
    answer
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
