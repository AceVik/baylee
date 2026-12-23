//! The European Highlander council's list, read from its rules page.
//!
//! The page is untrusted: it can be broken, half sent or taken over. So a list
//! is made of it only where every line of its section is understood, every name
//! is a card, and the whole is a plausible step from the list in force
//! ([`List::follows`]). Anything else is a [`Refused`], and the old list stays.

use crate::names;
use crate::page::Line;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use time::{Date, Duration, Month};

/// The page the list is read from.
pub const SOURCE: &str = "https://europeanhighlander.eu/rules/";
/// The heading its list stands under.
const HEADING: &str = "Ban list";
/// The fewest and the most cards a list of the council's bans.
const PLAUSIBLE: std::ops::RangeInclusive<usize> = 20..=120;
/// The most cards on trial at once.
const TRIALS: usize = 20;
/// The most cards whose verdict changes in one step.
pub const STEP: usize = 10;
/// The most where the page itself announces a large change.
pub const ANNOUNCED_STEP: usize = 60;
/// How far from today a day on the page may lie.
const NEAR: Duration = Duration::days(2 * 366);

/// Why a page made no list, in English for the log and the administrators. It
/// quotes at most a few words of the page, without its control characters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused(pub String);

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

fn refused<T>(why: impl Into<String>) -> Result<T, Refused> {
    Err(Refused(why.into()))
}

/// A few words of a page, for a reason.
fn quoted(text: &str) -> String {
    let mut short: String = text.chars().take(60).collect();
    if short.len() < text.len() {
        short.push('\u{2026}');
    }
    format!("\u{201c}{short}\u{201d}")
}

/// Why the council bans a card, where the page says so by a heading.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Group {
    /// No heading of its own: the format is better without it.
    Power,
    /// Dexterity and subgames.
    Dexterity,
    /// Taken out of every format for what it depicts.
    Policy,
}

/// The council's word on one card. A card it says nothing about is allowed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Ruling {
    /// Not in any deck.
    Banned {
        /// Under which heading.
        group: Group,
    },
    /// Allowed, for now.
    Trial {
        /// The first day.
        #[serde(with = "written")]
        from: Date,
        /// The day the council looks at it again.
        #[serde(with = "written")]
        until: Date,
    },
}

/// The council's list: each card it names, by oracle id.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct List(BTreeMap<String, Ruling>);

/// One card whose ruling changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// The card.
    pub oracle_id: String,
    /// What the council said before; `None` for nothing, which is allowed.
    pub was: Option<Ruling>,
    /// What it says now.
    pub now: Option<Ruling>,
}

impl List {
    /// Every card the council names, by oracle id.
    pub fn iter(&self) -> impl Iterator<Item = (&str, Ruling)> {
        self.0
            .iter()
            .map(|(oracle, ruling)| (oracle.as_str(), *ruling))
    }

    /// What it says of the card with this oracle id.
    #[must_use]
    pub fn ruling(&self, oracle_id: &str) -> Option<Ruling> {
        self.0.get(oracle_id).copied()
    }

    /// Whether it bans the card.
    #[must_use]
    pub fn bans(&self, oracle_id: &str) -> bool {
        matches!(self.ruling(oracle_id), Some(Ruling::Banned { .. }))
    }

    fn banned(&self) -> usize {
        self.0
            .values()
            .filter(|ruling| matches!(ruling, Ruling::Banned { .. }))
            .count()
    }

    /// Puts a ruling for the card a page calls `name`.
    ///
    /// # Errors
    /// Where no card is called so, or the list names it already.
    pub fn put(&mut self, name: &str, ruling: Ruling) -> Result<(), Refused> {
        let Some(card) = names::card(name) else {
            return refused(format!("{} is no card", quoted(name)));
        };
        if self.0.insert(card.oracle_id.to_owned(), ruling).is_some() {
            return refused(format!("{} is named twice", card.name));
        }
        Ok(())
    }

    /// The cards whose ruling differs from `old`. A card that only moved to
    /// another heading is no change: it was banned and is.
    #[must_use]
    pub fn changes_since(&self, old: &Self) -> Vec<Change> {
        let banned = |ruling: Option<Ruling>| matches!(ruling, Some(Ruling::Banned { .. }));
        let mut cards: Vec<&String> = self.0.keys().chain(old.0.keys()).collect();
        cards.sort_unstable();
        cards.dedup();
        cards
            .into_iter()
            .map(|oracle| Change {
                oracle_id: oracle.clone(),
                was: old.ruling(oracle),
                now: self.ruling(oracle),
            })
            .filter(|change| {
                change.was != change.now && !(banned(change.was) && banned(change.now))
            })
            .collect()
    }

    /// Whether this may take the place of `old` on `today`: a plausible size,
    /// days near today, and at most `step` changes.
    ///
    /// # Errors
    /// What is implausible about it.
    pub fn follows(&self, old: &Self, today: Date, step: usize) -> Result<Vec<Change>, Refused> {
        let banned = self.banned();
        if !PLAUSIBLE.contains(&banned) {
            return refused(format!("a list of {banned} bans is not plausible"));
        }
        let trials = self.0.len() - banned;
        if trials > TRIALS {
            return refused(format!("{trials} cards on trial are not plausible"));
        }
        for ruling in self.0.values() {
            if let Ruling::Trial { from, until } = ruling
                && (from >= until || (*from - today).abs() > NEAR || (*until - today).abs() > NEAR)
            {
                return refused(format!(
                    "a trial from {from} until {until} is not plausible"
                ));
            }
        }
        let changes = self.changes_since(old);
        if changes.len() > step {
            return refused(format!(
                "{} cards change at once, and at most {step} may",
                changes.len()
            ));
        }
        Ok(changes)
    }
}

#[cfg(feature = "compiled")]
impl List {
    /// The list this build was compiled with, the council's ruling of
    /// [`baylee_cards::formats::EUROPEAN_BANS_SINCE`].
    #[must_use]
    pub fn compiled() -> Self {
        use baylee_cards::formats::{
            EUROPEAN_BANS, EUROPEAN_DEXTERITY, EUROPEAN_POLICY, EUROPEAN_TRIALS,
        };
        use baylee_cards_index::ROWS;
        use baylee_core::ids::CardIndex;

        let oracle = |card: CardIndex| {
            ROWS.iter()
                .find(|row| row.index == card)
                .map(|row| row.oracle_id.to_owned())
        };
        let group = |card: &CardIndex| {
            if EUROPEAN_DEXTERITY.contains(card) {
                Group::Dexterity
            } else if EUROPEAN_POLICY.contains(card) {
                Group::Policy
            } else {
                Group::Power
            }
        };
        let bans = EUROPEAN_BANS
            .iter()
            .filter_map(|card| Some((oracle(*card)?, Ruling::Banned { group: group(card) })));
        let trials = EUROPEAN_TRIALS.iter().filter_map(|(card, from, until)| {
            let ruling = Ruling::Trial {
                from: day(from)?,
                until: day(until)?,
            };
            Some((oracle(*card)?, ruling))
        });
        Self(bans.chain(trials).collect())
    }
}

/// The lines of the page's list, its own heading not among them.
///
/// # Errors
/// Where the page has no such heading, or two.
pub fn section(lines: &[Line]) -> Result<&[Line], Refused> {
    let mut found = lines
        .iter()
        .enumerate()
        .filter_map(|(at, line)| match line {
            Line::Heading(level, text) if text.eq_ignore_ascii_case(HEADING) => Some((at, *level)),
            _ => None,
        });
    let Some((at, level)) = found.next() else {
        return refused(format!("the page has no heading {}", quoted(HEADING)));
    };
    if found.next().is_some() {
        return refused(format!("the page has two headings {}", quoted(HEADING)));
    }
    let after = &lines[at + 1..];
    let end = after
        .iter()
        .position(|line| matches!(line, Line::Heading(other, _) if *other <= level))
        .unwrap_or(after.len());
    Ok(&after[..end])
}

/// Which heading an entry stands under.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Under {
    Cards(Group),
    Categories,
}

/// Reads the list from the lines of its section. Every line has to be one it
/// knows: a paragraph nobody understands may be the one that says the entries
/// below it are allowed again.
///
/// # Errors
/// The first line that is not understood, or what is missing.
pub fn read(section: &[Line]) -> Result<List, Refused> {
    let mut list = List::default();
    // A card on trial is announced in a sentence, and may stand among the
    // entries again with a star.
    let mut starred = Vec::new();
    let mut seen = Vec::new();
    let mut categories = [false; 3];
    let mut under = Under::Cards(Group::Power);
    for line in section {
        match line {
            Line::Text(text) => {
                let Some((name, from, until)) = trial(text) else {
                    return refused(format!("a sentence is not understood: {}", quoted(text)));
                };
                list.put(name, Ruling::Trial { from, until })?;
            }
            Line::Heading(_, text) => {
                let lower = text.to_lowercase();
                under = if lower.contains("dexterity") {
                    Under::Cards(Group::Dexterity)
                } else if lower.contains("policy") {
                    Under::Cards(Group::Policy)
                } else if lower.contains("categor") {
                    Under::Categories
                } else {
                    return refused(format!("a heading is not understood: {}", quoted(text)));
                };
                if seen.contains(&lower) {
                    return refused(format!("the heading {} stands twice", quoted(text)));
                }
                seen.push(lower);
            }
            Line::Item(text) => match under {
                Under::Categories => {
                    let Some(at) = category(text) else {
                        return refused(format!("a category is not understood: {}", quoted(text)));
                    };
                    categories[at] = true;
                }
                Under::Cards(group) => {
                    if let Some(name) = text.strip_prefix('*') {
                        starred.push(name.trim());
                    } else {
                        list.put(text, Ruling::Banned { group })?;
                    }
                }
            },
        }
    }
    for name in starred {
        let on_trial = names::card(name)
            .and_then(|card| list.ruling(card.oracle_id))
            .is_some_and(|ruling| matches!(ruling, Ruling::Trial { .. }));
        if !on_trial {
            return refused(format!(
                "{} has a star and no sentence about a trial",
                quoted(name)
            ));
        }
    }
    if categories != [true; 3] {
        return refused("the page does not name the three categories");
    }
    Ok(list)
}

/// The three categories the council bans, which are what Vintage bans too:
/// ante, Conspiracy, and stickers with Attractions.
#[must_use]
pub fn category(text: &str) -> Option<usize> {
    let lower = text.to_lowercase();
    let word = |wanted: &str| {
        lower
            .split(|c: char| !c.is_alphabetic())
            .any(|word| word == wanted)
    };
    if word("ante") {
        Some(0)
    } else if word("conspiracy") || word("conspiracies") {
        Some(1)
    } else if lower.contains("sticker") && lower.contains("attraction") {
        Some(2)
    } else {
        None
    }
}

/// "* NAME is allowed for a trial period between DAY and DAY."
fn trial(text: &str) -> Option<(&str, Date, Date)> {
    let text = text.trim_start_matches('*').trim().trim_end_matches('.');
    let (name, rest) = text.split_once(" is allowed for a trial period between ")?;
    let (from, until) = rest.split_once(" and ")?;
    Some((name.trim(), written_day(from)?, written_day(until)?))
}

/// A day as the page writes it: "November 15th, 2026".
#[must_use]
pub fn written_day(text: &str) -> Option<Date> {
    let mut words = text.split_whitespace();
    let (month, number, year) = (words.next()?, words.next()?, words.next()?);
    if words.next().is_some() {
        return None;
    }
    let month: Month = month.parse().ok()?;
    let number = number
        .trim_end_matches(',')
        .trim_end_matches(|c: char| c.is_ascii_alphabetic());
    Date::from_calendar_date(year.parse().ok()?, month, number.parse().ok()?).ok()
}

/// A day as the wire and the snapshot write it: `2026-11-15`.
#[must_use]
pub fn day(text: &str) -> Option<Date> {
    Date::parse(
        text,
        time::macros::format_description!("[year]-[month]-[day]"),
    )
    .ok()
}

/// A day in a stored list, as [`day`] reads it.
mod written {
    use serde::{Deserialize as _, Deserializer, Serializer, de::Error as _};
    use time::Date;

    #[expect(clippy::trivially_copy_pass_by_ref, reason = "serde names it so")]
    pub(super) fn serialize<S: Serializer>(day: &Date, to: S) -> Result<S::Ok, S::Error> {
        to.collect_str(day)
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Date, D::Error> {
        let text = String::deserialize(from)?;
        super::day(&text).ok_or_else(|| D::Error::custom("no day"))
    }
}

#[cfg(all(test, feature = "compiled"))]
mod tests;
