//! What of the room goes to the model: its numbers, and of its names only
//! those the host wrote.
//!
//! The host's words are looked up here, among the people at the table, the
//! decks, the ban lists and the models this client knows. What is sent is the
//! piece of the sentence that matched, never the name it matched: a player
//! who calls themselves an order stays in this client.

use super::lines::Facts;
use super::proposal::{Proposal, game_of};
use super::table::{Kind, LEVEL, Table};
use crate::assistant::Ask;
use crate::assistant::steps::{Chair, Earlier, MAX_NAMED, Picture, Step, StepsAsk, Who};
use crate::assistant::{MAX_NAME_CHARS, TableLoops};
use baylee_core::preset::{AIProfile, LoopPolicy};
use std::ops::Range;

/// What the numbers in a picture stand for, by id, in its order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Names {
    /// Decks.
    pub decks: Vec<String>,
    /// Ban lists.
    pub lists: Vec<String>,
    /// The gateway's models.
    pub models: Vec<String>,
}

/// How a password is called in the client's languages, by a part of the word.
const PASSWORDS: &[&str] = &[
    "password",
    "passwor",
    "passwort",
    "kennwort",
    "passcode",
    "contraseñ",
    "contrasen",
    "mot de passe",
    "motdepasse",
    "parola d'ordine",
    "senha",
    "парол",
    "パスワード",
    "暗証",
    "비밀번호",
    "패스워드",
    "암호",
    "密码",
    "密碼",
    "口令",
];

/// Whether a sentence speaks of a password. Such a sentence is not sent: the
/// password might stand in it.
#[must_use]
pub fn speaks_of_a_password(words: &str) -> bool {
    let words = words.to_lowercase();
    PASSWORDS.iter().any(|part| words.contains(part))
}

/// Words that name a thing of the room and nobody in it. A player called
/// one of these is meant only where they are called by all of their name.
const COMMON: &[&str] = &[
    "player",
    "players",
    "spieler",
    "team",
    "teams",
    "seat",
    "seats",
    "platz",
    "plätze",
    "chair",
    "host",
    "gast",
    "guest",
    "table",
    "tisch",
    "room",
    "raum",
    "deck",
    "decks",
    "commander",
    "duel",
    "the",
    "and",
    "und",
    "der",
    "die",
];

/// Central takes a name of at most so many letters.
fn short(piece: &Range<usize>) -> bool {
    piece.len() <= MAX_NAME_CHARS
}

/// A word of a sentence and where it stands.
struct Word {
    at: Range<usize>,
    /// Lower case, for comparing.
    plain: String,
}

fn words(text: &str) -> Vec<Word> {
    let mut all = Vec::new();
    let mut start = None;
    let ends = text.char_indices().chain([(text.len(), ' ')]);
    for (at, c) in ends {
        match (c.is_alphanumeric(), start) {
            (true, None) => start = Some(at),
            (false, Some(from)) => {
                all.push(Word {
                    at: from..at,
                    plain: text[from..at].to_lowercase(),
                });
                start = None;
            }
            _ => {}
        }
    }
    all
}

/// How surely a piece of the words is a name; less is surer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Sure {
    /// All of it.
    Whole,
    /// With an ending ("Ben's", "Bens") or the start of it.
    Part,
    /// With a slip of one letter.
    Slip,
}

fn near(a: &str, b: &str) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    if a.len().abs_diff(b.len()) > 1 {
        return false;
    }
    let same = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let (a, b) = (&a[same..], &b[same..]);
    a.is_empty() || b.is_empty() || a[1..] == b[1..] || a[1..] == *b || *a == b[1..]
}

fn word_is(word: &str, name: &str) -> Option<Sure> {
    let (word_len, name_len) = (word.chars().count(), name.chars().count());
    if word == name {
        Some(Sure::Whole)
    } else if name_len >= 3 && word.starts_with(name) && word_len <= name_len + 2
        || word_len >= 3 && name.starts_with(word)
    {
        Some(Sure::Part)
    } else if word_len >= 5 && name_len >= 5 && near(word, name) {
        Some(Sure::Slip)
    } else {
        None
    }
}

/// Where `text` names a person called `name`, and how surely.
fn person(text: &str, words: &[Word], name: &str) -> Option<(Sure, Range<usize>)> {
    // Names are shown with a number after them where the name is not alone.
    let name = name.split('#').next().unwrap_or(name).trim().to_lowercase();
    if name.is_empty() {
        return None;
    }
    let parts = self::words(&name);
    if let Some(at) = run(
        words,
        &parts.iter().map(|w| w.plain.as_str()).collect::<Vec<_>>(),
    ) {
        return Some((Sure::Whole, at));
    }
    // Writing without spaces has no words to compare.
    if !name.is_ascii()
        && name.chars().count() >= 2
        && let Some(at) = text.find(&name)
    {
        return Some((Sure::Whole, at..at + name.len()));
    }
    let first = parts.first()?;
    words
        .iter()
        .filter(|word| !COMMON.contains(&word.plain.as_str()))
        .filter_map(|word| Some((word_is(&word.plain, &first.plain)?, word.at.clone())))
        .min_by_key(|(sure, at)| (*sure, at.start))
}

/// Where the words hold `name` word by word.
fn run(words: &[Word], name: &[&str]) -> Option<Range<usize>> {
    if name.is_empty() {
        return None;
    }
    words.windows(name.len()).find_map(|part| {
        part.iter()
            .zip(name)
            .all(|(word, name)| word.plain == *name)
            .then(|| part[0].at.start..part[part.len() - 1].at.end)
    })
}

/// The longest run of the words that stands in `name`, with how many letters
/// it has and whether it is all of the name. Words that every name has do
/// not count alone.
fn title(words: &[Word], name: &str) -> Option<(usize, bool, Range<usize>)> {
    let parts = self::words(&name.to_lowercase());
    let mut best: Option<(usize, bool, Range<usize>)> = None;
    for from in 0..words.len() {
        for to in from + 1..=words.len() {
            let wanted: Vec<&str> = words[from..to].iter().map(|w| w.plain.as_str()).collect();
            if run(&parts, &wanted).is_none() {
                break;
            }
            let whole = wanted.len() == parts.len();
            let telling = wanted
                .iter()
                .any(|word| word.chars().count() >= 4 && !COMMON.contains(word));
            let letters = wanted.iter().map(|word| word.chars().count()).sum();
            if (whole || telling) && best.as_ref().is_none_or(|(most, ..)| letters > *most) {
                best = Some((letters, whole, words[from].at.start..words[to - 1].at.end));
            }
        }
    }
    best
}

/// The things of a list the words name: for each place in the words the one
/// that fits it best, in the order of the words.
fn titles<'a>(
    prompts: &[String],
    list: impl Iterator<Item = (&'a str, &'a str, bool)> + Clone,
) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = Vec::new();
    for prompt in prompts {
        let words = words(prompt);
        let mut hits: Vec<(Range<usize>, bool, bool, &str)> = list
            .clone()
            .filter_map(|(id, name, first)| {
                let (_, whole, at) = title(&words, name)?;
                Some((at, whole, first, id))
            })
            .collect();
        hits.retain(|(at, ..)| short(at));
        // Longer pieces first, then whole names, then the ones that come
        // first anyway.
        hits.sort_by_key(|(at, whole, first, _)| (usize::MAX - at.len(), !whole, !first));
        let mut taken: Vec<(Range<usize>, &str)> = Vec::new();
        for (at, _, _, id) in hits {
            let free = taken
                .iter()
                .all(|(other, _)| at.end <= other.start || other.end <= at.start);
            if free {
                taken.push((at, id));
            }
        }
        taken.sort_by_key(|(at, _)| at.start);
        for (at, id) in taken {
            if !found.iter().any(|(_, known)| known == id) && found.len() < MAX_NAMED {
                found.push((prompt[at].to_owned(), id.to_owned()));
            }
        }
    }
    found
}

/// The people the words name: for each chair the piece of the words. Somebody
/// called by all of their name is meant before somebody whose name only
/// begins so.
fn people(prompts: &[String], table: &Table) -> Vec<Option<String>> {
    let mut called: Vec<Option<(Sure, String)>> = vec![None; table.chairs.len()];
    for prompt in prompts {
        let words = words(prompt);
        let lower = prompt.to_lowercase();
        // Lower case may move the letters of a few writings; those are then
        // only found word by word.
        let text = if lower.len() == prompt.len() {
            &*lower
        } else {
            ""
        };
        let mut hits: Vec<(usize, Sure, Range<usize>)> = table
            .chairs
            .iter()
            .enumerate()
            .filter(|(_, chair)| chair.kind == Kind::Person)
            .filter_map(|(at, chair)| {
                let (sure, piece) = person(text, &words, &chair.name)?;
                Some((at, sure, piece))
            })
            .collect();
        let surest = |piece: &Range<usize>, hits: &[(usize, Sure, Range<usize>)]| {
            hits.iter()
                .filter(|(_, _, other)| other.start < piece.end && piece.start < other.end)
                .map(|(_, sure, _)| *sure)
                .min()
        };
        let all = hits.clone();
        hits.retain(|(_, sure, piece)| surest(piece, &all) == Some(*sure));
        hits.retain(|(_, _, piece)| short(piece));
        for (at, sure, piece) in hits {
            if called[at].as_ref().is_none_or(|(known, _)| sure < *known)
                && let Some(piece) = prompt.get(piece)
            {
                called[at] = Some((sure, piece.to_owned()));
            }
        }
    }
    called
        .into_iter()
        .map(|found| found.map(|(_, piece)| piece))
        .collect()
}

/// The room for the model, and what its lists stand for here. `prompts` are
/// all the host's sentences the ask holds.
#[must_use]
pub fn picture(table: &Table, facts: &Facts, prompts: &[String]) -> (Picture, Names) {
    let called = people(prompts, table);
    let levels: Vec<String> = AIProfile::NAMED
        .iter()
        .map(|(key, _)| (*key).to_owned())
        .collect();
    let chairs = table
        .chairs
        .iter()
        .zip(called)
        .enumerate()
        .map(|(at, (chair, called))| {
            let start = table.setup.seats.get(at);
            Chair {
                who: match chair.kind {
                    Kind::Person if chair.you => Who::Host,
                    Kind::Person => Who::Person,
                    Kind::House => Who::HouseAi,
                    Kind::Model => Who::Model,
                    Kind::Nobody => Who::Nobody,
                },
                called,
                team: chair.team,
                fixed: table.pinned(u8::try_from(at).unwrap_or(u8::MAX)),
                ready: chair.ready,
                deck: chair.deck,
                level: (chair.kind == Kind::House)
                    .then(|| {
                        let level = chair.level.as_deref().unwrap_or(LEVEL);
                        let at = levels.iter().position(|key| key == level)?;
                        u8::try_from(at).ok()
                    })
                    .flatten(),
                life: start
                    .and_then(|start| start.life)
                    .and_then(|life| u16::try_from(life).ok()),
                cards: start
                    .and_then(|start| u8::try_from(start.permanents.len()).ok())
                    .unwrap_or(0),
            }
        })
        .collect();
    let decks = titles(
        prompts,
        facts
            .decks
            .iter()
            .map(|deck| (&*deck.id, &*deck.name, deck.own)),
    );
    let lists = titles(
        prompts,
        facts.lists.iter().map(|(id, name)| (&**id, &**name, true)),
    );
    let models = titles(
        prompts,
        facts.models.iter().map(|(id, name)| (&**id, &**name, true)),
    );
    let split =
        |found: Vec<(String, String)>| -> (Vec<String>, Vec<String>) { found.into_iter().unzip() };
    let (deck_words, deck_ids) = split(decks);
    let (list_words, list_ids) = split(lists);
    let (model_words, model_ids) = split(models);
    let picture = Picture {
        chairs,
        game: game_of(table),
        life: u16::try_from(table.setup.starting_life).unwrap_or(40),
        mulligans: table.setup.free_mulligans,
        loops: table.setup.loop_policy.map(|policy| match policy {
            LoopPolicy::Off => TableLoops::Off,
            LoopPolicy::RunOnceThenBreak => TableLoops::Break,
            LoopPolicy::CompRulesDraw => TableLoops::Draw,
        }),
        ban_list: table.list.is_some(),
        levels,
        decks: deck_words,
        ban_lists: list_words,
        models: model_words,
    };
    (
        picture,
        Names {
            decks: deck_ids,
            lists: list_ids,
            models: model_ids,
        },
    )
}

/// The ask for `words` about this room, and what the lists of its picture
/// stand for. The proposal the words follow goes along with what became of
/// it, as long as its numbers still mean the same.
#[must_use]
pub fn ask(
    words: &str,
    table: &Table,
    facts: &Facts,
    after: Option<(&Proposal, bool)>,
) -> (StepsAsk, Names) {
    if let Some((before, refused)) = after
        && let Some(earlier) = before.earlier(refused)
    {
        let mut prompts = earlier.prompts.clone();
        prompts.push(words.to_owned());
        let (room, names) = picture(table, facts, &prompts);
        let steps = earlier
            .steps
            .into_iter()
            .filter_map(|mut past| {
                past.step = renumber(past.step, before.names(), &names)?;
                Some(past)
            })
            .collect();
        let mut ask = StepsAsk {
            prompt: words.to_owned(),
            room,
            earlier: Some(Earlier { steps, ..earlier }),
        };
        // A sentence too old to be told takes its steps with it.
        ask.trim();
        if Ask::RoomSteps(ask.clone()).check().is_ok() {
            return (ask, names);
        }
    }
    let (room, names) = picture(table, facts, &[words.to_owned()]);
    let ask = StepsAsk {
        prompt: words.to_owned(),
        room,
        earlier: None,
    };
    (ask, names)
}

/// A step of the last answer with its places in the lists of the next ask.
fn renumber(mut step: Step, before: &Names, now: &Names) -> Option<Step> {
    let place = |at: u8, from: &[String], to: &[String]| {
        let id = from.get(usize::from(at).checked_sub(1)?)?;
        u8::try_from(to.iter().position(|new| new == id)? + 1).ok()
    };
    match &mut step {
        Step::Decks { named, .. } => {
            *named = named
                .iter()
                .map(|at| place(*at, &before.decks, &now.decks))
                .collect::<Option<_>>()?;
        }
        Step::BanList { list: Some(at) } => *at = place(*at, &before.lists, &now.lists)?,
        Step::Model {
            model: Some(at), ..
        } => *at = place(*at, &before.models, &now.models)?,
        _ => {}
    }
    Some(step)
}
