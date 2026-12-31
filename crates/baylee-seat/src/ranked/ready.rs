//! The ready-made decks of the host this runner plays at, named to Central
//! for the administration's choice (baylee-central
//! `central:docs/play/ai-setup.md` §11): each held to the host's own check
//! first, so the choice holds only what an AI can really play. The house's
//! runners do it, once a week and when the host's decks or its legality
//! facts change; every other runner would only say the same again.

use super::Player;
use super::rack::cards;
use crate::deckbuild::check::Checker;
use crate::deckbuild::facts::{self, Facts};
use crate::deckbuild::shared::{self, Shared, SharedDeck};
use baylee_account::Error;
use baylee_account::ranked::Format;
use baylee_account::ranked::ai::Request;
use baylee_account::ranked::ai::setup::{MAX_TEMPLATES_A_REPORT, Template, TemplateSource};
use std::collections::VecDeque;
use std::path::Path;
use std::time::Duration;
use tokio::task::JoinHandle;
use tokio::time::Instant;

/// How often they are named again: Central forgets one nobody named for 30
/// days.
const AGAIN: Duration = Duration::from_hours(24 * 7);
/// How often the host's list is looked at for a change.
const LOOK: Duration = Duration::from_mins(10);

/// What there is to name.
#[derive(Default)]
pub(super) struct Ready {
    /// Checked, waiting to be sent: one report a round.
    queue: VecDeque<Template>,
    checking: Option<JoinHandle<Vec<Template>>>,
    /// What the last check was made of, and when.
    made: Option<(String, Instant)>,
    looked: Option<Instant>,
    /// The reports in a row Central had no room for.
    busy: u8,
}

/// The reports Central may put off in a row before the format counts as
/// full: it says the same for a full format and for a busy moment.
const BUSY: u8 = 5;

impl Ready {
    /// Sends the next report, or looks whether there is something new to
    /// check.
    pub(super) async fn round(&mut self, player: &Player, dir: Option<&Path>, facts: &Facts) {
        if let Some(checking) = self.checking.take_if(|checking| checking.is_finished()) {
            self.queue = checking.await.unwrap_or_default().into();
            tracing::info!(
                decks = self.queue.len(),
                "ready-made decks that a host seats"
            );
        }
        if !self.queue.is_empty() {
            self.send(player).await;
            return;
        }
        if self.checking.is_some() || self.looked.is_some_and(|at| at.elapsed() < LOOK) {
            return;
        }
        let Some(shared) = dir.and_then(|dir| shared::load(&shared::path_in(dir))) else {
            return;
        };
        self.looked = Some(Instant::now());
        let stamp = stamp(&shared, facts);
        if self
            .made
            .as_ref()
            .is_some_and(|(made, at)| *made == stamp && at.elapsed() < AGAIN)
        {
            return;
        }
        self.made = Some((stamp, Instant::now()));
        let facts = facts.clone();
        self.checking = Some(tokio::task::spawn_blocking(move || {
            checked(&shared.decks, &facts)
        }));
    }

    async fn send(&mut self, player: &Player) {
        let Some(format) = self.queue.front().map(|template| template.format) else {
            return;
        };
        // One format a report: a full one is refused without the others.
        let batch: Vec<Template> = self
            .queue
            .iter()
            .take_while(|template| template.format == format)
            .take(MAX_TEMPLATES_A_REPORT)
            .cloned()
            .collect();
        let sent = batch.len();
        match player
            .call(move |account| account.ai(Request::Templates { templates: batch }))
            .await
        {
            Ok(_) => {
                self.busy = 0;
                self.queue.drain(..sent);
            }
            Err(Error::Busy) if self.busy < BUSY => self.busy += 1,
            Err(Error::Busy | Error::Rejected) => {
                self.busy = 0;
                tracing::info!(
                    format = format.as_str(),
                    "Central takes no more ready-made decks in this format"
                );
                self.queue.retain(|template| template.format != format);
            }
            Err(e) => tracing::info!(error = %e, "the ready-made decks were not named"),
        }
    }
}

/// What a check depends on: the decks' versions and the facts.
fn stamp(shared: &Shared, facts: &Facts) -> String {
    use sha2::{Digest as _, Sha256};
    let mut hash = Sha256::new();
    for deck in &shared.decks {
        hash.update(deck.id.as_bytes());
        hash.update(deck.version.to_be_bytes());
    }
    for blocked in &facts.blocked {
        hash.update(serde_json::to_vec(blocked).unwrap_or_default());
    }
    format!("{} {:x?}", facts.version(), hash.finalize())
}

/// The ranked formats a deck that names `format` is held to: its own, and
/// for one that names no ranked format (a freeform deck) those without a
/// commander.
fn formats(format: &str) -> Vec<Format> {
    match Format::ALL
        .into_iter()
        .find(|ranked| ranked.as_str() == format)
    {
        Some(own) => vec![own],
        None => vec![Format::Standard, Format::Highlander],
    }
}

/// Each deck in each format whose host would seat it, by format.
pub(super) fn checked(decks: &[SharedDeck], facts: &Facts) -> Vec<Template> {
    let checker = Checker::new(facts);
    let now = facts::now_utc();
    let mut out: Vec<Template> = decks
        .iter()
        .flat_map(|deck| {
            let source = match deck.kind.as_str() {
                "house" => TemplateSource::House,
                _ => TemplateSource::Template,
            };
            let rows = deck.rows();
            formats(&deck.format)
                .into_iter()
                .filter_map(|format| {
                    let rows = rows.as_ref()?;
                    checker.check(format, rows, &now).passed().then_some(())?;
                    Some(Template {
                        source,
                        key: deck.id.to_ascii_lowercase(),
                        format,
                        name: named(&deck.name),
                        cards: cards(rows)?,
                    })
                })
                .filter(Template::valid)
                .collect::<Vec<_>>()
        })
        .collect();
    out.sort_by(|a, b| (a.format, a.source, &a.name).cmp(&(b.format, b.source, &b.name)));
    out
}

/// A deck's name within Central's bound.
fn named(name: &str) -> String {
    let most = baylee_account::ranked::ai::list::DECK_NAME_CHARS;
    let name = name.trim();
    if name.chars().count() <= most {
        return name.to_owned();
    }
    let cut: String = name.chars().take(most - 1).collect();
    format!("{}…", cut.trim_end())
}

#[cfg(test)]
#[path = "tests/ready.rs"]
mod tests;
