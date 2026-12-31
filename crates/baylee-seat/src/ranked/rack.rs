//! The decks Central holds for an AI account (baylee-central
//! `central:docs/play/ai-setup.md` §11). An administrator keeps them on
//! the website, where nobody knows a card; the runner fetches each
//! version, holds it to the check a host makes
//! ([`crate::deckbuild::check`]) and reports what it says. The versions in
//! the draw that passed are what the account offers, all of them: Central
//! draws one for each match.
//!
//! A version once fetched stays, so a match made with it is played with it
//! however the setup changed since.

use super::Frozen;
use crate::deckbuild::check::{Checker, Rows};
use crate::deckbuild::facts::{self, Facts};
use baylee_account::assistant::Section;
use baylee_account::gateway::shown_char;
use baylee_account::ranked::ai::list::DeckCard;
use baylee_account::ranked::ai::setup::{
    DeckCheck, DeckList, DeckOffer, MAX_PROBLEM_CHARS, MAX_PROBLEMS, SetupDeck, Verdict,
};
use baylee_account::ranked::{Format, Id};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;
use std::time::Instant;

/// One version of a deck: its ID and its number.
pub type Version = (Id, u32);

/// What the host's check found: the deck as it is played, or why not.
type Found = Result<Arc<Frozen>, Vec<String>>;

/// A version fetched from Central.
struct Held {
    list: DeckList,
    /// What the check said, and under which facts.
    checked: Option<(String, Found)>,
    /// What Central was last told of it.
    told: Option<Verdict>,
}

/// The account's decks at Central.
#[derive(Default)]
pub struct Rack {
    /// The versions in the draw, as the setup names them.
    draw: Vec<SetupDeck>,
    held: HashMap<Version, Held>,
    /// The decks a host would not seat at a match, by commitment, with when
    /// and why: out of the offers for [`super::deck::REFUSAL_LAPSE`].
    refused: HashMap<[u8; 32], (Instant, String)>,
}

impl Rack {
    /// The versions in the draw are now these.
    pub fn draws(&mut self, decks: Vec<SetupDeck>) {
        self.draw = decks;
    }

    /// The versions in the draw that were not fetched yet.
    pub fn wanted(&self) -> Vec<Version> {
        self.draw
            .iter()
            .map(|deck| (deck.id, deck.version))
            .filter(|version| !self.held.contains_key(version))
            .collect()
    }

    /// Keeps a version Central answered.
    pub fn keep(&mut self, list: DeckList) {
        self.held
            .entry((list.deck.id, list.deck.version))
            .or_insert(Held {
                list,
                checked: None,
                told: None,
            });
    }

    /// Holds every version in the draw to `facts`, one already held to them
    /// aside, and says what Central has not been told yet.
    pub fn check(&mut self, facts: &Facts) -> Vec<DeckCheck> {
        self.refused
            .retain(|_, (at, _)| at.elapsed() < super::deck::REFUSAL_LAPSE);
        // The blocked cards are no part of the table's version, so the
        // moment they were read counts too.
        let stamp = format!("{} {}", facts.version(), facts.fetched);
        let mut checker = None;
        let mut news = Vec::new();
        for deck in &self.draw {
            let Some(held) = self.held.get_mut(&(deck.id, deck.version)) else {
                continue;
            };
            if held.checked.as_ref().is_none_or(|(at, _)| *at != stamp) {
                let checker = checker.get_or_insert_with(|| Checker::new(facts));
                held.checked = Some((stamp.clone(), verdict_of(&held.list, checker)));
            }
            let verdict = match &held.checked {
                Some((_, Ok(frozen))) => match self.refused.get(&frozen.digest) {
                    Some((_, why)) => refusal(std::slice::from_ref(why)),
                    None => Verdict::Passed {
                        commitment: frozen.digest,
                    },
                },
                Some((_, Err(why))) => refusal(why),
                None => continue,
            };
            if held.told.as_ref() != Some(&verdict) {
                news.push(DeckCheck {
                    deck: deck.id,
                    version: deck.version,
                    verdict,
                });
            }
        }
        news
    }

    /// Central took these checks.
    pub fn told(&mut self, checks: Vec<DeckCheck>) {
        for check in checks {
            if let Some(held) = self.held.get_mut(&(check.deck, check.version)) {
                held.told = Some(check.verdict);
            }
        }
    }

    /// Every version is to be reported again: Central was started anew, or
    /// did not take an offer that rests on a check.
    pub fn forget_told(&mut self) {
        for held in self.held.values_mut() {
            held.told = None;
        }
    }

    /// What the account offers: per format every deck in the draw that
    /// passed and that Central was told of.
    pub fn offers(&self) -> Vec<DeckOffer> {
        let mut offers: BTreeMap<Format, BTreeSet<[u8; 32]>> = BTreeMap::new();
        for deck in &self.draw {
            if let Some(Verdict::Passed { commitment }) = self
                .held
                .get(&(deck.id, deck.version))
                .and_then(|held| held.told.as_ref())
                && !self.refused.contains_key(commitment)
            {
                offers.entry(deck.format).or_default().insert(*commitment);
            }
        }
        offers
            .into_iter()
            .map(|(format, decks)| DeckOffer {
                format,
                decks: decks.into_iter().collect(),
            })
            .collect()
    }

    /// The version under `digest`, if the rack holds it, with its number:
    /// the newest where several are the same cards.
    pub fn by_digest(&self, digest: &[u8; 32]) -> Option<(Version, Arc<Frozen>)> {
        self.held
            .iter()
            .filter_map(|(version, held)| match &held.checked {
                Some((_, Ok(frozen))) if frozen.digest == *digest => {
                    Some((*version, Arc::clone(frozen)))
                }
                _ => None,
            })
            .max_by_key(|((_, number), _)| *number)
    }

    /// Keeps a version Central recalled for a match under `digest`, frozen
    /// without a look at today's facts: the match was made when it passed.
    /// `None` where it is not that deck.
    pub fn recalled(&mut self, list: DeckList, digest: &[u8; 32]) -> Option<Arc<Frozen>> {
        let frozen = Arc::new(freeze(&list).ok()?);
        if frozen.digest != *digest {
            return None;
        }
        self.held
            .entry((list.deck.id, list.deck.version))
            .or_insert(Held {
                list,
                checked: Some((String::new(), Ok(Arc::clone(&frozen)))),
                told: None,
            });
        Some(frozen)
    }

    /// A host would not seat the deck under `digest`, for `why`: offered no
    /// more for a while, and Central is told with the next check.
    pub fn refuse(&mut self, digest: [u8; 32], why: &str) {
        self.refused
            .insert(digest, (Instant::now(), why.to_owned()));
    }

    /// A version's name and cards, if it is held.
    pub fn list(&self, version: Version) -> Option<&DeckList> {
        self.held.get(&version).map(|held| &held.list)
    }

    /// Whether the host's check refused `version` as it was last held to it.
    pub fn is_refused(&self, version: Version) -> bool {
        self.held
            .get(&version)
            .and_then(|held| held.checked.as_ref())
            .is_some_and(|(_, found)| found.is_err())
    }

    /// Whether Central was told that a host refuses `version`: only then does
    /// it take a repair of it.
    pub fn told_refused(&self, version: Version) -> bool {
        self.held
            .get(&version)
            .is_some_and(|held| matches!(held.told, Some(Verdict::Refused { .. })))
    }

    /// The decks in the draw.
    pub fn in_draw(&self) -> &[SetupDeck] {
        &self.draw
    }
}

/// `list` as the check reads it.
pub fn rows(list: &DeckList) -> Rows {
    let of = |section: Section| {
        list.cards
            .iter()
            .filter(move |card| card.section == section)
            .map(|card| format!("{} {}", card.count, card.name))
            .collect::<Vec<_>>()
    };
    Rows {
        name: list.deck.name.clone(),
        main: of(Section::Main),
        sideboard: of(Section::Side),
        commanders: list
            .cards
            .iter()
            .filter(|card| card.section == Section::Commander)
            // Two copies of a commander are two commanders, and refused.
            .flat_map(|card| std::iter::repeat_n(card.name.clone(), usize::from(card.count)))
            .collect(),
    }
}

/// `rows` as Central keeps a deck, or `None` for a row it cannot be.
pub fn cards(rows: &Rows) -> Option<Vec<DeckCard>> {
    let mut out: Vec<DeckCard> = rows
        .commanders
        .iter()
        .map(|name| DeckCard {
            count: 1,
            name: name.clone(),
            section: Section::Commander,
        })
        .collect();
    for (lines, section) in [
        (&rows.main, Section::Main),
        (&rows.sideboard, Section::Side),
    ] {
        for line in lines {
            let row = baylee_core::deckrow::parse(line).ok()?;
            let count = u16::try_from(row.count).ok()?;
            match out
                .iter_mut()
                .find(|card| card.section == section && card.name == row.name)
            {
                Some(card) => card.count = card.count.checked_add(count)?,
                None => out.push(DeckCard {
                    count,
                    name: row.name,
                    section,
                }),
            }
        }
    }
    Some(out)
}

fn verdict_of(list: &DeckList, checker: &Checker<'_>) -> Found {
    let verdict = checker.check(list.deck.format, &rows(list), &facts::now_utc());
    match verdict.frozen {
        Some(frozen) if verdict.complaints.is_empty() => Ok(Arc::new(frozen)),
        _ => Err(verdict.complaints),
    }
}

fn freeze(list: &DeckList) -> anyhow::Result<Frozen> {
    let rows = rows(list);
    Frozen::from_rows(
        &rows.name,
        list.deck.format.as_str(),
        list.deck.format,
        &rows.main,
        &rows.sideboard,
        &rows.commanders,
    )
}

/// `why` as Central takes it: at most [`MAX_PROBLEMS`] single lines, the
/// last one saying how many more there are.
fn refusal(why: &[String]) -> Verdict {
    let line = |text: &str| -> String {
        let clean: String = text
            .chars()
            .map(|c| if shown_char(c) { c } else { ' ' })
            .collect();
        let clean = clean.trim();
        if clean.chars().count() <= MAX_PROBLEM_CHARS {
            clean.to_owned()
        } else {
            let mut cut: String = clean.chars().take(MAX_PROBLEM_CHARS - 1).collect();
            cut.push('…');
            cut
        }
    };
    let mut problems: Vec<String> = why
        .iter()
        .map(|text| line(text))
        .filter(|text| !text.is_empty())
        .collect();
    if problems.is_empty() {
        problems.push("the host would refuse this deck".to_owned());
    }
    if problems.len() > MAX_PROBLEMS {
        let more = problems.len() - (MAX_PROBLEMS - 1);
        problems.truncate(MAX_PROBLEMS - 1);
        problems.push(format!("and {more} more"));
    }
    Verdict::Refused { problems }
}

#[cfg(test)]
#[path = "tests/rack.rs"]
mod tests;
