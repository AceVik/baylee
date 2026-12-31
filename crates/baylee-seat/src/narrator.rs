//! The narrator: one decision, told in English, for a mind that reads.
//!
//! A language model is handed each real decision as one message (`docs/protocol/llm-protocol.md`
//! §"The format"): the header (question, turn, step, whose turn, the time to answer),
//! the seats, the board, the hand and the stack, what happened since the
//! last decision, the text of cards the conversation has not shown yet, and
//! the question with its numbered options. The board is whole at the first
//! wake of a turn; a later wake of the turn may tell it as what changed
//! since that whole board ([`delta`]), never since another difference,
//! because a model reconciling a chain of differences attacks with
//! creatures that died.
//!
//! # What the model may read
//!
//! Only what the seat's own [`PlayerView`] and [`Pending`] carry, and the
//! compiled English Oracle of cards the view names (`baylee_cards::oracle`,
//! `docs/legal.md` clause 9). A face-down card is "face-down", a hidden log
//! object is "a card", a library and another player's hand are counts. No
//! player is named (owner, 13.10.2026): a player is `P1`…`Pn` (seat order,
//! one-based) and the seat itself "you", on every bridge, a hosted one or a
//! player's own, with every provider. No display name, handle, tag, account
//! or game id, and not the deck's own name, reaches a mind, so the provider
//! learns no person and no game, and a name never stands where an
//! instruction could.
//!
//! # A decision for a controlled player
//!
//! A decision the seat makes for the player whose turn it controls
//! (Mindslaver, CR 724.5) is told as one: a line under the header says
//! whom it is for, that it may go against that player's interest, uses
//! that player's cards and mana only, and that the seat cannot concede for
//! them (CR 724.6; [`Table::controlled_line`]). "You" stays the seat
//! throughout: the controlled player's hand, pool, lands, commander,
//! library and turn are "P2's", never "your" ([`Table::decider`]), the
//! hand the seat sees through control is told under P2's name, and the
//! options cast, tap and declare with P2's objects. A concession is not an
//! answer there ([`Menu::resolve`]).
//!
//! # Ids
//!
//! An object is `#` and its arena slot, which names one live object at a
//! time; a stale answer is refused, never misapplied, because an answer is
//! resolved against the question's own options ([`Menu::resolve`]).
//! Options are `a1`, `a2`, … and `p` for priority, `keep`/`mulligan`,
//! `y`/`n`, `m1`… for modes, colour letters and `P2`-style players, rebuilt
//! for every question.
//!
//! # A second path, for one stage
//!
//! The client labels the same options for a person (`abilities.rs`,
//! `choices.rs` in `baylee-client`); stage 1b moves those into client-core so
//! both read one describer. Until then these labels are the bridge's own.
//! What the menu cannot offer yet, and says so nowhere else: an activated
//! ability whose mana is not already floating (the engine lists an ability
//! only when the pool pays it, and a reader that planned taps for one would
//! also have to check its targets and timing, which the engine alone knows),
//! and a kicker or alternative cost reached by tapping (the engine asks
//! which way to cast once the card is cast).

mod board;
mod delta;
mod menu;
mod words;

pub use menu::{
    Act, Decision, GRAMMAR, Hint, Menu, Offered, React, Resolved, Step, Stop, Stops, TargetHint,
    Until, asked, tap,
};
pub use words::{KEYWORDS, color_name, step_id};

use crate::mind::{GameContext, Request};
use baylee_client_core::gamelog::{LogBook, Wording};
use baylee_client_core::i18n::Lang;
use baylee_core::ids::{CardIndex, ObjectId, PlayerId};
use baylee_view::{
    GameStatic, LogEntry, LogTail, PlayerView, PublicObject, RulesFace, SeatIdentity,
};
use std::collections::BTreeSet;
use std::fmt::Write as _;

/// The most log lines one wake carries, counted as written (after identical
/// lines are folded); older ones are counted, not told.
pub const LOG_LINES: usize = 40;

/// A rough token count for English text: one token per three characters,
/// which over-counts English prose by about a quarter. For budgets and
/// tests; the provider's usage is the real number.
#[must_use]
pub fn estimate_tokens(text: &str) -> usize {
    text.chars().count().div_ceil(3)
}

/// One decision, told.
#[derive(Clone, Debug)]
pub struct Wake {
    /// The message.
    pub text: String,
    /// What its options mean.
    pub menu: Menu,
    /// One line for a person watching: the question, the turn and the step.
    pub headline: String,
}

/// How a seat's messages are told, fixed for its game: what a model's way
/// of answering needs said, and nothing else.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Style {
    /// Whether each question ends with the shape of its answer even where
    /// the options say it all (`Answer: ask="q12", pick=[one option id]`):
    /// for a model whose answer no schema holds, which reads its fields
    /// only from its instructions. A tool's or a schema's model is told
    /// only the shapes the question itself carries (piles, blocks, how
    /// many ids).
    pub spell_answer: bool,
    /// How the deck is told at the head of a conversation.
    pub deck: DeckText,
}

/// How a seat's deck is told in a conversation's prefix: decided once a
/// game from how the mind is reached, so the prefix's bytes never change
/// within a game (a provider's cache keys on them).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DeckText {
    /// Every card's text, once, in the prefix: where the prefix is read
    /// back from a provider's cache at a tenth of the price (Anthropic, an
    /// endpoint that caches, an agent CLI).
    #[default]
    Full,
    /// The cards' names only; a card's text is told the first time the
    /// card is seen, in the "New cards" block: where every token of every
    /// call is read again at full cost (a model on this machine). Most of
    /// a Commander deck is never seen in a game.
    Names,
}

/// Free-mulligan allowance deduced from the stream of `Pending::Mulligan` prompts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum MulliganRule {
    #[default]
    Unknown,
    AtLeast(u8),
    Exact(u8),
}

impl MulliganRule {
    fn observe(&mut self, pending: &baylee_engine::choice::Pending) {
        let baylee_engine::choice::Pending::Mulligan {
            taken,
            next_is_free,
            ..
        } = pending
        else {
            return;
        };
        if *next_is_free {
            let at_least = taken.saturating_add(1);
            *self = match *self {
                Self::Unknown => Self::AtLeast(at_least),
                Self::AtLeast(n) => Self::AtLeast(n.max(at_least)),
                Self::Exact(n) => Self::Exact(n),
            };
        } else {
            match *self {
                Self::Unknown if *taken == 0 => *self = Self::Exact(0),
                Self::AtLeast(n) if *taken == n => *self = Self::Exact(n),
                Self::Unknown | Self::AtLeast(_) | Self::Exact(_) => {}
            }
        }
    }

    const fn exact(self) -> Option<u8> {
        match self {
            Self::Exact(n) => Some(n),
            Self::Unknown | Self::AtLeast(_) => None,
        }
    }
}

/// What one conversation has been told so far.
#[derive(Clone, Debug)]
pub struct Narrator {
    /// How it tells.
    style: Style,
    /// Card faces whose full text this conversation carries.
    shown: BTreeSet<(CardIndex, u8)>,
    /// Card faces whose full text any conversation of the game was told
    /// on sight, kept when a fresh conversation forgets them
    /// ([`Narrator::told_texts`]).
    told_faces: BTreeSet<(CardIndex, u8)>,
    /// Cards whose text the stable prefix carries: the seat's own deck.
    deck: BTreeSet<CardIndex>,
    /// Log entries the seat was told and no wake has narrated yet.
    unread: Vec<LogEntry>,
    /// The log index the next entry the seat is told will have.
    next: u64,
    /// Whether some lines never reached the narrator (a request dropped
    /// before its mind was asked).
    gap: bool,
    /// The last whole board this conversation was told, which a later wake
    /// of its turn tells the board as a difference from.
    told: Option<delta::Told>,
    /// Whether the model asked for the whole board in the next message.
    whole_next: bool,
    /// Last non-payment-window priority offer seen at `(decider, turn, phase, step)`,
    /// kept so an X question can read `restricted_floating_for`.
    last_priority: Option<(
        (PlayerId, u32, baylee_view::Phase, baylee_view::Step),
        baylee_engine::choice::LegalActions,
    )>,
    /// Raised cast option (`Buyback`, `Kicker`, …) picked at `(decider, turn, phase, step, object)`.
    chosen_way: Option<(ChosenWayKey, crate::wake::Way)>,
    /// Free-mulligan count deduced across `Pending::Mulligan` prompts in this game.
    mulligan_rule: MulliganRule,
}

type ChosenWayKey = (
    PlayerId,
    u32,
    baylee_view::Phase,
    baylee_view::Step,
    ObjectId,
);

/// Cast-announcement context carried from the priority menu into the questions
/// (`ChooseNumber` for X, payment window) that follow a cast.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct PriorCast<'a> {
    pub legal: Option<&'a baylee_engine::choice::LegalActions>,
    pub way: Option<crate::wake::Way>,
}

impl Narrator {
    /// A narrator for a seat that brought the deck in `context`, telling
    /// in the default [`Style`].
    #[must_use]
    pub fn new(context: &GameContext) -> Self {
        Self::styled(context, Style::default())
    }

    /// A narrator for a seat that brought the deck in `context`, telling
    /// in `style`.
    #[must_use]
    pub fn styled(context: &GameContext, style: Style) -> Self {
        // Under [`DeckText::Names`] the prefix carries no card's text, so
        // every card is told on sight.
        let deck = match style.deck {
            DeckText::Full => context
                .deck
                .main
                .iter()
                .chain(&context.deck.commanders)
                .map(|entry| entry.card)
                .collect(),
            DeckText::Names => BTreeSet::new(),
        };
        Self {
            style,
            shown: BTreeSet::new(),
            told_faces: BTreeSet::new(),
            deck,
            unread: Vec::new(),
            next: 0,
            gap: false,
            told: None,
            whole_next: false,
            last_priority: None,
            chosen_way: None,
            mulligan_rule: MulliganRule::Unknown,
        }
    }

    /// Records the priority offer of `request` when it is an ordinary priority
    /// decision (`owed` is `None`), so an X prompt asked during a cast knows
    /// which floating restricted mana may pay for that spell.
    pub fn note_priority(&mut self, request: &Request) {
        if let baylee_engine::choice::Pending::Priority { legal, .. } = &request.pending
            && request.view.owed.is_none()
        {
            let decider = baylee_client_core::decision::resource_player(&request.view);
            self.last_priority = Some((
                (
                    decider,
                    request.view.turn,
                    request.view.phase,
                    request.view.step,
                ),
                (**legal).clone(),
            ));
        }
    }

    /// Records which raised [`crate::wake::Way`] (`Buyback`, `Kicker`, …) the
    /// seat picked when initiating a cast.
    pub fn note_way(&mut self, view: &PlayerView, way: Option<(ObjectId, crate::wake::Way)>) {
        let decider = baylee_client_core::decision::resource_player(view);
        self.chosen_way =
            way.map(|(card, way)| ((decider, view.turn, view.phase, view.step, card), way));
    }

    fn prior_cast(&self, request: &Request) -> PriorCast<'_> {
        let view = &request.view;
        let decider = baylee_client_core::decision::resource_player(view);
        let at = (decider, view.turn, view.phase, view.step);
        let legal = self
            .last_priority
            .as_ref()
            .filter(|(k, _)| *k == at)
            .map(|(_, legal)| legal);
        let card = view.casting.or_else(|| {
            let note = request.note.as_ref()?;
            note.cost.and(note.source)
        });
        let way = card.and_then(|card| {
            self.chosen_way
                .as_ref()
                .filter(|(k, _)| *k == (decider, view.turn, view.phase, view.step, card))
                .map(|(_, way)| *way)
        });
        PriorCast { legal, way }
    }

    /// Takes the log lines a request carries. Every request is heard, the
    /// ones answered without a wake too, so the next wake tells what
    /// happened while the plan or the hints answered.
    pub fn hear(&mut self, log: &LogTail) {
        if log.entries.is_empty() {
            return;
        }
        let from = u64::from(log.from);
        if from > self.next {
            self.gap = true;
        }
        let skip = usize::try_from(self.next.saturating_sub(from)).unwrap_or(usize::MAX);
        self.unread.extend(log.entries.iter().skip(skip).cloned());
        let end = from + log.entries.len() as u64;
        self.next = self.next.max(end);
    }

    /// The stable first part of a conversation, as this narrator tells the
    /// deck ([`prefix`]).
    #[must_use]
    pub fn prefix(&self, context: &GameContext) -> String {
        prefix(context, self.style.deck)
    }

    /// The menu of `request`'s question, untold: what a plan's step is read
    /// against ([`Menu::plan_decision`]).
    #[must_use]
    pub fn menu(&self, request: &Request) -> Menu {
        let table = Table::new(&request.view, &request.context);
        menu::question(
            &table,
            request,
            self.style,
            self.prior_cast(request),
            self.mulligan_rule.exact(),
        )
        .1
    }

    /// Forgets which cards and which board the conversation was shown: it
    /// was replaced by a fresh one, which carries only the deck in its
    /// prefix.
    pub fn forget_cards(&mut self) {
        self.shown.clear();
        self.told = None;
    }

    /// Tells the whole board in the next wake: the model asked for it
    /// (`board: "full"`).
    pub const fn tell_whole_board(&mut self) {
        self.whole_next = true;
    }

    /// Tells `request` as one message. `notes` are the mind's own lines
    /// (a late answer, a plan that stopped), said under the header.
    #[must_use]
    pub fn wake(
        &mut self,
        request: &Request,
        notes: &[String],
        stops_summary: Option<&str>,
    ) -> Wake {
        self.mulligan_rule.observe(&request.pending);
        self.note_priority(request);
        let table = Table::new(&request.view, &request.context);
        let mut text = String::new();
        let headline = table.headline(request);
        let _ = writeln!(text, "{}", table.header(request, stops_summary));
        table.game_type(&mut text);
        board::modes(&table, &mut text);
        if request.view.two_headed_giant() {
            text.push_str("Two-Headed Giant. Teammates share life, poison, turns and priority. Each spends their own mana and plays their own cards. The lower-numbered teammate declares combat for both heads.\n");
        }
        if let Some(line) = table.controlled_line() {
            let _ = writeln!(text, "{line}");
        }
        for note in notes {
            let _ = writeln!(text, "{note}");
        }
        text.push('\n');
        let mut state = String::new();
        board::seats(&table, &mut state);
        state.push('\n');
        let priority = matches!(
            request.pending,
            baylee_engine::choice::Pending::Priority { .. }
        );
        board::board(&table, priority, &mut state);
        // Whole at a turn's first wake, when the model asked, and when the
        // other side has something on the stack: a decision to read in
        // full, not to reconcile.
        let opposing = request
            .view
            .stack
            .iter()
            .any(|object| !table.ally(object.controller));
        let difference = self
            .told
            .as_ref()
            .filter(|told| told.turn == request.view.turn && !self.whole_next && !opposing)
            .and_then(|told| delta::difference(told, &state));
        if let Some(difference) = difference {
            text.push_str(&difference);
        } else {
            text.push_str(&state);
            self.told = Some(delta::Told::new(request.question, &table, &state));
        }
        self.whole_next = false;
        let log = self.take_log(&table);
        if !log.is_empty() {
            text.push_str("\nSince your last decision:\n");
            for line in log {
                let _ = writeln!(text, "  {line}");
            }
        }
        let cards = self.new_cards(&table);
        if !cards.is_empty() {
            text.push_str("\nNew cards (full text once; later by name):\n");
            for card in cards {
                text.push_str(&card);
            }
        }
        let (question, menu) = menu::question(
            &table,
            request,
            self.style,
            self.prior_cast(request),
            self.mulligan_rule.exact(),
        );
        text.push('\n');
        text.push_str(&question);
        Wake {
            text,
            menu,
            headline,
        }
    }

    /// The lines not yet narrated, written for the seat.
    fn take_log(&mut self, table: &Table<'_>) -> Vec<String> {
        let entries = std::mem::take(&mut self.unread);
        let gap = std::mem::take(&mut self.gap);
        if entries.is_empty() && !gap {
            return Vec::new();
        }
        // The step of each entry, by its place in the book, for the marks
        // below ([`step_marks`]).
        let steps: Vec<Option<baylee_view::Step>> = entries.iter().map(|e| e.step).collect();
        let mut book = LogBook::new();
        book.append(&LogTail { from: 0, entries }, table.view);
        let statics = table.statics();
        let wording = Wording {
            lang: Lang::En,
            seat: Some(table.me()),
            statics: Some(&statics),
            texts: &|_: CardIndex, _: u8| None,
        };
        // Lines that read the same once written are told once, counted:
        // four Treasures that left the battlefield have no handle left to
        // tell them apart by, and four lines would say nothing a count
        // does not.
        // A mark ("-- combat --") is a line of its own, counted 0 times, and
        // nothing folds into it.
        let mut folded: Vec<(String, u32)> = Vec::new();
        // Whole sentences: a line the panel indents under the one above
        // ("now at 17 life") would lose its subject here.
        let written = book.lines_whole(&wording);
        let marks = step_marks(&written, &steps);
        for (line, marks) in written.iter().zip(marks) {
            folded.extend(marks.into_iter().map(|mark| (mark, 0)));
            let mut text = line.text.clone();
            // Name spans in reverse, so earlier ranges stay put.
            for span in line.names.iter().rev() {
                if table.visible(span.id) {
                    text.insert_str(span.range.end, &format!(" {}", tag(span.id)));
                }
            }
            let times = line.times.max(1);
            match folded.last_mut() {
                Some((last, n)) if *n > 0 && *last == text => *n += times,
                _ => folded.push((text, times)),
            }
        }
        let mut lines: Vec<String> = folded
            .into_iter()
            .map(|(mut text, times)| {
                if times == 0 {
                    return text;
                }
                if times > 1 {
                    let _ = write!(text, " ({times} times)");
                }
                text.push('.');
                text
            })
            .collect();
        let mut out = Vec::new();
        if gap {
            out.push("(some earlier lines were lost on the way)".to_string());
        }
        // The cap counts lines as written: entries the book merged or that
        // were folded above are fewer lines than were heard.
        if lines.len() > LOG_LINES {
            let dropped = lines.len() - LOG_LINES;
            lines.drain(..dropped);
            out.push(format!("({dropped} earlier lines not shown)"));
        }
        out.extend(lines);
        out
    }

    /// The full text of every card face the view names that this
    /// conversation has not been shown and the deck prefix does not carry.
    fn new_cards(&mut self, table: &Table<'_>) -> Vec<String> {
        let mut faces: Vec<RulesFace> = Vec::new();
        let view = table.view;
        let objects = view
            .battlefield
            .iter()
            .chain(&view.stack)
            .chain(view.graveyards.iter().flatten())
            .chain(view.exile.iter().flatten())
            .chain(view.command.iter().flatten())
            .chain(&view.looking_at)
            .chain(&view.library_tops)
            .chain(view.targeting.iter().map(|t| &t.source));
        for object in objects {
            faces.extend(object_faces(object));
        }
        for card in view
            .hand
            .iter()
            .chain(view.shared_hands.iter().flat_map(|h| &h.cards))
            .chain(view.controlled_hands.iter().flat_map(|h| &h.cards))
        {
            faces.push(RulesFace::from(card.card));
        }
        let mut out = Vec::new();
        // Any multi-face card (split, Adventure, Omen, Prepared, flip, MDFC,
        // DFC) is shown by all its faces on first sight so secondary halves
        // like Improvised Act or Stomp are never omitted (CR 709.4, 712, 715).
        let faces = faces.into_iter().flat_map(|face| {
            let last = baylee_cards::by_index(face.card)
                .and_then(|def| def.faces.len().checked_sub(1))
                .and_then(|n| u8::try_from(n).ok());
            let halves = match last {
                Some(n) if n > 0 => 0..=n,
                _ => face.face..=face.face,
            };
            halves.map(move |half| RulesFace { face: half, ..face })
        });
        for face in faces {
            if self.deck.contains(&face.card) || !self.shown.insert((face.card, face.face)) {
                continue;
            }
            if let Some(text) = card_text(face.card, usize::from(face.face)) {
                self.told_faces.insert((face.card, face.face));
                out.push(text);
            }
        }
        out
    }

    /// The full text, as [`card_text`] writes it, of every card face named
    /// `name` (a face's name or the card's whole one, case and spacing
    /// aside) that this seat's model was told in this game: its deck's in
    /// the prefix, every other card's under "New cards" (a fresh
    /// conversation that told it again included). What a report's quote of
    /// a card is checked against (`crate::reports`); empty for a card it
    /// was never told.
    #[must_use]
    pub fn told_texts(&self, name: &str) -> Vec<String> {
        let wanted = crate::lookup::fold(name.trim());
        if wanted.is_empty() {
            return Vec::new();
        }
        let mut faces = self.told_faces.clone();
        for &card in &self.deck {
            let count = baylee_cards::by_index(card).map_or(0, |def| def.faces.len());
            faces.extend((0..count).filter_map(|face| Some((card, u8::try_from(face).ok()?))));
        }
        faces
            .into_iter()
            .filter(|&(card, face)| {
                baylee_cards::by_index(card).is_some_and(|def| {
                    let named = |text: &str| crate::lookup::fold(text) == wanted;
                    def.faces
                        .get(usize::from(face))
                        .is_some_and(|printed| named(printed.name))
                        || named(def.name())
                        || baylee_cards::decks::whole_name(card).is_some_and(named)
                })
            })
            .filter_map(|(card, face)| card_text(card, usize::from(face)))
            .collect()
    }
}

/// The card faces an object shows text for: its rules face (a copy's is
/// the copied card's, CR 707.2), and on the stack the card an ability
/// comes from. None for a face-down object whose card the seat may not see.
fn object_faces(object: &PublicObject) -> Vec<RulesFace> {
    let mut faces = Vec::new();
    if let Some(rules) = object.rules {
        faces.push(rules);
    } else if let Some(card) = object.card {
        faces.push(RulesFace::from(card));
    }
    if let Some(baylee_view::StackItem::Ability {
        rules: Some(rules), ..
    }) = object.stack_item
    {
        faces.push(rules);
    }
    faces
}

/// One card face's full text, as the "New cards" block and the deck prefix
/// print it:
///
/// ```text
///   Serra Angel {3}{W}{W} · Creature — Angel · 4/4
///     Flying, vigilance
/// ```
#[must_use]
pub fn card_text(card: CardIndex, face: usize) -> Option<String> {
    let def = baylee_cards::by_index(card)?;
    let printed = def.faces.get(face)?;
    let mut out = format!("  {}", printed.name);
    let cost = printed.mana_cost.to_string();
    if !cost.is_empty() {
        let _ = write!(out, " {cost}");
    }
    let _ = write!(out, " · {}", baylee_cards::pool::type_line(printed));
    if let Some(stats) = baylee_cards::pool::stats(printed) {
        let _ = write!(out, " · {stats}");
    }
    out.push('\n');
    if let Some(oracle) = baylee_cards::oracle::face(card, face) {
        for line in oracle.lines().map(strip_reminder) {
            if !line.trim().is_empty() {
                let _ = writeln!(out, "    {line}");
            }
        }
    }
    Some(out)
}

/// One line of Oracle text without the reminder text a model knows by
/// heart (CR 207.2: reminder text is in parentheses): a parenthesis that is
/// the whole line (a basic land's `({T}: Add {G}.)`), one after nothing but
/// keywords the narrator names ([`KEYWORDS`]: `Vigilance (Attacking doesn't
/// cause …)`), or one after a sentence that ends in such a keyword
/// (`Creatures you control have trample. (…)`). A keyword with a parameter
/// keeps its reminder (`Suspend 4—{U} (…)`, `Ward {2} (…)`, `scry 1. (…)`),
/// and so does a parenthesis that does not close the line.
#[must_use]
pub fn strip_reminder(line: &str) -> String {
    let Some(open) = line.find('(') else {
        return line.to_string();
    };
    let is_keyword = |word: &str| {
        KEYWORDS
            .iter()
            .any(|(_, name)| name.eq_ignore_ascii_case(word.trim()))
    };
    let before = line[..open].trim();
    let keywords_only = !before.is_empty() && before.split(", ").all(is_keyword);
    let after_keyword = before.strip_suffix('.').is_some_and(|sentence| {
        KEYWORDS.iter().any(|(_, name)| {
            sentence.len() > name.len()
                && sentence.is_char_boundary(sentence.len() - name.len())
                && sentence[sentence.len() - name.len()..].eq_ignore_ascii_case(name)
                && sentence[..sentence.len() - name.len()].ends_with(' ')
        })
    });
    if !(before.is_empty() || keywords_only || after_keyword) {
        return line.to_string();
    }
    // The reminder is one parenthesis from `open` that closes the line.
    let rest = line[open..].trim_end();
    let mut depth = 0_i32;
    for (at, c) in rest.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 && at + 1 != rest.len() {
                    return line.to_string();
                }
            }
            _ => {}
        }
    }
    if depth != 0 {
        return line.to_string();
    }
    line[..open].trim_end().to_string()
}

/// One other seat in the prefix: its number and its side, never its
/// display name. No bridge names a player to its mind (owner, 13.10.2026):
/// the people at the table did not choose the provider it goes to.
fn seat_line(out: &mut String, seat: usize, side: &str) {
    let _ = writeln!(out, "P{} is {side}.", seat + 1);
}

/// The stable first part of a conversation: the seat, the table and the
/// deck it brought, its full text or its names as `deck` says, which a
/// provider caches. Never the deck's own name, a label a person typed (a
/// hosted seat's deck is its host's). A function of the game alone, so it is the same bytes
/// at every conversation of the game.
#[must_use]
pub fn prefix(context: &GameContext, deck_text: DeckText) -> String {
    let mut out = String::new();
    let me = usize::from(context.seat.get());
    let _ = writeln!(
        out,
        "THE GAME\nYou are P{} at a table of {} players ({}).",
        me + 1,
        context.seats,
        match context.format {
            baylee_core::preset::FormatId::Commander => "Commander: 40 life, commander tax",
            _ => "freeform",
        }
    );
    for seat in (0..usize::from(context.seats)).filter(|seat| *seat != me) {
        let side = match (
            context.teams.get(me).copied().flatten(),
            context.teams.get(seat).copied().flatten(),
        ) {
            (Some(a), Some(b)) if a == b => "your teammate",
            _ if context.sides_in_play => "another player",
            _ => "an opponent",
        };
        seat_line(&mut out, seat, side);
    }
    if let Some(secs) = context.decision_secs {
        let _ = writeln!(out, "The table gives each decision {secs} seconds.");
    }
    let deck = &context.deck;
    if context.same_deck {
        out.push_str("Everyone plays the same public list below. Each player shuffles their own copy independently.\n");
    }
    let cards: u32 = deck
        .main
        .iter()
        .chain(&deck.commanders)
        .map(|entry| entry.count)
        .sum();
    let _ = match deck_text {
        DeckText::Full => writeln!(
            out,
            "\nYOUR DECK ({cards} cards). The full text of every card in it; later \
             messages name these cards without their text."
        ),
        DeckText::Names => writeln!(
            out,
            "\nYOUR DECK ({cards} cards), by name. A card's full text is shown the \
             first time it is seen, under \"New cards\"."
        ),
    };
    for (label, entries) in [("Commander", &deck.commanders), ("Main deck", &deck.main)] {
        if entries.is_empty() {
            continue;
        }
        let _ = writeln!(out, "{label}:");
        for entry in entries {
            let Some(def) = baylee_cards::by_index(entry.card) else {
                let _ = writeln!(out, "  {}× (a card this build does not know)", entry.count);
                continue;
            };
            if deck_text == DeckText::Names {
                let _ = writeln!(out, "  {}× {}", entry.count, def.name());
                continue;
            }
            for face in 0..def.faces.len() {
                let Some(text) = card_text(entry.card, face) else {
                    continue;
                };
                if face == 0 {
                    let _ = write!(out, "  {}× {}", entry.count, text.trim_start());
                } else {
                    let _ = write!(out, "    other face: {}", text.trim_start());
                }
            }
        }
    }
    if !deck.sideboard.is_empty() {
        let names: Vec<String> = deck
            .sideboard
            .iter()
            .map(|entry| {
                baylee_cards::by_index(entry.card).map_or_else(
                    || "?".to_string(),
                    |def| format!("{}× {}", entry.count, def.name()),
                )
            })
            .collect();
        let _ = writeln!(
            out,
            "Sideboard (reached only by a wish): {}",
            names.join(", ")
        );
    }
    out
}

/// An object's handle as the model reads and writes it: `#` and its slot,
/// or `#T` and a small number for a trigger waiting for its place on the
/// stack, whose handle is no object's and is eight digits near its neighbours.
#[must_use]
pub fn tag(id: ObjectId) -> String {
    id.queued_trigger_place().map_or_else(
        || format!("#{}", id.slot()),
        |place| format!("#T{}", place + 1),
    )
}

/// The view and the table it was told at: every name the narrator writes.
pub(crate) struct Table<'a> {
    pub view: &'a PlayerView,
    pub context: &'a GameContext,
}

impl<'a> Table<'a> {
    pub const fn new(view: &'a PlayerView, context: &'a GameContext) -> Self {
        Self { view, context }
    }

    pub const fn me(&self) -> PlayerId {
        self.view.seat
    }

    /// The player this decision is made for, whose cards and mana it uses:
    /// the seat, or the player whose turn it controls (CR 724.5).
    pub fn decider(&self) -> PlayerId {
        baylee_client_core::decision::resource_player(self.view)
    }

    /// The player this decision is made for, when that is not the seat.
    pub fn controlled(&self) -> Option<PlayerId> {
        Some(self.decider()).filter(|p| *p != self.me())
    }

    /// The decider's possessive at the start of a sentence: "Your" or
    /// "P2's".
    pub fn decider_whose_cap(&self) -> String {
        if self.controlled().is_some() {
            self.whose(self.decider())
        } else {
            "Your".into()
        }
    }

    /// `text` written for the decider: unchanged in the seat's own
    /// decision; in a controlled one, "your" is the controlled player's and
    /// "you control" what that player controls. For the fixed sentences
    /// the menu shares with the seat's own decisions (a search, a pile).
    pub fn for_decider(&self, text: &str) -> String {
        let Some(p) = self.controlled() else {
            return text.to_string();
        };
        let name = Self::player_id(p);
        text.replace("you control", &format!("{name} controls"))
            .replace("Your ", &format!("{name}'s "))
            .replace("your ", &format!("{name}'s "))
    }

    /// The line under the header of a decision for a controlled player
    /// (CR 724.5, 724.6); `None` in the seat's own.
    pub fn controlled_line(&self) -> Option<String> {
        let p = Self::player_id(self.controlled()?);
        Some(format!(
            "You control {p} this turn (Mindslaver, CR 724.5): decide this for {p}, with {p}'s \
             cards and mana only. You may play it against {p}'s interest. You cannot concede \
             for {p}. Your own decisions stay yours."
        ))
    }

    /// A player as a subject: "you" or "P2".
    pub fn player(&self, p: PlayerId) -> String {
        if p == self.me() {
            "you".into()
        } else {
            format!("P{}", u16::from(p.get()) + 1)
        }
    }

    /// A player as an id the model may answer with: always "P2".
    pub fn player_id(p: PlayerId) -> String {
        format!("P{}", u16::from(p.get()) + 1)
    }

    /// A player's possessive: "your" or "P2's".
    pub fn whose(&self, p: PlayerId) -> String {
        if p == self.me() {
            "your".into()
        } else {
            format!("P{}'s", u16::from(p.get()) + 1)
        }
    }

    /// Whose library or graveyard `cards` go into, as a possessive: their
    /// owner's (CR 400.3), "your" only when that is the seat. Architects of
    /// Will targeting P2 orders the top of "P2's library", not "your".
    ///
    /// The owner is what the view shows ([`decision::cards_owner`]); cards
    /// of more than one owner go each into "each card's owner's", and cards
    /// the view does not show are the decider's, whose cards a question is
    /// about when nothing says otherwise.
    ///
    /// [`decision::cards_owner`]: baylee_client_core::decision::cards_owner
    pub fn whose_cards(&self, cards: &[ObjectId]) -> String {
        match baylee_client_core::decision::cards_owner(self.view, cards) {
            Some(owner) => self.whose(owner),
            None if cards.iter().any(|&card| self.visible(card)) => "each card's owner's".into(),
            None => self.whose(self.decider()),
        }
    }

    /// Whether `p` plays on this seat's side.
    pub fn ally(&self, p: PlayerId) -> bool {
        self.same_side(p, self.me())
    }

    /// Whether `a` and `b` play on one side: the same player, or one team.
    pub fn same_side(&self, a: PlayerId, b: PlayerId) -> bool {
        if a == b {
            return true;
        }
        if let Some(table) = self.view.table {
            return table.allies(a, b);
        }
        let side = |p: PlayerId| {
            self.context
                .teams
                .get(usize::from(p.get()))
                .copied()
                .flatten()
        };
        matches!((side(a), side(b)), (Some(x), Some(y)) if x == y)
    }

    fn game_type(&self, text: &mut String) {
        let Some(table) = self.view.table else { return };
        let me = self.view.seat;
        if let Some(t) = table.archenemy {
            let _ = writeln!(
                text,
                "Archenemy without schemes. {} plays alone and must defeat all allies. All other players win together by defeating the archenemy. Allies take one shared turn. Each controller pays their own costs and keeps separate life, mana and cards.",
                Self::player_id(t.boss)
            );
            let _ = writeln!(
                text,
                "{} declares all attacks this turn.",
                Self::player_id(t.primary)
            );
            if let Some(p) = if t.primary == t.boss {
                t.ally_primary
            } else {
                Some(t.boss)
            } {
                let _ = writeln!(
                    text,
                    "{} declares all blocks. Allies may block for each other.",
                    Self::player_id(p)
                );
            }
        } else if let Some(division) = table.division {
            let sizes = division
                .sizes
                .into_iter()
                .take_while(|&n| n > 0)
                .collect::<Vec<_>>();
            let _ = writeln!(
                text,
                "Hidden teams. Team sizes in order: {sizes:?}. After everyone keeps, one of each player's top {} cards carries their team. Drawing, milling or exiling it reveals that team. Searching never reveals a team. A face-down player is everyone's opponent, even when allowed to share hands. The last surviving team wins, including members who left.",
                division.top_cards
            );
            for seat in &self.view.seats {
                if let Some(team) = division.team(seat.player) {
                    let _ = writeln!(text, "{} is on team {team}.", Self::player_id(seat.player));
                }
            }
        } else if let Some(ring) = table.emperor {
            let emperor = baylee_view::EmperorTable::emperor(me);
            let range = if ring.limited {
                let seen = self
                    .view
                    .seats
                    .iter()
                    .filter(|s| ring.in_range(me, s.player))
                    .map(|s| Self::player_id(s.player))
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("Official range. Your range this turn includes {seen}.")
            } else {
                "Wide range. Spells and abilities reach all seats.".to_owned()
            };
            let _ = writeln!(
                text,
                "Emperor. Protect {}. If your emperor loses, your team loses. {range} Only one adjacent enemy may be attacked per combat. At sorcery speed, tap a ready creature to give it to a target teammate in range.",
                Self::player_id(emperor)
            );
        } else if let Some(roles) = table.roles {
            let _ = writeln!(
                text,
                "Traitor. Baron {}. Truce rounds left: {}. During the truce neither side may attack or target the other side or its permanents.",
                Self::player_id(roles.baron),
                roles.truce
            );
            if let Some(role) = self.view.my_role {
                let _ = writeln!(text, "Your private role: {role:?}.");
            }
            if let Some(player) = roles.revealed {
                let _ = writeln!(
                    text,
                    "Revealed Traitor: {}. All other non-Barons are Peasants.",
                    Self::player_id(player)
                );
                if roles.shared {
                    text.push_str("The Baron and Traitor share life and may block for each other. They take separate turns.\n");
                } else {
                    text.push_str("No shared life. A Traitor forced to reveal after the Baron's death fights alone.\n");
                }
            } else {
                text.push_str("The hidden Traitor plays on the Peasants' side until revealing, but wins with the Baron. At instant speed the Traitor may reveal and destroy one nonland permanent or counter one spell or ability. Nobody can respond. If the Baron dies first the Traitor must reveal and can take that action once before passing their first priority.\n");
            }
        } else {
            text.push_str(
                "Star. Eliminate both opposite players to win. Your neighbours are neutral.\n",
            );
        }
        let enemies = self
            .view
            .seats
            .iter()
            .map(|seat| seat.player)
            .filter(|p| table.opponents(me, *p))
            .map(Self::player_id)
            .collect::<Vec<_>>();
        let _ = writeln!(text, "Your opponents: {}.", enemies.join(", "));
    }

    /// An object's name as the view shows it, wherever it is. An ability
    /// on the stack with no name of its own is named for its source
    /// ([`Self::ability_source`]): "Pest's ability", never "an unnamed
    /// object" (Carbon b2; d2 game-0005 q136, "woke because P2's an unnamed
    /// object #123 is on the stack").
    pub fn name(&self, id: ObjectId) -> Option<String> {
        if let Some(object) = self.view.object(id) {
            if object.name.is_empty()
                && let Some(item @ baylee_view::StackItem::Ability { source, .. }) =
                    object.stack_item
                && source != id
            {
                return Some(self.ability_source(object, item).map_or_else(
                    || "an ability".to_string(),
                    |name| format!("{name}'s ability"),
                ));
            }
            return Some(object_name(object));
        }
        self.view
            .hand
            .iter()
            .chain(self.view.shared_hands.iter().flat_map(|h| &h.cards))
            .chain(self.view.controlled_hands.iter().flat_map(|h| &h.cards))
            .find(|card| card.id == id)
            .map(|card| card.name.clone())
    }

    /// What a stack ability's source is called (CR 113.7a: the ability
    /// exists apart from it): its name while the view shows it, else as the
    /// ability still knows it, the ability object's own name, a registry
    /// token's name or the card it is printed on. `None` where nothing says.
    pub fn ability_source(
        &self,
        object: &PublicObject,
        item: baylee_view::StackItem,
    ) -> Option<String> {
        let baylee_view::StackItem::Ability {
            source,
            token,
            rules,
            ability,
            ..
        } = item
        else {
            return None;
        };
        if source != object.id
            && let Some(name) = self.name(source)
        {
            return Some(name);
        }
        Some(object.name.to_string())
            .filter(|name| !name.is_empty())
            .or_else(|| {
                token.and_then(|token| {
                    baylee_cards::tokens::by_token_id(token.token).map(|t| t.name.to_string())
                })
            })
            .or_else(|| {
                // A granted trigger's `rules` is its grantor's card, which is
                // not its source (its handle names the source's card).
                rules
                    .filter(|rules| ability.is_none_or(|ability| ability.card == rules.card))
                    .and_then(|rules| {
                        baylee_cards::by_index(rules.card)?
                            .faces
                            .get(usize::from(rules.face))
                            .map(|face| face.name.to_string())
                    })
            })
    }

    /// An object named with its handle: "Serra Angel #45", or "#45" when
    /// the view does not show it.
    pub fn named(&self, id: ObjectId) -> String {
        self.name(id)
            .map_or_else(|| tag(id), |name| format!("{name} {}", tag(id)))
    }

    /// Names only the entitled exact target snapshot, never a newer incarnation.
    pub fn named_target(&self, source: baylee_core::ids::DamageSourceRef) -> String {
        self.view.target_object(source).map_or_else(
            || "an earlier target whose identity is unavailable".to_string(),
            |target| {
                let state = if target.is_current {
                    "current"
                } else {
                    "earlier incarnation"
                };
                format!(
                    "{} {} ({state}, version {})",
                    target.name,
                    tag(source.object),
                    source.version
                )
            },
        )
    }

    /// Whether the view shows an object with this handle now.
    pub fn visible(&self, id: ObjectId) -> bool {
        self.name(id).is_some()
    }

    /// A roster for the log's writer that numbers every other seat `P2`…
    /// and never carries a display name into a sentence.
    pub fn statics(&self) -> GameStatic {
        GameStatic {
            view_version: baylee_view::VIEW_VERSION,
            // The writer needs no game id, and a sentence never carries one.
            game_id: String::new(),
            your_seat: self.me(),
            seats: self
                .view
                .seats
                .iter()
                .map(|seat| SeatIdentity {
                    player: seat.player,
                    display_name: Self::player_id(seat.player),
                    is_ai: false,
                    away: false,
                    team: self
                        .context
                        .teams
                        .get(usize::from(seat.player.get()))
                        .copied()
                        .flatten(),
                    guest: false,
                })
                .collect(),
            prints: Vec::new(),
            decision_secs: self.context.decision_secs,
            reconnect_secs: None,
            table_seed: 0,
        }
    }

    /// "turn 7, yours" or "turn 7, P2's".
    fn turn_short(&self) -> String {
        if let Some(partner) = self.view.active_partner {
            return format!(
                "turn {}, {} and {} active",
                self.view.turn,
                Self::player_id(self.view.active),
                Self::player_id(partner)
            );
        }
        let whose = if self.view.active == self.me() {
            "yours".to_string()
        } else {
            self.whose(self.view.active)
        };
        format!("turn {}, {whose}", self.view.turn)
    }

    /// "turn 7, your turn" or "turn 7, P2's turn".
    fn turn(&self) -> String {
        if self.view.two_headed_giant() {
            return self.turn_short();
        }
        format!(
            "turn {}, {} turn",
            self.view.turn,
            self.whose(self.view.active)
        )
    }

    /// `DECISION q12 · turn 7, yours · main1 · 25 s`: the question, the
    /// turn and whose it is, the step by the name `stops` and `until` use,
    /// and the seconds the answer has.
    fn header(&self, request: &Request, stops_summary: Option<&str>) -> String {
        let mut text = format!(
            "DECISION q{} · {} · {} · {} s",
            request.question,
            self.turn_short(),
            words::step_id(self.view.phase, shown_step(self.view, &request.pending)),
            request.budget.as_secs(),
        );
        if let Some(stops) = stops_summary {
            text.push_str(" · ");
            text.push_str(stops);
        }
        text
    }

    fn headline(&self, request: &Request) -> String {
        let mut line = format!(
            "q{} · {} · {} · {}",
            request.question,
            self.turn(),
            words::step_name(self.view.phase, shown_step(self.view, &request.pending)),
            crate::scripted::kind(&request.pending),
        );
        if let Some(p) = self.controlled() {
            let _ = write!(line, " for {}", Self::player_id(p));
        }
        line
    }
}

/// The marks put before each line of the list since the last decision: the
/// phase it happened in, where that is not the line before's ("-- combat
/// --"), and in combat each damage step ("-- first-strike combat damage
/// step --", "-- combat damage step --"). A combat with a double striker
/// deals damage in two steps of one phase (CR 510.4, 702.4b), and told as
/// one run the second step's damage read as the first's: a Frostburn Weird
/// seemed to hit in the first-strike step (Carbon block 3, attempt 28,
/// q331). `steps` is each entry's step by its place in the book; a line
/// whose host never said its phase is marked with nothing.
fn step_marks(
    lines: &[baylee_client_core::gamelog::LogLine],
    steps: &[Option<baylee_view::Step>],
) -> Vec<Vec<String>> {
    use baylee_view::Step;
    let mut was: Option<(u32, baylee_view::Phase, Option<Step>)> = None;
    lines
        .iter()
        .map(|line| {
            let mut marks = Vec::new();
            let Some(phase) = line.phase.filter(|_| !line.header) else {
                was = None;
                return marks;
            };
            let step = steps.get(line.index).copied().flatten();
            let same_phase = was.is_some_and(|(turn, p, _)| turn == line.turn && p == phase);
            if !same_phase {
                marks.push(format!("-- {} --", words::phase_name(phase)));
            }
            let damage = matches!(step, Some(Step::CombatDamageFirst | Step::CombatDamage));
            if damage && !(same_phase && was.is_some_and(|(_, _, s)| s == step)) {
                let step = step.unwrap_or(Step::CombatDamage);
                marks.push(format!("-- {} --", words::step_name(phase, step)));
            }
            was = Some((line.turn, phase, step));
            marks
        })
        .collect()
}

/// The step a question belongs to, as the header says it: the view's,
/// but for a division of combat damage. The engine asks that as the step
/// before the damage step hands over to it (declare blockers, or the
/// first-strike damage step; nobody holds priority between, so no board can
/// change), and the damage is the damage step's to assign (CR 510.1): the
/// header said "blockers" over Wild Mongrel's division (Carbon block 3,
/// attempt 32, q105).
fn shown_step(view: &PlayerView, pending: &baylee_engine::choice::Pending) -> baylee_view::Step {
    let division = matches!(
        pending,
        baylee_engine::choice::Pending::ChooseNumber {
            reason: baylee_engine::choice::NumberPrompt::CombatDamage { .. },
            ..
        }
    );
    if division {
        damage_step_ahead(view)
    } else {
        view.step
    }
}

/// The combat damage step a division asked now is for: the first-strike
/// step when declare blockers hands over to one (a creature in combat has
/// first strike or double strike, CR 510.4), the regular one otherwise.
pub(crate) fn damage_step_ahead(view: &PlayerView) -> baylee_view::Step {
    use baylee_cards_dsl::KeywordSet;
    let strikes_first = |id: ObjectId| {
        view.object(id).is_some_and(|o| {
            o.keywords & (KeywordSet::FIRST_STRIKE.bits() | KeywordSet::DOUBLE_STRIKE.bits()) != 0
        })
    };
    match view.step {
        baylee_view::Step::DeclareBlockers
            if view
                .combat
                .attackers
                .iter()
                .map(|a| a.creature)
                .chain(view.combat.blockers.iter().map(|b| b.blocker))
                .any(strikes_first) =>
        {
            baylee_view::Step::CombatDamageFirst
        }
        _ => baylee_view::Step::CombatDamage,
    }
}

/// An object's name, with what a face-down object is instead of one.
fn object_name(object: &PublicObject) -> String {
    if object.status.is_face_down() {
        return match object.card {
            Some(card) => baylee_cards::by_index(card.index)
                .and_then(|def| def.faces.get(usize::from(card.face)))
                .map_or_else(
                    || "face-down card".to_string(),
                    |face| format!("face-down card (it is {})", face.name),
                ),
            None => "face-down card".into(),
        };
    }
    if object.name.is_empty() {
        "an unnamed object".into()
    } else {
        object.name.to_string()
    }
}

#[cfg(test)]
pub(crate) mod tests;
