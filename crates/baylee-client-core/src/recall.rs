//! What the client remembers of a player's answers to their triggers, and
//! when it may give one of them again (`docs/client/triggers.md` §"What
//! the client remembers").
//!
//! One store for every kind of answer an ability asks for: yes, no, "don't"
//! where a target is optional, the target itself, and "pass while it is on
//! top of the stack". Each is filed under the ability ([`Subject`]) and for
//! as long as the player said ([`Span`]): this turn, this game, this deck,
//! always. The order of simultaneous triggers is the other memory
//! (`triggerorder::memory`), because it is about pairs; the player sees both
//! in one list.
//!
//! The rules that keep the player in charge:
//!
//! - **The client answers, never the engine.** An engine's standing answer
//!   fires before anybody has seen the question, so it can neither look at
//!   what the answer would do now nor be stopped. The only policy the engine
//!   is given is the pass.
//! - **An answer is given again only where it means what it meant**
//!   ([`verdict`]). A target that is gone, one that is on the player's own
//!   side now, a hit that kills or no longer does, an opponent's object on
//!   the stack that was not there: the question is asked, with the old
//!   answer picked and the reason said. Confirming it there says it for this
//!   once ([`Entry::confirmed`]).
//! - **Nothing is remembered that was not asked for**, and an exception is
//!   only an exception: another answer, given while the memory asks, leaves
//!   the memory as it is.

pub mod kept;
pub mod mays;
pub mod responses;
pub mod run;
#[cfg(test)]
mod tests;
pub mod verdict;
pub mod words;

pub use crate::triggerorder::TriggerKey as Subject;
pub use kept::Kept;

use baylee_core::ids::{AbilityRef, CardIndex, ObjectId, PlayerId};

/// Whether the ability asks for a target as it goes on the stack, where a
/// "yes" is the target itself.
#[must_use]
pub fn asks_for_target(subject: Subject) -> bool {
    matches!(
        crate::triggerorder::facts::ability(subject),
        Some(baylee_cards::dsl::AbilityDef::Triggered {
            targets: Some(_),
            ..
        })
    )
}

/// How long an answer is remembered, the shortest first.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Span {
    /// Until this turn ends.
    Turn,
    /// Until this game ends.
    Game,
    /// Whenever this deck is played.
    Deck,
    /// In every game.
    Always,
}

impl Span {
    /// Every span, in the order the "remember" chip offers them.
    pub const ALL: [Self; 4] = [Self::Turn, Self::Game, Self::Deck, Self::Always];

    /// Whether it outlives the game, so it is kept with the account.
    #[must_use]
    pub const fn lasts(self) -> bool {
        matches!(self, Self::Deck | Self::Always)
    }

    /// The next one a press on the chip offers, "off" after the last of
    /// those that make sense here ([`verdict::Situation::spans`]).
    #[must_use]
    pub fn after(now: Option<Self>, offered: &[Self]) -> Option<Self> {
        offered
            .iter()
            .copied()
            .find(|span| now.is_none_or(|now| *span > now))
    }
}

/// Where a remembered target points.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Aim {
    /// This seat, in this game.
    Seat(PlayerId),
    /// This object, in this game.
    Object(ObjectId),
    /// The player themselves.
    Myself,
    /// The opponent, while there is only one to aim at.
    OnlyOpponent,
    /// A permanent of this card, the player's own or an opponent's, while
    /// there is only one to aim at.
    Card {
        /// Which card.
        card: CardIndex,
        /// Whether on the player's own side.
        mine: bool,
    },
}

impl Aim {
    /// Whether it names something that means the same in another game.
    #[must_use]
    pub const fn lasts(self) -> bool {
        !matches!(self, Self::Seat(_) | Self::Object(_))
    }
}

/// A remembered answer.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Answer {
    /// "Yes" to a may.
    Yes,
    /// "No" to a may, and no target where one is optional.
    No,
    /// This target.
    Aim(Aim),
}

/// Whether the answer cost somebody the game when it was given.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Kills {
    /// It did not.
    #[default]
    No,
    /// It did.
    Yes,
    /// The player has answered both ways round.
    Either,
}

impl Kills {
    /// Whether the answer was given in a situation like this one.
    #[must_use]
    pub const fn covers(self, kills: bool) -> bool {
        match self {
            Self::No => !kills,
            Self::Yes => kills,
            Self::Either => true,
        }
    }
}

/// What was true when the answer was given: what may not change unasked.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Seen {
    /// Whether it cost somebody the game.
    pub kills: Kills,
    /// Whether an opponent had something on the stack, or had answered.
    pub opposed: bool,
    /// Who controlled the object it was aimed at. In another game nobody of
    /// this one means anything, so what is kept does not say it.
    pub of: Option<PlayerId>,
}

impl Seen {
    /// The player gave the same answer again in another situation: from
    /// here on it covers both. Who controls the target is not a pair: the
    /// last one stands, and the next change is asked about again.
    fn widened(self, now: Self) -> Self {
        Self {
            kills: if self.kills == now.kills {
                self.kills
            } else {
                Kills::Either
            },
            opposed: self.opposed || now.opposed,
            of: now.of,
        }
    }
}

/// One thing remembered about one ability.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Entry {
    /// Which ability.
    pub subject: Subject,
    /// How long.
    pub span: Span,
    /// The deck, for [`Span::Deck`].
    pub deck: Option<String>,
    /// The turn it was said in, for [`Span::Turn`].
    pub turn: u32,
    /// The answer to its question, if one is remembered.
    pub answer: Option<Answer>,
    /// Pass priority while it is on top of the stack.
    pub pass: bool,
    /// What was true when it was said.
    pub seen: Seen,
}

impl Entry {
    /// Nothing remembered yet, for this long.
    #[must_use]
    pub const fn empty(subject: Subject, span: Span) -> Self {
        Self {
            subject,
            span,
            deck: None,
            turn: 0,
            answer: None,
            pass: false,
            seen: Seen {
                kills: Kills::No,
                opposed: false,
                of: None,
            },
        }
    }

    /// What is remembered once the player has given this answer again where
    /// the memory asked. For this turn and this game it covers that situation
    /// from here on. What outlives the game was said about the situation it
    /// was taught in, and one press in one game does not change it for good.
    #[must_use]
    pub fn confirmed(&self, now: Seen) -> Option<Self> {
        (!self.span.lasts()).then(|| Self {
            seen: self.seen.widened(now),
            ..self.clone()
        })
    }

    const fn says_nothing(&self) -> bool {
        self.answer.is_none() && !self.pass
    }

    /// Whether both are the same line of the list: one ability has one
    /// entry for each span, and one for each deck.
    #[must_use]
    pub fn same_line(&self, other: &Self) -> bool {
        self.subject == other.subject && self.span == other.span && self.deck == other.deck
    }
}

/// A change made in the stack panel or in the list.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Edit {
    /// Pass priority over it, or stop doing so.
    TogglePass,
    /// Answer its question this way, or ask again.
    Answer(Option<Answer>),
    /// Keep it for this long from now on.
    Span(Span),
}

/// What this game remembers beside the account, and the pause.
#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct Session {
    entries: Vec<Entry>,
    /// How long to keep what is said next about an ability nothing is
    /// remembered of yet: a player may pick the span first.
    spans: Vec<(Subject, Span)>,
    /// The turn the player stopped every remembered answer in.
    paused: Option<u32>,
    /// The deck this seat plays, where the client knows it.
    pub deck: Option<String>,
}

impl Session {
    /// What holds for `subject` now: the shortest span that says something,
    /// because the newest and nearest word is the one that was meant.
    #[must_use]
    pub fn current<'a>(&'a self, kept: &'a Kept, turn: u32, subject: Subject) -> Option<&'a Entry> {
        self.entries
            .iter()
            .chain(kept.entries())
            .filter(|e| e.subject == subject && self.holds(e, turn))
            .min_by_key(|e| e.span)
    }

    /// Whether an entry speaks at this table, this turn.
    #[must_use]
    pub fn holds(&self, entry: &Entry, turn: u32) -> bool {
        match entry.span {
            Span::Turn => entry.turn == turn,
            Span::Game | Span::Always => true,
            Span::Deck => entry.deck.is_some() && entry.deck == self.deck,
        }
    }

    /// Everything that speaks at this table, this game's first, the kept
    /// ones after it with the newest first. What is kept for another deck is
    /// in the settings only.
    #[must_use]
    pub fn listed<'a>(&'a self, kept: &'a Kept, turn: u32) -> Vec<&'a Entry> {
        let mut own: Vec<&Entry> = self
            .entries
            .iter()
            .rev()
            .filter(|e| self.holds(e, turn))
            .collect();
        own.sort_by_key(|e| e.span);
        own.extend(kept.entries().rev().filter(|e| self.holds(e, turn)));
        own
    }

    /// The abilities whose priority is passed at this table, for the
    /// engine's policies.
    pub fn passes(&self, kept: &Kept, turn: u32) -> Vec<AbilityRef> {
        if self.is_paused(turn) {
            return Vec::new();
        }
        let mut passes: Vec<AbilityRef> = self
            .entries
            .iter()
            .chain(kept.entries())
            .filter_map(|e| match e.subject {
                Subject::Card(ability) => self
                    .current(kept, turn, e.subject)
                    .is_some_and(|now| now.pass)
                    .then_some(ability),
                Subject::Token { .. } => None,
            })
            .collect();
        passes.sort_unstable();
        passes.dedup();
        passes
    }

    /// Files an entry. Every shorter or equal span that spoke here about the
    /// same ability goes, or the new word would be hidden behind an old one.
    /// Answers whether the account's part changed.
    pub fn learn(&mut self, kept: &mut Kept, turn: u32, mut entry: Entry) -> bool {
        entry.turn = turn;
        entry.deck = (entry.span == Span::Deck)
            .then(|| self.deck.clone())
            .flatten();
        if entry.span == Span::Deck && entry.deck.is_none() {
            entry.span = Span::Game;
        }
        let mut changed = self.drop_upto(kept, entry.subject, entry.span);
        if entry.says_nothing() {
            return changed;
        }
        if entry.span.lasts() {
            entry.seen.of = None;
            kept.push(entry);
            changed = true;
        } else {
            self.entries.push(entry);
        }
        changed
    }

    /// Forgets everything that speaks here about an ability. Answers
    /// whether the account's part changed.
    pub fn forget(&mut self, kept: &mut Kept, subject: Subject) -> bool {
        self.drop_upto(kept, subject, Span::Always)
    }

    fn drop_upto(&mut self, kept: &mut Kept, subject: Subject, span: Span) -> bool {
        self.entries
            .retain(|e| e.subject != subject || e.span > span);
        self.spans.retain(|(s, _)| *s != subject);
        let deck = self.deck.clone();
        kept.retain(|e| {
            e.subject != subject
                || e.span > span
                || (e.span == Span::Deck && (e.deck.is_none() || e.deck != deck))
        })
    }

    /// Takes one line out of the list, wherever it is kept.
    pub fn remove(&mut self, kept: &mut Kept, entry: &Entry) -> bool {
        self.entries.retain(|e| !e.same_line(entry));
        kept.retain(|e| !e.same_line(entry))
    }

    /// Whether anything at all is remembered at this table.
    #[must_use]
    pub fn is_empty(&self, kept: &Kept) -> bool {
        self.entries.is_empty() && kept.is_empty()
    }

    /// Forgets this game's answers.
    pub fn clear(&mut self) {
        self.entries.clear();
        self.spans.clear();
    }

    /// What a panel shows for an ability: the entry that holds, or an empty
    /// one with the span the player picked for it.
    #[must_use]
    pub fn shown(&self, kept: &Kept, turn: u32, subject: Subject) -> Entry {
        self.current(kept, turn, subject)
            .cloned()
            .unwrap_or_else(|| {
                let span = self
                    .spans
                    .iter()
                    .find(|(s, _)| *s == subject)
                    .map_or(Span::Game, |(_, span)| *span);
                Entry::empty(subject, span)
            })
    }

    /// A press in the stack panel. Answers whether the account's part
    /// changed. A yes or no said here was said without a question, so it
    /// covers no situation out of the ordinary: a hit that kills and an
    /// opponent's answer are asked about, as they are for every other.
    pub fn edit(&mut self, kept: &mut Kept, turn: u32, subject: Subject, edit: Edit) -> bool {
        let mut entry = self.shown(kept, turn, subject);
        match edit {
            Edit::TogglePass => entry.pass = !entry.pass,
            Edit::Answer(answer) => {
                entry.answer = answer;
                entry.seen = Seen::default();
            }
            Edit::Span(span) => return self.respan(kept, turn, &entry, span),
        }
        self.learn(kept, turn, entry)
    }

    /// Keeps a line for another length of time. A target that means nothing
    /// in another game stays with this one; the answer says what was done.
    pub fn respan(&mut self, kept: &mut Kept, turn: u32, entry: &Entry, span: Span) -> bool {
        let stays = matches!(entry.answer, Some(Answer::Aim(aim)) if !aim.lasts());
        let span = if span.lasts() && stays {
            Span::Game
        } else {
            span
        };
        let mut changed = self.remove(kept, entry);
        let empty = entry.says_nothing();
        changed |= self.learn(
            kept,
            turn,
            Entry {
                span,
                ..entry.clone()
            },
        );
        if empty {
            self.spans.push((entry.subject, span));
        }
        changed
    }

    /// Stops every remembered answer until this turn ends, or lets them
    /// speak again.
    pub const fn pause(&mut self, turn: u32, paused: bool) {
        self.paused = if paused { Some(turn) } else { None };
    }

    /// Whether the player stopped them this turn.
    #[must_use]
    pub fn is_paused(&self, turn: u32) -> bool {
        self.paused == Some(turn)
    }
}
