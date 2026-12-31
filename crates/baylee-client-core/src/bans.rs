//! The formats' ban lists as a player reads them (`GET /bans`,
//! `docs/client/search.md` §"The ban lists' page"): one format's cards by
//! what is said of them, what changed lately, and why the deck builder marks
//! a card.
//!
//! What it says of a day is what the gateway knows of it. A day the source
//! names is "since"; the day a gateway first read a change is "seen on", and
//! without either there is none (`docs/protocol/bans.md` §"The formats'
//! lists and their changes (GET /bans)").

use crate::deckcheck::format_name;
use crate::i18n::{Lang, Phrase};
use crate::lobby::shelf::fold;
use baylee_cardtext::{BanChange, BanEntry, BansBody, FormatBans};

/// The most changes shown over a format's list.
const RECENT: usize = 6;

/// One format's page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    /// Where the list is from, and when it was last read.
    pub source: String,
    /// The page to open for it: the format's own, where there is one.
    pub url: String,
    /// The newest changes, or that there was none.
    pub changes: Vec<Row>,
    /// The cards, by what is said of them. A search leaves out the empty.
    pub sections: Vec<Section>,
}

/// The cards of which one thing is said.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    /// What.
    pub title: String,
    /// The cards, by name.
    pub cards: Vec<Row>,
}

/// One line: a card, or a change of one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Row {
    /// The card's name, or the change in a sentence.
    pub text: String,
    /// What stands behind it in a quieter ink.
    pub note: String,
    /// The pool's card, to preview.
    pub index: Option<u32>,
}

/// The formats to choose from: each one's key and name.
#[must_use]
pub fn formats(body: &BansBody, lang: Lang) -> Vec<(&str, &str)> {
    body.formats
        .iter()
        .map(|format| (format.key.as_str(), named(format, lang)))
        .collect()
}

/// The page of the format `key`, its cards cut to those `query` finds.
/// `name` says what a pool card is called in the player's language; a card it
/// does not know keeps its English name, and both are searched.
#[must_use]
pub fn page(
    body: &BansBody,
    key: &str,
    query: &str,
    name: &dyn Fn(u32) -> Option<String>,
    lang: Lang,
) -> Option<Page> {
    let format = body.formats.iter().find(|format| format.key == key)?;
    let query = fold(query.trim());
    let section = |title: Phrase, entries: &[BanEntry]| {
        let mut cards: Vec<Row> = entries
            .iter()
            .filter_map(|entry| {
                let text = called(&entry.name, entry.index, name);
                let found = fold(&text).contains(&query) || fold(&entry.name).contains(&query);
                found.then(|| Row {
                    text,
                    note: joined(&notes(entry, lang)),
                    index: entry.index,
                })
            })
            .collect();
        cards.sort_by_cached_key(|row| fold(&row.text));
        let shown = !cards.is_empty();
        shown.then(|| Section {
            title: title.text(lang).to_owned(),
            cards,
        })
    };
    let sections = [
        (Phrase::BansOnTrial, &format.trial),
        (Phrase::ListStatusBanned, &format.banned),
        (
            Phrase::ListStatusBannedAsCommander,
            &format.banned_as_commander,
        ),
        (Phrase::ListStatusRestricted, &format.restricted),
    ]
    .into_iter()
    .filter_map(|(title, entries)| section(title, entries))
    .collect();
    let source = format.official.as_ref().unwrap_or(&format.source);
    Some(Page {
        source: joined(&[
            Phrase::BansSource.fill(lang, &[&format.source.name]),
            format.read.as_ref().map_or_else(String::new, |read| {
                Phrase::BansRead.fill(lang, &[&day(read, lang)])
            }),
        ]),
        url: source.url.clone(),
        changes: changes(body, format, name, lang),
        sections,
    })
}

fn changes(
    body: &BansBody,
    format: &FormatBans,
    name: &dyn Fn(u32) -> Option<String>,
    lang: Lang,
) -> Vec<Row> {
    let mut rows: Vec<Row> = body
        .changes
        .iter()
        .filter(|change| change.format == format.key)
        .take(RECENT)
        .map(|change| Row {
            text: sentence(change, name, lang),
            note: joined(&[
                dated(change.since.as_ref(), Some(&change.seen), lang),
                change
                    .read_by
                    .as_ref()
                    .map_or_else(String::new, |_| Phrase::BansAssistant.text(lang).to_owned()),
            ]),
            index: change.index,
        })
        .collect();
    if rows.is_empty()
        && let Some(from) = &format.history_from
    {
        rows.push(Row {
            text: Phrase::BansQuiet.fill(lang, &[&day(from, lang)]),
            ..Row::default()
        });
    }
    rows
}

fn sentence(change: &BanChange, name: &dyn Fn(u32) -> Option<String>, lang: Lang) -> String {
    let card = called(&change.name, change.index, name);
    match (change.now.as_str(), &change.until) {
        ("banned", _) => Phrase::BansNowBanned.fill(lang, &[&card]),
        ("restricted", _) => Phrase::BansNowRestricted.fill(lang, &[&card]),
        ("banned_as_commander", _) => Phrase::BansNowCommander.fill(lang, &[&card]),
        ("trial", Some(until)) => Phrase::BansNowTrial.fill(lang, &[&card, &day(until, lang)]),
        ("trial" | "legal", _) => Phrase::BansNowLegal.fill(lang, &[&card]),
        // A verdict from a gateway newer than this client, in its own word.
        (word, _) => format!("{card} · {word}"),
    }
}

/// Why the deck builder marks a card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    /// Whether it is a card on trial, which may be played.
    pub trial: bool,
    /// The format, what it says of the card, why and since when.
    pub text: String,
}

/// What the list of the format `key` says of the pool card `index`.
#[must_use]
pub fn mark(body: &BansBody, key: &str, index: u32, lang: Lang) -> Option<Mark> {
    let format = body.formats.iter().find(|format| format.key == key)?;
    let (said, entry) = [
        (Phrase::ListStatusBanned, &format.banned),
        (
            Phrase::ListStatusBannedAsCommander,
            &format.banned_as_commander,
        ),
        (Phrase::ListStatusRestricted, &format.restricted),
        (Phrase::BansOnTrial, &format.trial),
    ]
    .into_iter()
    .find_map(|(said, entries)| {
        let entry = entries.iter().find(|entry| entry.index == Some(index))?;
        Some((said, entry))
    })?;
    let mut words = vec![named(format, lang).to_owned(), said.text(lang).to_owned()];
    words.extend(notes(entry, lang));
    words.push(Phrase::BansSource.fill(lang, &[&format.source.name]));
    Some(Mark {
        trial: said == Phrase::BansOnTrial,
        text: joined(&words),
    })
}

fn named(format: &FormatBans, lang: Lang) -> &str {
    let name = format_name(&format.key, lang);
    // A format this build has no word for has one in the answer.
    if name == format.key {
        &format.name
    } else {
        name
    }
}

fn called(name: &str, index: Option<u32>, here: &dyn Fn(u32) -> Option<String>) -> String {
    index.and_then(here).unwrap_or_else(|| name.to_owned())
}

/// Why a card is on the list and since when, as far as it is known.
fn notes(entry: &BanEntry, lang: Lang) -> Vec<String> {
    let group = match entry.group.as_deref() {
        Some("dexterity") => Phrase::BansDexterity.text(lang),
        Some("policy") => Phrase::BansPolicy.text(lang),
        Some("category") => Phrase::BansCategory.text(lang),
        _ => "",
    };
    vec![
        group.to_owned(),
        dated(entry.since.as_ref(), entry.seen.as_ref(), lang),
        entry.until.as_ref().map_or_else(String::new, |until| {
            Phrase::BansUntil.fill(lang, &[&day(until, lang)])
        }),
    ]
}

fn dated(since: Option<&String>, seen: Option<&String>, lang: Lang) -> String {
    match (since, seen) {
        (Some(since), _) => Phrase::BansSince.fill(lang, &[&day(since, lang)]),
        (None, Some(seen)) => Phrase::BansSeen.fill(lang, &[&day(seen, lang)]),
        (None, None) => String::new(),
    }
}

fn joined(words: &[String]) -> String {
    let said: Vec<&str> = words
        .iter()
        .map(String::as_str)
        .filter(|word| !word.is_empty())
        .collect();
    said.join(" \u{b7} ")
}

/// A day of the answer, `YYYY-MM-DD`, as the language writes one; anything
/// else as it came.
fn day(text: &str, lang: Lang) -> String {
    let read = |text: &str| {
        let mut parts = text.splitn(3, '-');
        let year: i32 = parts.next()?.parse().ok()?;
        let month: u8 = parts.next()?.parse().ok()?;
        let date: u8 = parts.next()?.parse().ok()?;
        time::Date::from_calendar_date(year, month.try_into().ok()?, date).ok()
    };
    read(text).map_or_else(
        || text.to_owned(),
        |date| {
            let (date, month, year) = (date.day(), date.month(), date.year());
            Phrase::BansDay.fill(
                lang,
                &[&date.to_string(), lang.month_name(month), &year.to_string()],
            )
        },
    )
}

#[cfg(test)]
mod tests;
