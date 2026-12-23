//! The part of the memory that outlives a game: what is remembered for a
//! deck or for always, with the account's other preferences
//! ([`crate::prefs::Preferences`]).
//!
//! A gateway and Central keep that object whole and read nothing in it, so
//! this needs nothing from a server. It is bounded for the same reason the
//! trigger orders are ([`MAX_KEPT`]): a gateway takes 16 KiB of preferences,
//! and everything else a player sets has to fit beside it. It is read one entry at a time: an entry
//! of a newer client is dropped rather than costing the player the rest.

use super::{Aim, Answer, Entry, Kills, Seen, Span, Subject};
use baylee_core::ids::CardIndex;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// How many entries are kept. The one that has gone longest without being
/// taught or used is given up first ([`Kept::used`]).
pub const MAX_KEPT: usize = 64;

/// A line used among the newest this many stays where it is: every move is a
/// save of the account's preferences.
const FRESH: usize = MAX_KEPT / 2;

/// The longest deck id worth keeping: a UUID with room to spare. A longer
/// one never came from a deck of ours.
const MAX_DECK: usize = 80;

/// The entries of the account, the newest or last used at the end.
#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct Kept(Vec<Entry>);

impl Kept {
    /// Every entry, the oldest first.
    pub fn entries(&self) -> impl DoubleEndedIterator<Item = &Entry> {
        self.0.iter()
    }

    /// How many there are.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether nothing is kept.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Adds an entry as the newest, in place of the line it renews.
    pub fn push(&mut self, entry: Entry) {
        self.0.retain(|e| !e.same_line(&entry));
        self.0.push(entry);
        if self.0.len() > MAX_KEPT {
            self.0.drain(..self.0.len() - MAX_KEPT);
        }
    }

    /// The memory has just answered from this line, so it is not the next to
    /// be given up. Answers whether anything moved.
    pub fn used(&mut self, entry: &Entry) -> bool {
        let Some(at) = self.0.iter().position(|e| e.same_line(entry)) else {
            return false;
        };
        if self.0.len() - at <= FRESH {
            return false;
        }
        self.0[at..].rotate_left(1);
        true
    }

    /// Keeps what `keep` says, and answers whether anything went.
    pub fn retain(&mut self, keep: impl FnMut(&Entry) -> bool) -> bool {
        let before = self.0.len();
        self.0.retain(keep);
        self.0.len() < before
    }

    /// Forgets everything.
    pub fn clear(&mut self) {
        self.0.clear();
    }

    /// Forgets the entry at this place of [`Self::entries`].
    pub fn forget_at(&mut self, at: usize) {
        if at < self.0.len() {
            self.0.remove(at);
        }
    }

    /// Takes over what a client from before this store kept as "always yes",
    /// "always no" and "always pass". They were said without a question, as
    /// one from the stack panel is, and ask where that one asks.
    pub fn adopt(&mut self, orders: &mut Vec<crate::automation::AbilityOrder>) {
        for order in orders.drain(..) {
            self.push(Entry {
                answer: order.answer.map(|answer| {
                    if answer.as_bool() {
                        Answer::Yes
                    } else {
                        Answer::No
                    }
                }),
                pass: order.pass,
                ..Entry::empty(Subject::Card(order.ability), Span::Always)
            });
        }
    }
}

/// One entry as it is written: short names, because all of them travel
/// with every save of the preferences.
#[derive(Serialize, Deserialize)]
struct Written {
    /// The ability.
    k: String,
    /// The deck; absent for always.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    d: Option<String>,
    /// The answer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    a: Option<String>,
    /// Pass.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    p: bool,
    /// What was seen, a letter each.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    s: String,
}

fn answer_text(answer: Answer) -> Option<String> {
    Some(match answer {
        Answer::Yes => "yes".into(),
        Answer::No => "no".into(),
        Answer::Aim(Aim::Myself) => "me".into(),
        Answer::Aim(Aim::OnlyOpponent) => "opponent".into(),
        Answer::Aim(Aim::Card { card, mine }) => {
            format!("{}:{}", if mine { "mine" } else { "theirs" }, card.get())
        }
        Answer::Aim(Aim::Seat(_) | Aim::Object(_)) => return None,
    })
}

fn answer_of(text: &str) -> Option<Answer> {
    Some(match text {
        "yes" => Answer::Yes,
        "no" => Answer::No,
        "me" => Answer::Aim(Aim::Myself),
        "opponent" => Answer::Aim(Aim::OnlyOpponent),
        other => {
            let (side, card) = other.split_once(':')?;
            let mine = match side {
                "mine" => true,
                "theirs" => false,
                _ => return None,
            };
            Answer::Aim(Aim::Card {
                card: CardIndex::new(card.parse().ok()?),
                mine,
            })
        }
    })
}

impl From<&Entry> for Written {
    fn from(entry: &Entry) -> Self {
        let mut s = String::new();
        match entry.seen.kills {
            Kills::No => {}
            Kills::Yes => s.push('k'),
            Kills::Either => s.push('e'),
        }
        if entry.seen.opposed {
            s.push('o');
        }
        Self {
            k: entry.subject.to_string(),
            d: entry.deck.clone(),
            a: entry.answer.and_then(answer_text),
            p: entry.pass,
            s,
        }
    }
}

impl Written {
    fn entry(self) -> Option<Entry> {
        let subject = self.k.parse().ok()?;
        let answer = match self.a {
            Some(text) => Some(answer_of(&text)?),
            None => None,
        };
        if (answer.is_none() && !self.p) || self.d.as_ref().is_some_and(|d| d.len() > MAX_DECK) {
            return None;
        }
        let kills = if self.s.contains('e') {
            Kills::Either
        } else if self.s.contains('k') {
            Kills::Yes
        } else {
            Kills::No
        };
        Some(Entry {
            span: if self.d.is_some() {
                Span::Deck
            } else {
                Span::Always
            },
            deck: self.d,
            answer,
            pass: self.p,
            seen: Seen {
                kills,
                opposed: self.s.contains('o'),
                of: None,
            },
            ..Entry::empty(subject, Span::Always)
        })
    }
}

impl Serialize for Kept {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.0.iter().map(Written::from))
    }
}

impl<'de> Deserialize<'de> for Kept {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let rows = Vec::<serde_json::Value>::deserialize(deserializer)?;
        let mut kept = Self::default();
        for row in rows {
            if let Some(entry) = serde_json::from_value::<Written>(row)
                .ok()
                .and_then(Written::entry)
            {
                kept.push(entry);
            }
        }
        Ok(kept)
    }
}
