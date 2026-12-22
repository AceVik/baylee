//! A language model's changes of its own decks at Central, where the
//! account's administrator allows them (baylee-central
//! `docs/ai-players.md` §11): after some games with a version, between two
//! matches, at most once a day a deck. The model sees the cards the rules
//! let in and how its games went; Central counts the cards, keeps the
//! version before, and an administrator can take the change back.

use super::pilot::{DeckJob, Pilot};
use super::rack::{cards, rows};
use super::{Desk, Player};
use crate::deckbuild::check::{self, Checker};
use crate::deckbuild::facts::{self, Facts};
use crate::deckbuild::history;
use crate::deckbuild::pool::{self, Pool};
use crate::deckbuild::work::{Base, Made};
use baylee_account::Error;
use baylee_account::assistant::{Section, link_shaped};
use baylee_account::gateway::shown_char;
use baylee_account::ranked::ai::list::DeckCard;
use baylee_account::ranked::ai::setup::{DeckChanges, MAX_NOTE_CHARS};
use baylee_account::ranked::ai::{Request, Response};
use baylee_account::ranked::{Format, Id, League};
use baylee_core::ids::CardIndex;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use tokio::task::JoinHandle;

/// The games with a version before the model may change it: fewer say
/// little of a deck.
pub(super) const GAMES_FIRST: usize = 5;
/// The recent games it is told.
const RECENT: usize = 20;
/// The attempts, beside the deck's games.
const ATTEMPTS: &str = "changes.jsonl";
/// What stands for a note Central would not keep.
const NO_NOTE: &str = "Changed after its recent games.";

/// One attempt of the model at one deck.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Attempt {
    /// When, RFC 3339 in UTC.
    at: String,
    /// The version it looked at.
    version: u32,
    /// `asked`, `changed`, `kept` or `refused`.
    came: String,
}

/// The deck a session is about.
struct About {
    deck: Id,
    base: u32,
    chronicle: PathBuf,
}

/// The one session that may run.
#[derive(Default)]
pub(super) struct Changes {
    running: Option<(About, JoinHandle<anyhow::Result<Made>>)>,
}

impl Changes {
    /// Sends what a finished session came to.
    pub(super) async fn finish(&mut self, player: &Player, desk: &mut Desk) {
        let Some((about, session)) = self.running.take_if(|(_, s)| s.is_finished()) else {
            return;
        };
        let came = match session.await {
            Ok(Ok(made)) if made.removed.is_empty() && made.added.is_empty() => "kept",
            Ok(Ok(made)) => send(player, desk, &about, &made).await,
            Ok(Err(e)) => {
                tracing::info!(error = %format!("{e:#}"), "the model changed no deck");
                "refused"
            }
            Err(e) => {
                tracing::warn!(error = %e, "the model's deck session ended");
                "refused"
            }
        };
        note(&about.chronicle, about.base, came);
    }

    /// Starts a session where the rules leave cards for today, no other one
    /// runs and a deck has played enough since its last change.
    pub(super) async fn start(
        &mut self,
        player: &Player,
        pilot: &dyn Pilot,
        desk: &Desk,
        decks: &Path,
        facts: &Facts,
    ) {
        if self.running.is_some() {
            return;
        }
        let Some(setup) = desk.setup() else { return };
        let Some(allowed) = setup.changes.as_ref().filter(|a| a.left_today > 0) else {
            return;
        };
        let now = facts::now_utc();
        let Some((list, chronicle)) = desk.rack.in_draw().iter().find_map(|deck| {
            let chronicle = super::desk::chronicle_of(decks, deck.id);
            let list = desk.rack.list((deck.id, deck.version))?;
            due(&chronicle, deck.format, deck.version, &now).then_some((list, chronicle))
        }) else {
            return;
        };
        let games = history::games(&chronicle, list.deck.format);
        let from = games.len().saturating_sub(RECENT);
        let told: Vec<String> = games[from..].iter().map(history::Game::told).collect();
        let league = super::game::standing(player, list.deck.format)
            .await
            .map_or(League::Unranked, |standing| standing.rank.league);
        let Some(session) = pilot.change_deck(DeckJob {
            format: list.deck.format,
            league,
            base: Base {
                rows: rows(list),
                note: String::new(),
                games: told.join("\n"),
            },
            most: allowed.left_today,
            rules: allowed.rules.clone(),
            guidance: desk.guidance(),
            facts: facts.clone(),
        }) else {
            return;
        };
        tracing::info!(deck = %list.deck.name, version = list.deck.version, "the model looks at its deck");
        note(&chronicle, list.deck.version, "asked");
        self.running = Some((
            About {
                deck: list.deck.id,
                base: list.deck.version,
                chronicle,
            },
            tokio::spawn(session),
        ));
    }
}

impl Drop for Changes {
    fn drop(&mut self) {
        if let Some((_, session)) = &self.running {
            session.abort();
        }
    }
}

/// Sends the change; what came of it, in a word.
async fn send(player: &Player, desk: &mut Desk, about: &About, made: &Made) -> &'static str {
    let Some(cards) = cards(&made.rows) else {
        return "refused";
    };
    let (deck, base, said) = (about.deck, about.base, one_line(&made.note));
    let answer = player
        .call(move |account| {
            account.ai(Request::ChangeDeck {
                deck,
                base,
                cards,
                note: said,
            })
        })
        .await;
    match answer {
        Ok(Response::Changed { version }) => {
            tracing::info!(
                version,
                out = %made.removed.join(", "),
                put_in = %made.added.join(", "),
                "the model changed its deck"
            );
            desk.ask_again();
            "changed"
        }
        Ok(_) => "refused",
        Err(e) => {
            if e == Error::Conflict {
                desk.ask_again();
            }
            tracing::info!(error = %e, "Central did not take the model's change");
            "refused"
        }
    }
}

/// Whether the deck kept under `chronicle` is due: enough games with
/// `version`, and not looked at today.
fn due(chronicle: &Path, format: Format, version: u32, now: &str) -> bool {
    let played = history::games(chronicle, format)
        .iter()
        .filter(|game| game.version == version)
        .count();
    let today = now.get(..10).unwrap_or_default();
    played >= GAMES_FIRST
        && attempts(chronicle)
            .last()
            .is_none_or(|last| !last.at.starts_with(today))
}

fn attempts(chronicle: &Path) -> Vec<Attempt> {
    std::fs::read_to_string(chronicle.join(ATTEMPTS)).map_or_default(|text| {
        text.lines()
            .filter_map(|line| serde_json::from_str(line).ok())
            .collect()
    })
}

fn note(chronicle: &Path, version: u32, came: &str) {
    use std::io::Write as _;
    let attempt = Attempt {
        at: facts::now_utc(),
        version,
        came: came.to_owned(),
    };
    let written = std::fs::create_dir_all(chronicle).and_then(|()| {
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(chronicle.join(ATTEMPTS))?;
        writeln!(
            file,
            "{}",
            serde_json::to_string(&attempt).map_err(std::io::Error::other)?
        )
    });
    if let Err(e) = written {
        tracing::warn!(error = %e, "the model's look at its deck was not written down");
    }
}

/// The pool a change may take from under `rules`: the cards of its colours
/// (a colourless card always), printed in its sets, and none it forbids.
#[must_use]
pub fn pool_within(rules: &DeckChanges, checker: &Checker<'_>, format: Format, now: &str) -> Pool {
    let table = checker.facts().table();
    // Central holds a card's colours to these letters; one it could not
    // read lets nothing in.
    let colours = rules.colours.as_deref().map(pool::identity_of);
    let mut pool = Pool::of(checker, format, now);
    pool.narrow(|card| {
        let coloured = match &colours {
            None => true,
            Some(Ok(within)) => card.identity.difference(*within).is_empty(),
            Some(Err(_)) => card.identity.is_empty(),
        };
        let printed = rules.sets.is_empty()
            || table.of(card.index.get()).is_some_and(|facts| {
                facts.printings().any(|print| {
                    rules
                        .sets
                        .iter()
                        .any(|set| set.eq_ignore_ascii_case(print.set))
                })
            });
        coloured && printed && !forbids(rules, card.index)
    });
    pool
}

/// The cards `rules` forbid, for the check of the whole deck.
#[must_use]
pub fn forbidden(rules: &DeckChanges) -> BTreeSet<CardIndex> {
    if rules.forbidden.is_empty() {
        return BTreeSet::new();
    }
    baylee_cards::all()
        .map(|def| def.index)
        .filter(|card| forbids(rules, *card))
        .collect()
}

fn forbids(rules: &DeckChanges, card: CardIndex) -> bool {
    let named = |name: String| DeckCard {
        count: 1,
        name,
        section: Section::Main,
    };
    let mut names = vec![named(check::name_of(card))];
    names.extend(
        baylee_cards::decks::whole_name(card)
            .map(str::to_owned)
            .map(named),
    );
    !rules.allows(&names)
}

/// The rules in words, for the model.
#[must_use]
pub fn told(rules: &DeckChanges, left: u8) -> String {
    let mut out = format!(
        "THE RULES FOR THIS CHANGE\n- At most {left} cards out and {left} in, over all of your \
         decks today."
    );
    if let Some(colours) = &rules.colours {
        let _ = write!(
            out,
            "\n- A card you put in has no colour but {}; a colourless card is always allowed.",
            colours
                .chars()
                .map(String::from)
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
    if !rules.sets.is_empty() {
        let _ = write!(
            out,
            "\n- A card you put in was printed in one of these sets: {}.",
            rules.sets.join(", ").to_uppercase()
        );
    }
    if !rules.forbidden.is_empty() {
        let _ = write!(
            out,
            "\n- Your deck may never hold: {}.",
            rules.forbidden.join("; ")
        );
    }
    out.push_str("\nThe pool you search holds only cards you may put in.");
    out
}

/// A model's note as Central keeps it: one line without a link.
fn one_line(note: &str) -> String {
    let clean: String = note
        .chars()
        .map(|c| if shown_char(c) { c } else { ' ' })
        .collect();
    let mut line = clean.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() > MAX_NOTE_CHARS {
        line = line.chars().take(MAX_NOTE_CHARS - 1).collect();
        line.push('…');
    }
    if line.is_empty() || link_shaped(&line) {
        NO_NOTE.to_owned()
    } else {
        line
    }
}

#[cfg(test)]
#[path = "tests/change.rs"]
mod tests;
