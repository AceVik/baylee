//! Cards another seat revealed, held up for this seat to see.
//!
//! A reveal shows a card to every player (CR 701.20a), and the host already
//! tells every seat which one: the log names it `Known` to all of them
//! (`baylee-gamehost`'s `log.rs`). What the client lacked was a way to show
//! it. The zone browser draws `PlayerView::looking_at`, which the host fills
//! only for the seat its question is about, so a Mystical Tutor's searcher
//! saw the card large and everyone else got one line in a log they may not
//! have open (owner, 07.10.2026).
//!
//! [`Reveals`] is the half of the fix that needs no renderer: it reads the
//! log as it arrives and keeps the reveals this seat has not been shown yet,
//! oldest first. The renderer draws [`Reveals::current`]; it decides nothing
//! about which cards.
//!
//! # Which lines are news
//!
//! Only lines this socket hears happen. The host tells a socket the whole log
//! again whenever it attaches, reattaches or is rebuilt, and every such
//! telling starts at line 0 ([`LogTail::from`]); a live socket's tails start
//! where the last one ended. So a tail from 0 is history, and so is every
//! further chunk of the same telling, which repeats its view's `seq`
//! (`LOG_TAIL_CAP` splits a long one). A reveal a reconnect tells again is
//! one the player was shown, or one that happened while they were away and
//! is in the log; it never stands up a second time.
//!
//! # Which cards
//!
//! Only what the line names `Known`, with a card or a registry token: a
//! `Hidden` card is "a card" to this seat and a `FaceDown` one may not be
//! looked at (CR 708.5), so neither is shown, and a line naming nothing else
//! shows nothing at all. The seat's own reveals are left out (it chose the
//! card and saw it), and so is any card its own `looking_at` already shows
//! it: that card is on the sheet a question opened, and a second picture of
//! it would stand over the answer.
//!
//! # Never in the way
//!
//! Nothing here touches the browser, the interaction or the outbox, so a
//! reveal cannot hold a question up; the renderer stands it under a dialog
//! that is answering one. It has no clock (owner, 10.10.2026: *"it must not
//! close by itself"*): it goes only when the player puts it away
//! ([`Reveals::dismiss`]). It does not go when this seat
//! answers something: the autopilot and standing orders answer for it, and an
//! opponent's tutor on their own turn would then close on the pass that
//! follows it, before anybody had seen it.

use std::collections::{BTreeSet, VecDeque};

use baylee_core::ids::{ObjectId, PlayerId};
use baylee_view::{
    CardIdentity, LogEntry, LogEvent, LogObject, LogTail, LogZone, Phase, PlayerView,
};
use serde::{Deserialize, Serialize};

mod notebook;
pub use notebook::{Note, Notebook, Page};
mod action;
pub use action::Action;

/// Which surface opens when a card is revealed.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Display {
    /// Full sheet.
    #[default]
    Large,
    /// A pill with the first card.
    Small,
    /// Record the cards without opening anything.
    Book,
}

impl Display {
    /// Cycle through the three positions in display order.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Large => Self::Small,
            Self::Small => Self::Book,
            Self::Book => Self::Large,
        }
    }
}

/// Device preferences, independent of the seat the player occupies.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Preferences {
    /// Anyone outside the team.
    pub others: Display,
    /// Another player on the same team.
    pub teammates: Display,
}

use crate::gamelog::LogBook;

/// How many reveals may wait behind the one standing. Past this the oldest
/// waiting one is let go: a loop that reveals a card a step would otherwise
/// queue a minute of pictures, and every one of them is still in the log.
pub const WAITING_CAP: usize = 6;

/// One card a reveal shows.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ShownCard {
    /// The object, as this seat's view names it.
    pub id: ObjectId,
    /// The card and printing the line named. `None` for a token.
    pub card: Option<CardIdentity>,
    /// The registry token, for a token.
    pub token: Option<u16>,
    /// Origin when the line establishes one.
    pub from: Option<LogZone>,
    /// Destination when public.
    pub to: Option<LogZone>,
    /// Earlier sighting of this card on the same page.
    pub previous: Option<u32>,
    /// Certainty of this particular copy's placement when read in the notebook.
    pub certain: bool,
}

/// One seat's reveal, as it is held up.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Reveal {
    /// Who revealed the cards.
    pub player: PlayerId,
    /// The cards, in the order the log names them. Never empty.
    pub cards: Vec<ShownCard>,
    /// Counts every reveal this game held up, from 1, so a renderer can tell
    /// one reveal from the next that shows the same card.
    pub number: u64,
    /// Turn of the reveal, even if read a turn later.
    pub turn: u32,
    /// Phase recorded by the host.
    pub phase: Option<Phase>,
    /// A named public source, when explicitly supplied.
    pub cause: Option<CardIdentity>,
    /// How many times this group was shown.
    pub times: u32,
    /// Start folded to the pill.
    pub small: bool,
    done: bool,
}

/// The reveals this seat is being shown, oldest first.
#[derive(Clone, Default, Debug)]
#[allow(clippy::struct_excessive_bools)] // Spectating, tile mode, the settings menu and an unsaved preference are independent.
pub struct Reveals {
    queue: VecDeque<Reveal>,
    /// The `seq` of the view that came with the last telling from line 0:
    /// every chunk of that telling is history.
    retold: Option<u64>,
    /// Unprojected lines between two chunks of a long retelling.
    history: Option<Notebook>,
    /// One public reveal and its moves can straddle two chunks. Do not
    /// match a later private move just because an old handle was reused.
    history_shown: BTreeSet<ObjectId>,
    history_time: Option<(u32, u64)>,
    numbered: u64,
    cursor: Option<usize>,
    /// What this seat has seen in this game.
    pub notebook: Notebook,
    /// Which reveals to stand up.
    pub preferences: Preferences,
    /// Whether a local change still needs saving.
    pub changed_preferences: bool,
    /// Other seats on this player's team, from the public roster.
    pub teammates: Vec<PlayerId>,
    /// A spectator did not make the choices of the seat they are following.
    pub watching: bool,
    /// Show cards instead of rows.
    pub tiles: bool,
    /// Type selected in this page's statistics.
    pub kind: Option<crate::deckbuilder::Group>,
    /// The two display controls are open.
    pub options: bool,
    /// Last sheet explicitly dismissed, for its flight out.
    pub dismissed: Option<u64>,
}

impl Reveals {
    /// Nothing to show.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Reads a frame's log: `tail` as it arrived, with the view `view` that
    /// came beside it, and `new`, the entries of it the book did not hold
    /// yet ([`LogBook::append`]'s count from the end of
    /// [`LogBook::entries`]). [`Self::take`] does both.
    ///
    /// Returns whether a reveal was queued.
    pub fn heard(&mut self, tail: &LogTail, view: &PlayerView, new: &[LogEntry]) -> bool {
        if tail.from == 0 && !tail.entries.is_empty() {
            self.retold = Some(view.seq);
            self.history = None;
            self.history_shown.clear();
        }
        let history = self.retold == Some(view.seq);
        let lines = if history { &tail.entries[..] } else { new };
        let before = self.notebook.clone();
        if history {
            self.notebook = self.history.take().unwrap_or_default();
        } else {
            self.history = None;
            self.history_shown.clear();
        }
        let mut found: Vec<Reveal> = Vec::new();
        for (i, entry) in lines.iter().enumerate() {
            let shown_move = self.shown_move(entry);
            if !history {
                self.collect(&mut found, entry, &lines[i + 1..], view);
            }
            self.notebook.read(entry, view.seat, shown_move);
        }
        if history {
            self.history = Some(self.notebook.clone());
            self.notebook.open = before.open;
            self.notebook.hand_only = before.hand_only;
            self.notebook.pins.clone_from(&before.pins);
        }
        self.notebook.observe(view);
        self.notebook.changed_since(&before);
        self.enqueue(found)
    }

    fn shown_move(&mut self, line: &LogEntry) -> bool {
        let time = (line.turn, line.at);
        if self.history_time != Some(time) {
            self.history_shown.clear();
            self.history_time = Some(time);
        }
        match &line.event {
            LogEvent::Revealed { cards, .. } => {
                self.history_shown
                    .extend(cards.iter().filter_map(|o| match o {
                        LogObject::Known { id, .. } => Some(*id),
                        _ => None,
                    }));
            }
            LogEvent::Moved { object, .. } => {
                if let LogObject::Known { id, .. } = object {
                    return self.history_shown.remove(id);
                }
            }
            _ => self.history_shown.clear(),
        }
        false
    }

    fn collect(
        &self,
        found: &mut Vec<Reveal>,
        entry: &LogEntry,
        following: &[LogEntry],
        view: &PlayerView,
    ) {
        let LogEvent::Revealed {
            player,
            cards,
            reveal_context,
        } = &entry.event
        else {
            return;
        };
        let mode = if self.teammates.contains(player) {
            self.preferences.teammates
        } else {
            self.preferences.others
        };
        if (*player == view.seat && !self.watching) || mode == Display::Book {
            return;
        }
        let shown = cards.iter().filter_map(|object| match object {
            LogObject::Known {
                id, card, token, ..
            } if (card.is_some() || token.is_some())
                && !view.looking_at.iter().any(|o| o.id == *id) =>
            {
                let route = following
                    .iter()
                    .take_while(|l| l.turn == entry.turn)
                    .find_map(|l| match &l.event {
                        LogEvent::Moved {
                            object: LogObject::Known { id: moved, .. },
                            from,
                            to,
                            ..
                        } if moved == id => Some((*from, *to)),
                        _ => None,
                    });
                Some(ShownCard {
                    id: *id,
                    card: *card,
                    token: *token,
                    from: reveal_context
                        .origin
                        .or_else(|| route.map(|(from, _)| from)),
                    to: route.map(|(_, to)| to),
                    previous: card.and_then(|c| self.notebook.previous(*player, c)),
                    certain: true,
                })
            }
            LogObject::Known { .. } | LogObject::FaceDown { .. } | LogObject::Hidden => None,
        });
        // A neighbouring cast is an announcement. Only the log can name
        // which effect was resolving when these cards were shown.
        let cause = reveal_context.cause;
        let same = |r: &Reveal| r.player == *player && r.turn == entry.turn && r.cause == cause;
        if !found.iter().any(same) {
            found.push(Reveal {
                player: *player,
                cards: Vec::new(),
                number: 0,
                turn: entry.turn,
                phase: entry.phase,
                cause,
                times: entry.repeat.max(1),
                small: mode == Display::Small,
                done: false,
            });
        }
        let Some(reveal) = found.iter_mut().find(|r| same(r)) else {
            return;
        };
        for card in shown {
            if !reveal.cards.iter().any(|c| c.id == card.id) {
                reveal.cards.push(card);
            }
        }
    }

    /// The public zones and public hand counts can change without log lines.
    pub fn observe(&mut self, view: &PlayerView) {
        let before = self.notebook.clone();
        self.notebook.observe(view);
        self.notebook.changed_since(&before);
    }

    fn enqueue(&mut self, found: Vec<Reveal>) -> bool {
        let mut queued = false;
        for mut reveal in found.into_iter().filter(|r| !r.cards.is_empty()) {
            if let Some(held) = self.queue.iter_mut().find(|r| {
                r.turn == reveal.turn
                    && r.player == reveal.player
                    && r.cause == reveal.cause
                    && r.cards.len() == reveal.cards.len()
                    && r.cards.iter().zip(&reveal.cards).all(|(a, b)| {
                        (r.cause.is_some() || a.id == b.id)
                            && a.card.map(|c| c.index) == b.card.map(|c| c.index)
                            && a.token == b.token
                    })
            }) {
                held.times = held.times.saturating_add(reveal.times);
                continue;
            }
            let current = self.current().map(|r| r.number);
            self.queue
                .retain(|r| !r.done || r.turn == reveal.turn || current == Some(r.number));
            self.cursor = self
                .queue
                .iter()
                .position(|r| Some(r.number) == current)
                .or(Some(self.queue.len()));
            self.numbered += 1;
            reveal.number = self.numbered;
            self.queue.push_back(reveal);
            queued = true;
            if self.waiting() > WAITING_CAP {
                // The oldest *waiting* one, never the one standing: taking
                // that away would be a picture vanishing under the player.
                if let Some(i) = self
                    .queue
                    .iter()
                    .enumerate()
                    .find_map(|(i, r)| (!r.done && Some(i) != self.cursor).then_some(i))
                {
                    self.queue.remove(i);
                    self.cursor = self.cursor.map(|c| c - usize::from(i < c));
                }
            }
        }
        queued
    }

    /// Takes a frame's tail into `book` and hears the entries it added: the
    /// one door a renderer takes the log through, so the book and this never
    /// read two different frames. Returns [`LogBook::append`]'s count.
    pub fn take(&mut self, book: &mut LogBook, tail: &LogTail, view: &PlayerView) -> usize {
        let added = book.append(tail, view);
        let entries = book.entries();
        let new = entries.get(entries.len() - added..).unwrap_or_default();
        self.heard(tail, view, new);
        added
    }

    /// The reveal standing now.
    #[must_use]
    pub fn current(&self) -> Option<&Reveal> {
        self.queue.get(self.cursor?)
    }

    /// How many wait behind it.
    #[must_use]
    pub fn waiting(&self) -> usize {
        self.queue
            .iter()
            .enumerate()
            .filter(|(i, r)| !r.done && Some(*i) != self.cursor)
            .count()
    }

    /// The player put the standing reveal away: the next one, if any, stands
    /// up in its place. The only way a reveal goes (owner, 10.10.2026: it
    /// stays until the player reacts). Returns whether there was one.
    pub fn dismiss(&mut self) -> bool {
        self.kind = None;
        if self.notebook.open.take().is_some() {
            self.options = false;
            return true;
        }
        let Some(i) = self.cursor else { return false };
        self.dismissed = Some(self.queue[i].number);
        self.queue[i].done = true;
        self.cursor = self.queue.iter().position(|r| !r.done);
        self.options = false;
        true
    }

    /// Put all waiting sheets away, keeping this turn's history.
    pub fn dismiss_all(&mut self) {
        self.kind = None;
        self.dismissed = self.current().map(|s| s.number);
        for reveal in &mut self.queue {
            reveal.done = true;
        }
        self.cursor = None;
        self.options = false;
    }

    /// The one-based position and number of sheets in reach.
    #[must_use]
    pub fn position(&self) -> (usize, usize) {
        (self.cursor.map_or(0, |i| i + 1), self.queue.len())
    }

    /// Read the neighbouring sheet without dismissing this one.
    pub fn step(&mut self, forward: bool) {
        if let Some(i) = self.cursor {
            let next = if forward {
                (i + 1).min(self.queue.len() - 1)
            } else {
                i.saturating_sub(1)
            };
            if next != i {
                self.kind = None;
                self.cursor = Some(next);
            }
        }
    }
}

/// A card's height over its width (88 mm by 63 mm).
const CARD_TALL: f32 = 88.0 / 63.0;

/// How wide to draw each of `cards` cards, and how many to a row, to fit
/// them all in `room` (width, height) with `gap` between them: the widest
/// card that fits, at most `widest`, and one row where that costs nothing.
///
/// Every card is drawn, at one size: a reveal is the cards in it, and one
/// left out for room would be a card this seat was shown and did not see.
#[must_use]
pub fn fit(cards: usize, room: (f32, f32), gap: f32, widest: f32) -> (f32, usize) {
    let n = cards.max(1);
    let mut best = (0.0_f32, n);
    // From one row down to one column, keeping a later layout only when it
    // draws strictly larger cards: a tie stays the wider, flatter row.
    for across in (1..=n).rev() {
        let rows = n.div_ceil(across);
        #[allow(clippy::cast_precision_loss)] // a handful of cards
        let (across_f, rows_f) = (across as f32, rows as f32);
        let by_width = (room.0 - gap * (across_f - 1.0)) / across_f;
        let by_height = (room.1 - gap * (rows_f - 1.0)) / rows_f / CARD_TALL;
        let width = by_width.min(by_height).min(widest);
        if width > best.0 {
            best = (width, across);
        }
    }
    (best.0.max(0.0), best.1)
}

#[cfg(test)]
mod tests;
