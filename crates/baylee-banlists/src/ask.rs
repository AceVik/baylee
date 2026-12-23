//! What Central's assistant is asked about a page this reader does not
//! understand, and what of its answer is believed.
//!
//! The answer is as untrusted as the page: a page can be written to talk to a
//! language model. So every name in it has to stand in the page word for word
//! and be a card, every entry of the page has to be accounted for, and the
//! list passes [`List::follows`] like any other. The assistant can only read
//! what is there; it cannot add to it or leave anything out unseen.

use crate::council::{ANNOUNCED_STEP, Change, Group, List, Refused, Ruling, STEP, category, day};
use crate::names;
use crate::page::{Line, written};
use serde::{Deserialize, Serialize};
use time::{Date, Duration};

/// The most bytes of a page's text in a question.
pub const MAX_TEXT: usize = 24_576;
/// The largest answer read.
pub const MAX_ANSWER: usize = 16 * 1024;
/// Entries of the page quoted to the administrators.
const QUOTED: usize = 5;

/// `POST /v1/assistant/ban-list`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Question {
    /// Which format's list the page holds.
    pub format: String,
    /// The page's address.
    pub source: String,
    /// The day it was read.
    pub read: String,
    /// Its section, a line a heading, entry or paragraph.
    pub text: String,
}

/// What it answers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub enum Answer {
    /// The list it read.
    List(Read),
    /// There is none, or it is not sure.
    Unreadable(Unreadable),
}

/// Why it read no list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Unreadable {
    /// The text holds none.
    NoList,
    /// It can be read in more than one way.
    Unsure,
}

/// A list as the assistant read it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Read {
    /// Cards out of every deck.
    pub banned: Vec<Banned>,
    /// Cards allowed for a while.
    pub trial: Vec<OnTrial>,
    /// The categories the page bans.
    pub categories: Vec<Category>,
    /// The day the list takes force, where the page names one.
    pub effective: Option<String>,
    /// The page's own sentence that announces many changes at once.
    pub many: Option<String>,
}

/// A banned card.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Banned {
    /// Its name as the page writes it.
    pub name: String,
    /// The heading it stands under.
    pub group: Group,
}

/// A card on trial.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OnTrial {
    /// Its name as the page writes it.
    pub name: String,
    /// The first day.
    pub from: String,
    /// The last.
    pub until: String,
}

/// A category of cards.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    /// Cards for ante.
    Ante,
    /// Conspiracies.
    Conspiracy,
    /// Stickers and Attractions.
    StickersAttractions,
}

/// A list the assistant read and this crate believes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Believed {
    /// The list.
    pub list: List,
    /// How it differs from the one in force.
    pub changes: Vec<Change>,
    /// The day it takes force, where the page names one.
    pub effective: Option<Date>,
}

/// The question about a page's `section`; `None` where it does not fit, and
/// then nobody is asked: half a list reads as many cards allowed.
#[must_use]
pub fn question(section: &[Line], source: &str, read: Date) -> Option<Question> {
    let whole = written(section, usize::MAX);
    if whole.is_empty() || whole.len() > MAX_TEXT {
        return None;
    }
    Some(Question {
        format: "highlander".to_owned(),
        source: source.to_owned(),
        read: read.to_string(),
        text: whole,
    })
}

/// What of `answer` to `question` may follow `old` on `today`.
///
/// # Errors
/// Why it is not believed.
pub fn believe(
    answer: Answer,
    question: &Question,
    old: &List,
    today: Date,
) -> Result<Believed, Refused> {
    let refused = |why: String| Err(Refused(format!("the assistant: {why}")));
    let read = match answer {
        Answer::List(read) => read,
        Answer::Unreadable(Unreadable::NoList) => return refused("the page holds no list".into()),
        Answer::Unreadable(Unreadable::Unsure) => {
            return refused("the page can be read in more than one way".into());
        }
    };
    let text = question.text.as_str();
    let mut list = List::default();
    let rulings = read
        .banned
        .iter()
        .map(|card| Ok((&card.name, Ruling::Banned { group: card.group })))
        .chain(
            read.trial
                .iter()
                .map(|card| match (day(&card.from), day(&card.until)) {
                    (Some(from), Some(until)) => Ok((&card.name, Ruling::Trial { from, until })),
                    _ => Err(Refused("the assistant: a trial has no days".into())),
                }),
        );
    let mut named = Vec::new();
    for ruling in rulings {
        let (name, ruling) = ruling?;
        if !stands_in(name, text) {
            // Not quoted: it is the model's word and not the page's.
            return refused("it names a card the page does not".into());
        }
        list.put(name, ruling)?;
        named.push(name.as_str());
    }
    let mut categories = read.categories.clone();
    categories.sort_unstable();
    categories.dedup();
    if categories
        != [
            Category::Ante,
            Category::Conspiracy,
            Category::StickersAttractions,
        ]
    {
        return refused("the page does not name the three categories".into());
    }
    let left = unaccounted(text, &named);
    if !left.is_empty() {
        let more = left.len().saturating_sub(QUOTED);
        let shown: Vec<String> = left
            .iter()
            .take(QUOTED)
            .map(|line| line.chars().take(60).collect())
            .collect();
        let more = if more > 0 {
            format!(" and {more} more")
        } else {
            String::new()
        };
        return refused(format!("it leaves entries out: {}{more}", shown.join("; ")));
    }
    let announced = read
        .many
        .as_deref()
        .is_some_and(|said| said.split_whitespace().count() >= 4 && text.contains(said));
    let step = if announced { ANNOUNCED_STEP } else { STEP };
    let changes = list.follows(old, today, step)?;
    let effective = match read.effective.as_deref() {
        None => None,
        Some(said) => match day(said) {
            Some(from) if (from - today).abs() < Duration::days(366) => Some(from),
            _ => return refused("the day it takes force is not plausible".into()),
        },
    };
    Ok(Believed {
        list,
        changes,
        effective,
    })
}

/// Whether `name` stands in `text` as words of their own.
fn stands_in(name: &str, text: &str) -> bool {
    let inside = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    !name.trim().is_empty()
        && text.match_indices(name).any(|(at, found)| {
            !inside(text[..at].chars().next_back())
                && !inside(text[at + found.len()..].chars().next())
        })
}

/// The page's entries that are neither a named card nor one of the three
/// categories, one entry each.
fn unaccounted<'a>(text: &'a str, named: &[&str]) -> Vec<&'a str> {
    let mut categories = [false; 3];
    text.lines()
        .filter_map(|line| line.strip_prefix("- "))
        .filter(|entry| {
            let card = names::card(entry.trim_start_matches('*').trim());
            let listed = card.is_some_and(|card| {
                named
                    .iter()
                    .any(|name| names::card(name).is_some_and(|n| n.oracle_id == card.oracle_id))
            });
            if listed || (card.is_none() && named.iter().any(|name| stands_in(name, entry))) {
                return false;
            }
            // There is a card called Conspiracy: the word by itself is the
            // category, once, and a longer name that holds it is a card.
            let word = card.is_none() || !entry.trim().contains(' ');
            match category(entry) {
                Some(at) if word && !categories[at] => {
                    categories[at] = true;
                    false
                }
                _ => true,
            }
        })
        .collect()
}

#[cfg(all(test, feature = "compiled"))]
mod tests;
