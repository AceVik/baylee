//! What the rules ask of a graveyard, read off the cards that ask it.
//!
//! A gauge stands only while a card that names it is in the player's sight,
//! and under the name that card prints: the client has no word of its own for
//! an ability word, and makes none up.

use super::super::group::kind_of;
use crate::deckbuilder::Group as Kind;
use baylee_core::types::TypeSet;
use baylee_view::PublicObject;

/// What is counted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Wants {
    /// This many cards (threshold, CR 702 has no rule for it: it is an
    /// ability word, 207.2c).
    Cards(usize),
    /// Cards of this many types (delirium).
    Types(usize),
    /// This many permanent cards (descend).
    Permanents(usize),
    /// This many instants and sorceries (spell mastery).
    Spells(usize),
    /// As many as there are, each paying for one mana (delve, CR 702.66a).
    Fuel,
    /// This many others beside the card itself (escape, CR 702.138a).
    Others(usize),
}

/// A gauge a card asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gauge {
    /// What the card calls it.
    pub name: String,
    /// What it counts, and how many it needs.
    pub wants: Wants,
}

/// What a line of a card that begins with the word needs.
type Reads = fn(&str) -> Option<Wants>;

/// The ability words and keywords a gauge stands for, as an English card
/// writes them at the start of a line.
const WORDS: [(&str, Reads); 7] = [
    ("Threshold", |_| Some(Wants::Cards(7))),
    ("Delirium", |_| Some(Wants::Types(4))),
    ("Descend 4", |_| Some(Wants::Permanents(4))),
    ("Descend 8", |_| Some(Wants::Permanents(8))),
    ("Spell mastery", |_| Some(Wants::Spells(2))),
    ("Delve", |_| Some(Wants::Fuel)),
    ("Escape", |line| others_in(line).map(Wants::Others)),
];

/// "Exile four other cards from your graveyard".
fn others_in(line: &str) -> Option<usize> {
    const NUMBERS: [&str; 10] = [
        "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
    ];
    let words: Vec<&str> = line.split_whitespace().collect();
    let at = words.windows(2).position(|pair| {
        pair[1] == "other" && NUMBERS.contains(&pair[0].to_ascii_lowercase().as_str())
    })?;
    let number = words[at].to_ascii_lowercase();
    NUMBERS
        .iter()
        .position(|word| *word == number)
        .map(|at| at + 1)
}

/// What stands before the dash, the bracket or the end of a line: the name a
/// card gives what follows.
fn name_of(line: &str) -> Option<&str> {
    let name = line
        .split(['\u{2014}', '\u{2013}', '(', '\u{ff08}'])
        .next()
        .unwrap_or(line)
        .trim();
    // A sentence is no name: that printing words it differently.
    (!name.is_empty() && name.chars().count() <= 32 && !name.contains(['.', ',', '\u{3002}']))
        .then_some(name)
}

/// The gauges a card asks for: `english` is its English text, and `shown` the
/// text the player reads. A gauge whose name the shown text does not give is
/// left out.
#[must_use]
pub fn asked_by(english: &str, shown: &str) -> Vec<Gauge> {
    let shown: Vec<&str> = shown.lines().collect();
    let same = english.lines().count() == shown.len();
    english
        .lines()
        .enumerate()
        .filter_map(|(at, line)| {
            let named = name_of(line)?;
            let wants = WORDS
                .iter()
                .find(|(word, _)| *word == named)
                .and_then(|(_, wants)| wants(line))?;
            let name = name_of(shown.get(at).filter(|_| same)?)?;
            Some(Gauge {
                name: name.to_owned(),
                wants,
            })
        })
        .collect()
}

/// How far a graveyard is towards what a gauge wants. For a card that must
/// have others beside it, one card in it is the card itself where it lies
/// there too.
#[must_use]
pub fn have(wants: Wants, graveyard: &[PublicObject], itself_there: bool) -> usize {
    match wants {
        Wants::Cards(_) | Wants::Fuel => graveyard.len(),
        Wants::Others(_) => graveyard.len() - usize::from(itself_there),
        Wants::Types(_) => TYPES
            .iter()
            .filter(|kind| graveyard.iter().any(|card| card.types.contains(**kind)))
            .count(),
        Wants::Permanents(_) => graveyard
            .iter()
            .filter(|card| {
                !matches!(
                    kind_of(card.types),
                    Kind::Instant | Kind::Sorcery | Kind::Other
                )
            })
            .count(),
        Wants::Spells(_) => graveyard
            .iter()
            .filter(|card| {
                card.types.contains(TypeSet::INSTANT) || card.types.contains(TypeSet::SORCERY)
            })
            .count(),
    }
}

/// The card types a graveyard can hold (CR 205.2a).
const TYPES: [TypeSet; 8] = [
    TypeSet::ARTIFACT,
    TypeSet::BATTLE,
    TypeSet::CREATURE,
    TypeSet::ENCHANTMENT,
    TypeSet::INSTANT,
    TypeSet::LAND,
    TypeSet::PLANESWALKER,
    TypeSet::SORCERY,
];

impl Wants {
    /// How many it needs, where it needs a number.
    #[must_use]
    pub const fn need(self) -> Option<usize> {
        match self {
            Self::Cards(need)
            | Self::Types(need)
            | Self::Permanents(need)
            | Self::Spells(need)
            | Self::Others(need) => Some(need),
            Self::Fuel => None,
        }
    }
}
