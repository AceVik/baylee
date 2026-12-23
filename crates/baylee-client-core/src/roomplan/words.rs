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
use crate::assistant::steps::{
    Chair, Earlier, MAX_NAMED, Past, Picture, Step, StepsAsk, Who, freed,
};
use crate::assistant::{MAX_NAME_CHARS, TableLoops};
use baylee_core::preset::{AIProfile, LoopPolicy};
use ordinary::Ordinary;
use std::cmp::Reverse;
use std::ops::Range;

mod ordinary;
pub use ordinary::speaks_of_a_password;

/// What the numbers in a picture stand for, by id, in its order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Names {
    /// Decks.
    pub decks: Vec<String>,
    /// Ban lists.
    pub lists: Vec<String>,
    /// The gateway's models.
    pub models: Vec<String>,
    /// What the host wrote that is a player's name and something else as
    /// well: it was taken for no name, and the host is told.
    pub unsure: Vec<String>,
}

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
        || (word_len >= 4 || word_len == 3 && name_len <= 6) && name.starts_with(word)
    {
        Some(Sure::Part)
    } else if word_len >= 5 && name_len >= 5 && near(word, name) {
        Some(Sure::Slip)
    } else {
        None
    }
}

/// A place in a sentence that may name somebody.
#[derive(Clone)]
struct Place {
    sure: Sure,
    at: Range<usize>,
}

impl Place {
    /// All of a name goes before a part of one, and more of it before less.
    fn rank(&self) -> (Sure, Reverse<usize>) {
        (self.sure, Reverse(self.at.len()))
    }

    fn meets(&self, other: &Self) -> bool {
        self.at.start < other.at.end && other.at.start < self.at.end
    }
}

/// Every place where a sentence names a person called `name`. The second
/// list is where it says all of the name and that is an ordinary word, which
/// names nobody.
fn places(text: &str, words: &[Word], name: &str, ordinary: &Ordinary) -> (Vec<Place>, Vec<Place>) {
    // Names are shown with a number after them where the name is not alone.
    let name = name.split('#').next().unwrap_or(name).trim().to_lowercase();
    let parts = self::words(&name);
    let mut found = Vec::new();
    if parts.is_empty() {
        return (found, Vec::new());
    }
    let whole: Vec<&str> = parts.iter().map(|word| word.plain.as_str()).collect();
    let mut add = |sure, at: Range<usize>| {
        let place = Place { sure, at };
        if !found.iter().any(|known: &Place| known.meets(&place)) {
            found.push(place);
        }
    };
    for part in words.windows(whole.len()) {
        if part
            .iter()
            .zip(&whole)
            .all(|(word, name)| word.plain == *name)
        {
            add(Sure::Whole, part[0].at.start..part[part.len() - 1].at.end);
        }
    }
    // Writing without spaces has no words to compare.
    if name.chars().any(ordinary::unspaced) && name.chars().nth(1).is_some() {
        for (at, _) in text.match_indices(&name) {
            add(Sure::Whole, at..at + name.len());
        }
    }
    if whole.iter().all(|word| ordinary.word(word)) {
        return (Vec::new(), found);
    }
    if let Some(telling) = whole.iter().find(|word| !ordinary.word(word)) {
        for word in words.iter().filter(|word| !ordinary.word(&word.plain)) {
            if let Some(sure) = word_is(&word.plain, telling) {
                add(sure.max(Sure::Part), word.at.clone());
            }
        }
    }
    (found, Vec::new())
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
fn title(words: &[Word], name: &str, ordinary: &Ordinary) -> Option<(usize, bool, Range<usize>)> {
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
                .any(|word| word.chars().count() >= 4 && !ordinary.listed(word));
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
    ordinary: &Ordinary,
    list: &(impl Iterator<Item = (&'a str, &'a str, bool)> + Clone),
) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = Vec::new();
    for prompt in prompts {
        let words = words(prompt);
        let mut hits: Vec<(Range<usize>, bool, bool, &str)> = list
            .clone()
            .filter_map(|(id, name, first)| {
                let (_, whole, at) = title(&words, name, ordinary)?;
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

/// The people the words name: for each chair the piece of the words, and
/// what was taken for no name although somebody has it. Somebody called by
/// all of their name is meant before somebody whose name only begins so; a
/// piece that fits two people alike names neither.
fn people(
    prompts: &[String],
    table: &Table,
    ordinary: &Ordinary,
) -> (Vec<Option<String>>, Vec<String>) {
    let mut called: Vec<Option<(Sure, String)>> = vec![None; table.chairs.len()];
    let mut unsure: Vec<String> = Vec::new();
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
        let mut hits: Vec<(usize, Place)> = Vec::new();
        let mut doubts: Vec<Place> = Vec::new();
        let people = table.chairs.iter().enumerate();
        for (at, chair) in people.filter(|(_, chair)| chair.kind == Kind::Person) {
            let (found, plain) = places(text, &words, &chair.name, ordinary);
            hits.extend(found.into_iter().map(|place| (at, place)));
            doubts.extend(plain);
        }
        for (at, place) in &hits {
            let rival = hits
                .iter()
                .filter(|(other, theirs)| other != at && theirs.meets(place))
                .map(|(_, theirs)| theirs.rank())
                .min();
            if rival.is_some_and(|rival| rival < place.rank()) {
                continue;
            }
            if rival == Some(place.rank()) {
                doubts.push(place.clone());
            } else if short(&place.at)
                && called[*at]
                    .as_ref()
                    .is_none_or(|(known, _)| place.sure < *known)
                && let Some(piece) = prompt.get(place.at.clone())
            {
                called[*at] = Some((place.sure, piece.to_owned()));
            }
        }
        doubts.sort_by_key(|place| place.at.start);
        for piece in doubts
            .iter()
            .filter(|place| short(&place.at))
            .filter_map(|place| prompt.get(place.at.clone()))
        {
            let same = |known: &String| known.to_lowercase() == piece.to_lowercase();
            if unsure.len() < 3 && !unsure.iter().any(same) {
                unsure.push(piece.to_owned());
            }
        }
    }
    let called = called.into_iter();
    (
        called.map(|found| found.map(|(_, piece)| piece)).collect(),
        unsure,
    )
}

/// The room for the model, and what its lists stand for here. `prompts` are
/// all the host's sentences the ask holds.
#[must_use]
pub fn picture(table: &Table, facts: &Facts, prompts: &[String]) -> (Picture, Names) {
    let ordinary = Ordinary::of(facts.lang);
    let (called, unsure) = people(prompts, table, &ordinary);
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
    let decks = facts.decks.iter();
    let decks = decks.map(|deck| (&*deck.id, &*deck.name, deck.own));
    let decks = titles(prompts, &ordinary, &decks);
    let lists = facts.lists.iter();
    let lists = lists.map(|list| (&*list.id, &*list.name, true));
    let lists = titles(prompts, &ordinary, &lists);
    let models = facts.models.iter();
    let models = models.map(|(id, name)| (&**id, &**name, true));
    let models = titles(prompts, &ordinary, &models);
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
            unsure,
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
        let mut steps: Vec<Past> = earlier
            .steps
            .into_iter()
            .filter_map(|mut past| {
                past.step = renumber(past.step, before.names(), &names)?;
                Some(past)
            })
            .collect();
        // Whose chair it is may have changed since.
        let freed = freed(steps.iter().map(|past| &past.step));
        steps.retain(|past| past.step.misplaced(&room, &freed).next().is_none());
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
