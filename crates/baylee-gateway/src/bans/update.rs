//! The daily reading of the council's page.
//!
//! Once a day, at a minute chosen by chance and kept in the store, so many
//! gateways do not ask at once and a restart does not ask again. A list the
//! page's reader understands and the guards let through takes force by
//! itself (`baylee_banlists::council`). One they object to is put to Central's
//! assistant, on the official gateway, and its answer to the same guards
//! (`baylee_banlists::ask`). Otherwise the list in force stays and the
//! administrators are told once: in the log and in `GET /admin/stats`.
//!
//! Nothing here touches a game. A deck is held to the list when it is
//! registered and when its game begins, and not after.

use super::{HIGHLANDER, list_of, row};
use crate::Shared;
use crate::settings::Switch;
use baylee_banlists::ask::{self, Answer, Believed, Question};
use baylee_banlists::council::{self, Change, List, Ruling, STEP};
use baylee_banlists::{fetch, page};
use baylee_db::format_lists as store;
use sea_orm::DatabaseConnection;
use sha2::{Digest as _, Sha256};
use std::time::Duration;
use time::{Date, OffsetDateTime};

/// How long a gateway serves before its first reading: one that restarts in a
/// loop asks nobody.
const SETTLING: Duration = Duration::from_secs(600);
/// How often the clock is looked at.
const TICK: Duration = Duration::from_secs(60);
/// Who read a page the gateway's own reader could not.
const ASSISTANT: &str = "assistant";

/// Puts the compiled list in place where there is none, and reads the page
/// from then on while that is switched on ([`Switch::BanLists`]).
pub(crate) async fn start(state: &Shared) {
    let now = OffsetDateTime::now_utc();
    if let Err(e) = super::seed(&state.db, now.date(), next_reading(now)).await {
        tracing::error!("the European Highlander list was not stored: {e:#}");
    }
    if !state.settings.on(Switch::BanLists) {
        tracing::info!("ban lists are not read from their pages: that is switched off");
    }
    let state = state.clone();
    tokio::spawn(async move {
        tokio::time::sleep(SETTLING).await;
        let mut clock = tokio::time::interval(TICK);
        clock.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            clock.tick().await;
            if !state.settings.on(Switch::BanLists) {
                continue;
            }
            if let Err(e) = tick(&state).await {
                tracing::warn!("the council's page was not read: {e:#}");
            }
        }
    });
}

/// A minute of tomorrow, by chance.
fn next_reading(now: OffsetDateTime) -> OffsetDateTime {
    let mut chance = [0u8; 4];
    // Without randomness every gateway asks at the same minute, and that is
    // all it costs.
    let _ = getrandom::fill(&mut chance);
    let minute = u32::from_le_bytes(chance) % (24 * 60);
    let tomorrow = now.date().next_day().unwrap_or(now.date());
    tomorrow.midnight().assume_utc() + time::Duration::minutes(i64::from(minute))
}

async fn tick(state: &Shared) -> anyhow::Result<()> {
    let now = OffsetDateTime::now_utc();
    let Some(stored) = store::stored(&state.db, HIGHLANDER).await? else {
        return super::seed(&state.db, now.date(), next_reading(now)).await;
    };
    if stored.next_read > now
        || !store::take_reading(&state.db, HIGHLANDER, stored.next_read, next_reading(now)).await?
    {
        return Ok(());
    }
    let page = tokio::task::spawn_blocking(|| fetch::page(council::SOURCE)).await?;
    let today = now.date();
    let bridge = state.central.get().filter(|bridge| bridge.official());
    let waited = take_waiting(&state.db, today).await?;
    let changed = match read(&state.db, page, today, bridge.is_some()).await? {
        Outcome::Settled { changed } => changed,
        Outcome::Ask { question, why } => {
            let answer = match bridge {
                Some(bridge) => bridge.read_ban_list(&question).await,
                None => Err("there is no assistant".to_owned()),
            };
            answered(&state.db, &question, answer, &why, today).await?
        }
    };
    if waited || changed {
        // The pool's table and the official lists are made anew at the
        // catalog's next stamp; without a catalog only the list is.
        state.official_lists.forget().await;
        if let Some(catalog) = &state.catalog {
            catalog.bump_data_version().await?;
        }
    }
    Ok(())
}

/// What came of a page.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Outcome {
    /// Nothing more to do. `changed`: another list is in force than before.
    Settled {
        /// Whether the list in force is a new one.
        changed: bool,
    },
    /// The assistant is asked, because of `why`.
    Ask {
        /// What it is asked.
        question: Question,
        /// What the gateway's own reader objected to.
        why: String,
    },
}

const UNCHANGED: Outcome = Outcome::Settled { changed: false };
const CHANGED: Outcome = Outcome::Settled { changed: true };

/// Reads the council's page of `today` and puts what it says into force.
pub(super) async fn read(
    db: &DatabaseConnection,
    page: Result<String, String>,
    today: Date,
    assistant: bool,
) -> anyhow::Result<Outcome> {
    let Some(stored) = store::stored(db, HIGHLANDER).await? else {
        anyhow::bail!("no list is stored");
    };
    let old = list_of(&stored.list);
    let html = match page {
        Ok(html) => html,
        Err(why) => {
            refuse(db, &why).await?;
            return Ok(UNCHANGED);
        }
    };
    let lines = page::lines(&html);
    let section = council::section(&lines);
    let own = section
        .clone()
        .and_then(council::read)
        .and_then(|list| Ok((list.follows(&old, today, STEP)?, list)));
    let why = match own {
        Ok((changes, list)) => {
            return Ok(if changes.is_empty() && list == old {
                store::confirmed(db, HIGHLANDER, today, true).await?;
                note_trials(db, &list, today).await?;
                UNCHANGED
            } else {
                take(db, &list, &changes, None, today, None).await?;
                CHANGED
            });
        }
        Err(why) => why.to_string(),
    };
    // A page whose heading went is asked about whole.
    let Some(question) = ask::question(section.unwrap_or(&lines), council::SOURCE, today) else {
        refuse(db, &why).await?;
        return Ok(UNCHANGED);
    };
    let hash = hash(&question.text);
    if stored.asked.as_deref() == Some(hash.as_str()) {
        // The same words as when the assistant read them: what came of it
        // then still holds, a list or a refusal.
        if stored.refusal.is_none() {
            store::confirmed(db, HIGHLANDER, today, false).await?;
            note_trials(db, &old, today).await?;
        }
        return Ok(UNCHANGED);
    }
    if !assistant || stored.asked_on == Some(today) {
        refuse(db, &why).await?;
        return Ok(UNCHANGED);
    }
    store::asked(db, HIGHLANDER, Some(&hash), today).await?;
    Ok(Outcome::Ask { question, why })
}

/// Puts the assistant's answer to `question` into force, or keeps the old
/// list for `why`. Whether the list in force is a new one.
pub(super) async fn answered(
    db: &DatabaseConnection,
    question: &Question,
    answer: Result<Answer, String>,
    why: &str,
    today: Date,
) -> anyhow::Result<bool> {
    let Some(stored) = store::stored(db, HIGHLANDER).await? else {
        anyhow::bail!("no list is stored");
    };
    let old = list_of(&stored.list);
    let answer = match answer {
        Ok(answer) => answer,
        Err(failed) => {
            // It has not read these words: it may be asked again tomorrow.
            store::asked(db, HIGHLANDER, None, today).await?;
            refuse(db, &format!("{why}; {failed}")).await?;
            return Ok(false);
        }
    };
    let Believed {
        list,
        changes,
        effective,
    } = match ask::believe(answer, question, &old, today) {
        Ok(believed) => believed,
        Err(refused) => {
            refuse(db, &format!("{why}; {refused}")).await?;
            return Ok(false);
        }
    };
    let read = format!("Central's assistant read the council's page, because {why}");
    if let Some(from) = effective.filter(|from| *from > today && list != old) {
        store::wait(db, HIGHLANDER, &serde_json::to_value(&list)?, from).await?;
        tracing::info!(cards = changes.len(), %from, "{read}: the list waits for its day");
        return Ok(false);
    }
    if list == old {
        store::confirmed(db, HIGHLANDER, today, true).await?;
        tracing::info!("{read}: nothing changed");
        return Ok(false);
    }
    take(db, &list, &changes, effective, today, Some(ASSISTANT)).await?;
    tracing::info!(cards = changes.len(), "{read}: its list is in force");
    Ok(true)
}

/// Puts a list whose day has come into force. It passed the guards when it
/// was read, against a list that has not changed since: any other reading
/// drops it.
pub(super) async fn take_waiting(db: &DatabaseConnection, today: Date) -> anyhow::Result<bool> {
    let Some(stored) = store::stored(db, HIGHLANDER).await? else {
        return Ok(false);
    };
    let Some((waiting, from)) = stored.waiting.filter(|(_, from)| *from <= today) else {
        return Ok(false);
    };
    let list: List = serde_json::from_value(waiting)?;
    let changes = list.changes_since(&list_of(&stored.list));
    take(db, &list, &changes, Some(from), today, Some(ASSISTANT)).await?;
    Ok(true)
}

async fn take(
    db: &DatabaseConnection,
    list: &List,
    changes: &[Change],
    since: Option<Date>,
    today: Date,
    read_by: Option<&str>,
) -> anyhow::Result<()> {
    let rows: Vec<store::Change> = changes
        .iter()
        .filter_map(|change| row(change, since, today, read_by))
        .collect();
    let value = serde_json::to_value(list)?;
    // The next reading is set already; this one is for a row that vanished.
    let next = next_reading(OffsetDateTime::now_utc());
    store::put(db, HIGHLANDER, &value, today, Some(today), next, &rows).await?;
    tracing::info!(cards = rows.len(), "the European Highlander list changed");
    Ok(())
}

/// Keeps the list in force and tells the administrators why, once.
async fn refuse(db: &DatabaseConnection, why: &str) -> anyhow::Result<()> {
    store::refused(db, HIGHLANDER, why).await?;
    if store::news(db, HIGHLANDER, why).await? {
        tracing::warn!("the European Highlander list stays as it is: {why}");
    }
    Ok(())
}

/// Tells the administrators once that the page still lists a trial that
/// ended. The card stays playable: the council's word ends it and not the
/// calendar.
async fn note_trials(db: &DatabaseConnection, list: &List, today: Date) -> anyhow::Result<()> {
    let over = list
        .iter()
        .filter_map(|(_, ruling)| match ruling {
            Ruling::Trial { until, .. } if until < today => Some(until),
            _ => None,
        })
        .min();
    let message = over.map_or_else(String::new, |until| {
        format!("a trial ended on {until} and the council's page has not said more")
    });
    if store::news(db, HIGHLANDER, &message).await? {
        tracing::warn!("European Highlander: {message}");
    }
    Ok(())
}

fn hash(text: &str) -> String {
    crate::auth::hex_lower(&Sha256::digest(text.as_bytes()))
}

#[cfg(test)]
mod tests;
