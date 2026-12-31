//! The mana stream: how the player paid for things, written for the
//! Mana-AI (#574, `baylee_protocol::mana`, `docs/protocol/records.md`
//! §"Mana payments for training").
//!
//! The table tells the [`ManaStream`] what happens to a payment as it
//! happens: the suggestion shown, the player's edits, Pay, each action that
//! leaves the client, the record lines the engine says they became
//! (`SeatInputs`), a refusal, a cast taken back. The stream builds one
//! [`mana::Payment`] line from them and keeps it until the interface sends
//! it ([`ManaStream::take_batch`]). It writes nothing until the engine has
//! told the seat a record line: a table that tells none (the client's own
//! against the house, Tower, an older engine) keeps no stream, because its
//! lines could not be joined to a record.
//!
//! Pure: the caller hands in the time, as milliseconds on its own monotonic
//! clock, and the payment's facts already read off the view.

use std::collections::VecDeque;

use baylee_client_core::manaplan;
use baylee_core::ids::ObjectId;
use baylee_core::mana::ManaColor;
use baylee_engine::choice::{PaymentStep, PlayerAction};
use baylee_protocol::mana::{self, By, Happened, How, Outcome, Sent};

/// The most finished lines kept while they cannot be sent (no gateway, a
/// gateway that does not take them); the oldest go first.
pub const MAX_WAITING: usize = 256;

/// The most actions remembered as sent and not yet told applied.
const MAX_OUTSTANDING: usize = 64;

/// An object id as the record writes it: the `u32` behind it.
#[must_use]
pub fn wire_id(id: ObjectId) -> u32 {
    serde_json::to_value(id)
        .ok()
        .and_then(|v| v.as_u64())
        .and_then(|v| u32::try_from(v).ok())
        .unwrap_or(u32::MAX)
}

/// A colour as the stream writes it.
#[must_use]
pub const fn color(color: ManaColor) -> mana::Color {
    match color {
        ManaColor::White => mana::Color::W,
        ManaColor::Blue => mana::Color::U,
        ManaColor::Black => mana::Color::B,
        ManaColor::Red => mana::Color::R,
        ManaColor::Green => mana::Color::G,
        ManaColor::Colorless => mana::Color::C,
    }
}

/// Colours as letters, `WUBRGC` order kept as given, each once.
#[must_use]
pub fn letters(colors: &[ManaColor]) -> String {
    const LETTERS: [char; 6] = ['W', 'U', 'B', 'R', 'G', 'C'];
    let mut out = String::with_capacity(colors.len());
    for c in colors {
        let letter = LETTERS[c.index()];
        if !out.contains(letter) {
            out.push(letter);
        }
    }
    out
}

/// Which action taps a source, as the stream writes it.
#[must_use]
pub const fn tap_way(tap: manaplan::Tap) -> mana::TapWay {
    match tap {
        manaplan::Tap::Intrinsic => mana::TapWay::Intrinsic,
        manaplan::Tap::Ability(index) => mana::TapWay::Ability(index),
    }
}

/// A plan's step as the stream writes it.
#[must_use]
pub fn step(step: &manaplan::Step) -> mana::Step {
    mana::Step {
        source: wire_id(step.source),
        tap: tap_way(step.tap),
        color: step.color.map(color),
        second: step.second.map(color),
    }
}

/// A source as the client read it, as the stream writes it (M6).
#[must_use]
pub fn source(source: &manaplan::Source, card: Option<mana::Card>) -> mana::Source {
    mana::Source {
        id: wire_id(source.id),
        card,
        tap: tap_way(source.tap),
        colors: letters(&source.colors),
        amount: source.amount,
        bundle: source.bundle,
        priced: source.priced,
        snow: source.snow,
        dear: source.dear.as_ref().map(|d| mana::Dear {
            tap: tap_way(d.tap),
            colors: letters(&d.colors),
            amount: d.amount,
        }),
        converter: source.converter.as_ref().map(|c| mana::Converter {
            tap: tap_way(c.tap),
            cost: notation(&c.cost),
            colors: letters(&c.colors),
            bundle: c.bundle,
            picks: c.picks,
        }),
        bonus: letters(&source.bonus),
        fodder: source.fodder.as_ref().map(|f| mana::Fodder {
            candidates: f.candidates.iter().copied().map(wire_id).collect(),
            taps_self: f.taps_self,
        }),
        preserve: source.preserve,
    }
}

/// A cost in mana notation; nothing owed is `{0}`.
#[must_use]
pub fn notation(cost: &baylee_core::mana::ManaCost) -> String {
    let text = cost.to_string();
    if text.is_empty() {
        "{0}".to_owned()
    } else {
        text
    }
}

/// The taps of a `PayWindow`, in order, each with the colour its answer
/// gave, where one followed it.
fn window_taps(steps: &[PaymentStep]) -> Vec<manaplan::Step> {
    let mut taps: Vec<manaplan::Step> = Vec::new();
    for payment_step in steps {
        match payment_step {
            PaymentStep::ActivateManaAbility { source } => taps.push(manaplan::Step {
                source: *source,
                tap: manaplan::Tap::Intrinsic,
                color: None,
                second: None,
            }),
            PaymentStep::ActivateAbility {
                source,
                ability_index,
            } => taps.push(manaplan::Step {
                source: *source,
                tap: manaplan::Tap::Ability(*ability_index),
                color: None,
                second: None,
            }),
            PaymentStep::ChooseColor(answer) => {
                if let Some(last) = taps.last_mut() {
                    if last.color.is_none() {
                        last.color = Some(*answer);
                    } else if last.second.is_none() {
                        last.second = Some(*answer);
                    }
                }
            }
            _ => {}
        }
    }
    taps
}

/// What a payment is, read off the view as its suggestion is first shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opening {
    /// What it pays for.
    pub paying: mana::Paying,
    /// The spell or the permanent paid for, as the engine names it.
    pub object: Option<ObjectId>,
    /// How it goes to the engine.
    pub route: mana::Route,
    /// Whether the engine offered it.
    pub offered: mana::Offered,
    /// What is owed, in notation.
    pub cost: String,
    /// The mana floating, `W U B R G C`.
    pub pool: [u8; 6],
    /// The payer's life.
    pub life: i32,
    /// Whether it is the payer's turn.
    pub own_turn: bool,
    /// The suggestion as shown.
    pub suggestion: Vec<manaplan::Step>,
    /// Every way to make mana the client read.
    pub sources: Vec<mana::Source>,
    /// The payer's other cards in hand.
    pub hand: Vec<mana::Card>,
}

/// An action sent and not yet told applied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Waiting {
    /// A tap of the open payment, by its place among the taps.
    Tap(usize),
    /// The action that ends the open payment.
    Closing,
    /// Something of the open payment that is not a tap (a colour answer).
    Other,
    /// A tap for no payment, by its place among the finished lines.
    Stray(usize),
    /// An action that is no part of a payment: its line is told too, and
    /// must not be taken for a payment's.
    Foreign,
}

/// A payment being made.
#[derive(Clone, Debug)]
struct Open {
    payment: mana::Payment,
    /// The suggestion's steps, to tell a plan's tap from a hand's.
    suggestion: Vec<manaplan::Step>,
    /// Whether the player changed anything.
    edited: bool,
    /// Whether the closing action was sent.
    closing_sent: bool,
    /// Whether a cast-first payment's cast was sent.
    cast_sent: bool,
    /// The taps the player chose themselves, as they stood at Pay; `None`
    /// before Pay. After Pay the taps are the draft's, and one neither
    /// chosen nor suggested is the draft's own refill, not the player's.
    chosen: Option<Vec<manaplan::Step>>,
    /// The object paid for, as the engine names it.
    object: Option<ObjectId>,
}

impl Open {
    /// Whether the player said Pay and the draft is still theirs to pay
    /// with: no refusal has handed it back since.
    fn paid_on(&self) -> bool {
        self.chosen.is_some()
            && !self
                .payment
                .events
                .iter()
                .rev()
                .take_while(|e| e.what != Happened::Pay)
                .any(|e| e.what == Happened::Refused)
    }
}

/// One seat's mana stream for one game.
#[derive(Clone, Debug, Default)]
pub struct ManaStream {
    /// Whether the engine told this seat a record line: no stream without.
    told: bool,
    /// When the stream began, on the caller's clock.
    began: Option<u64>,
    /// The next payment's number.
    next_id: u32,
    /// The payment being made.
    open: Option<Open>,
    /// Finished lines not yet handed to the sender.
    waiting: VecDeque<mana::Line>,
    /// The stream index of `waiting[0]`.
    waiting_from: u32,
    /// The last record line the seat was told.
    last_n: Option<u64>,
    /// Actions sent and not yet told applied, oldest first.
    sent: VecDeque<Waiting>,
}

impl ManaStream {
    /// Whether the stream writes: the engine told the seat a line.
    #[must_use]
    pub const fn writes(&self) -> bool {
        self.told
    }

    fn since(&mut self, now_ms: u64) -> u64 {
        let began = *self.began.get_or_insert(now_ms);
        now_ms.saturating_sub(began)
    }

    fn dt(open: &Open, t: u64) -> u32 {
        u32::try_from(t.saturating_sub(open.payment.t)).unwrap_or(u32::MAX)
    }

    fn event(&mut self, now_ms: u64, what: Happened) {
        let t = self.since(now_ms);
        if let Some(open) = &mut self.open
            && open.payment.events.len() < mana::MAX_EVENTS
        {
            let dt = Self::dt(open, t);
            open.payment.events.push(mana::Event { dt, what });
        }
    }

    /// The engine told the seat the record lines its inputs became.
    pub fn told(&mut self, applied: &[(u64, By)], now_ms: u64) {
        if applied.is_empty() {
            return;
        }
        self.told = true;
        for &(n, by) in applied {
            if self.last_n.is_some_and(|last| n <= last) {
                continue;
            }
            self.last_n = Some(n);
            self.event(now_ms, Happened::Applied { n, by });
            if by != By::Seat {
                continue;
            }
            match self.sent.pop_front() {
                Some(Waiting::Tap(at)) => {
                    if let Some(tap) = self.open.as_mut().and_then(|o| o.payment.taps.get_mut(at)) {
                        tap.n = Some(n);
                    }
                    self.cover(n);
                }
                Some(Waiting::Other) => self.cover(n),
                Some(Waiting::Closing) => {
                    // A window's taps go as the one action that closes it.
                    if let Some(open) = &mut self.open {
                        for tap in open.payment.taps.iter_mut().filter(|t| t.n.is_none()) {
                            tap.n = Some(n);
                        }
                    }
                    self.cover(n);
                    self.finish(Outcome::TakenWhole, now_ms);
                }
                Some(Waiting::Stray(at)) => {
                    if let Some(mana::Line::Stray(stray)) = self.waiting.get_mut(at) {
                        stray.n = Some(n);
                    }
                }
                Some(Waiting::Foreign) | None => {}
            }
        }
    }

    /// Widens the open payment's record lines to `n`.
    fn cover(&mut self, n: u64) {
        if let Some(open) = &mut self.open {
            open.payment.paid_n = Some(match open.payment.paid_n {
                Some([first, last]) => [first.min(n), last.max(n)],
                None => [n, n],
            });
        }
    }

    /// A payment's suggestion is shown: opens it, or, while the player has
    /// not touched it, takes the latest suggestion as the one they saw.
    pub fn shown(&mut self, mut opening: Opening, now_ms: u64) {
        if !self.told {
            return;
        }
        // Held to the contract's bounds here, so a batch is never refused
        // for a board larger than they allow.
        opening.suggestion.truncate(mana::MAX_STEPS);
        opening.sources.truncate(mana::MAX_SOURCES);
        opening.hand.truncate(mana::MAX_HAND);
        // Another payment's suggestion: the one before is over. The window a
        // cast-first cast opened is the same payment going on.
        let another = self.open.as_ref().is_some_and(|open| {
            let same =
                open.object == opening.object && open.payment.paying.what == opening.paying.what;
            !(same || (open.cast_sent && opening.paying.what == mana::Paid::Spell))
        });
        if another {
            self.finish(Outcome::Cancelled, now_ms);
        }
        let t = self.since(now_ms);
        if let Some(open) = &mut self.open {
            // Shown again unchanged (each view of the same window) is no
            // news; changed while untouched, it is what the player now sees.
            // Once the player said Pay on one, that one stands as it does
            // once touched: the window a cast-first cast opens is paid with
            // what they confirmed, whatever it suggests itself.
            if !open.edited
                && open.payment.taps.is_empty()
                && !open.closing_sent
                && (!open.paid_on() || open.suggestion.is_empty())
                && open.suggestion != opening.suggestion
            {
                open.payment.suggestion = opening.suggestion.iter().map(step).collect();
                open.suggestion = opening.suggestion;
                open.payment.sources = opening.sources;
                open.payment.hand = opening.hand;
                let dt = Self::dt(open, t);
                open.payment.events.push(mana::Event {
                    dt,
                    what: Happened::Shown,
                });
            }
            return;
        }
        let id = self.next_id;
        self.next_id += 1;
        let object = opening.object;
        self.open = Some(Open {
            payment: mana::Payment {
                id,
                t,
                paying: opening.paying,
                route: opening.route,
                offered: opening.offered,
                after_n: self.last_n,
                cost: opening.cost,
                pool: opening.pool,
                life: opening.life,
                own_turn: opening.own_turn,
                suggestion: opening.suggestion.iter().map(step).collect(),
                sources: opening.sources,
                hand: opening.hand,
                taps: Vec::new(),
                struck: Vec::new(),
                paid_n: None,
                result: Outcome::Cancelled,
                times: mana::Times::default(),
                events: vec![mana::Event {
                    dt: 0,
                    what: Happened::Shown,
                }],
            },
            suggestion: opening.suggestion,
            edited: false,
            closing_sent: false,
            cast_sent: false,
            chosen: None,
            object,
        });
    }

    /// The player edited the open payment's draft: `what` is a
    /// [`Happened::Stage`], `Strike`, `Unstage`, `Reset` or `Color`.
    pub fn edited(&mut self, what: Happened, now_ms: u64) {
        let t = self.since(now_ms);
        let Some(open) = &mut self.open else {
            return;
        };
        open.edited = true;
        let dt = Self::dt(open, t);
        open.payment.times.first_touch.get_or_insert(dt);
        match what {
            Happened::Strike { source } if !open.payment.struck.contains(&source) => {
                open.payment.struck.push(source);
            }
            Happened::Unstage { source } => open.payment.struck.retain(|s| *s != source),
            Happened::Reset => open.payment.struck.clear(),
            _ => {}
        }
        self.event(now_ms, what);
    }

    /// The player said Pay (or armed the payment with a click), with the
    /// taps they had chosen themselves by then: what tells a hand's tap from
    /// the suggestion's when the taps go.
    ///
    /// Said once: the draft paying the window its cast-first cast opened is
    /// the same Pay going through, not a second one. Only after a refusal,
    /// when the draft comes back to the player, can Pay be said again.
    pub fn pay(&mut self, chosen: &[manaplan::Step], now_ms: u64) {
        let t = self.since(now_ms);
        if let Some(open) = &mut self.open {
            if open.paid_on() {
                return;
            }
            let dt = Self::dt(open, t);
            open.payment.times.pay.get_or_insert(dt);
            open.chosen = Some(chosen.to_vec());
        }
        self.event(now_ms, Happened::Pay);
    }

    /// Whether the player chose `source` themselves.
    fn chose(&self, source: ObjectId) -> bool {
        self.open
            .as_ref()
            .and_then(|o| o.chosen.as_ref())
            .is_some_and(|chosen| chosen.iter().any(|s| s.source == source))
    }

    /// An action left the client: every one the seat sends, because the
    /// engine tells a record line for each, and a line must be matched to
    /// its own action. `mana_tap` says whether a `ActivateAbility` is a mana
    /// ability (the client reads that off `LegalActions`).
    pub fn sent(&mut self, action: &PlayerAction, mana_tap: bool, now_ms: u64) {
        if !self.told {
            self.queue(Waiting::Foreign);
            return;
        }
        let object = self.open.as_ref().and_then(|o| o.object);
        let paid = self.open.as_ref().map(|o| o.payment.paying.clone());
        match action {
            PlayerAction::PayWindow { steps } if self.open.is_some() => {
                let taps = window_taps(steps);
                let taps: Vec<(manaplan::Step, bool)> = taps
                    .into_iter()
                    .map(|tap| {
                        let chosen = self.chose(tap.source);
                        (tap, chosen)
                    })
                    .collect();
                self.sent_closing(Sent::PayWindow, &taps, now_ms);
            }
            PlayerAction::CastSpell { card }
            | PlayerAction::Suspend { card, .. }
            | PlayerAction::Foretell { card, .. }
                if object == Some(*card) =>
            {
                // Cast before its mana: a card offered as payable only, or one
                // whose payment is a window already. A castable card cast with
                // no tap made was paid from the pool, and its cast ends it.
                let first = self.open.as_ref().is_some_and(|o| {
                    o.payment.taps.is_empty()
                        && !o.cast_sent
                        && (o.payment.route != mana::Route::TapFirst
                            || o.payment.offered == mana::Offered::Payable)
                });
                if first {
                    self.sent_cast_first(now_ms);
                } else {
                    self.sent_closing(Sent::Cast, &[], now_ms);
                }
            }
            PlayerAction::ActivateAbility {
                source,
                ability_index,
            } if object == Some(*source)
                && paid.as_ref().is_some_and(|p| {
                    p.what == mana::Paid::Ability && p.ability == Some(*ability_index)
                }) =>
            {
                self.sent_closing(Sent::Activate, &[], now_ms);
            }
            PlayerAction::ActivateManaAbility { source } => {
                let tap = manaplan::Step {
                    source: *source,
                    tap: manaplan::Tap::Intrinsic,
                    color: None,
                    second: None,
                };
                let chosen = self.chose(*source);
                self.sent_tap(&tap, chosen, now_ms);
            }
            PlayerAction::ActivateAbility {
                source,
                ability_index,
            } if mana_tap => {
                let tap = manaplan::Step {
                    source: *source,
                    tap: manaplan::Tap::Ability(*ability_index),
                    color: None,
                    second: None,
                };
                let chosen = self.chose(*source);
                self.sent_tap(&tap, chosen, now_ms);
            }
            PlayerAction::ChooseColor(answer) if self.open.is_some() => {
                self.sent_color(*answer, now_ms);
            }
            PlayerAction::CancelCast if self.open.is_some() => {
                self.queue(Waiting::Foreign);
                self.cancelled(now_ms);
            }
            _ => self.queue(Waiting::Foreign),
        }
    }

    /// Remembers an action sent, while there is room.
    fn queue(&mut self, waiting: Waiting) {
        if self.sent.len() < MAX_OUTSTANDING {
            self.sent.push_back(waiting);
        }
    }

    /// How a tap of the open payment was chosen: a step of the suggestion as
    /// it stood, the suggestion's source with another colour, the player's
    /// own, or one the draft put in after the suggestion was shown (what
    /// pays instead of a struck source).
    fn how(open: &Open, tap: &manaplan::Step, chosen: bool) -> How {
        if chosen {
            return How::Hand;
        }
        // A colour not said yet (a tap whose question comes after it) is not
        // a change: the answer, when it comes, says ([`Self::sent_color`]).
        match open.suggestion.iter().find(|s| s.source == tap.source) {
            Some(s)
                if s.tap == tap.tap
                    && (tap.color.is_none() || s.color == tap.color)
                    && (tap.second.is_none() || s.second == tap.second) =>
            {
                How::Plan
            }
            Some(_) => How::PlanEdited,
            None if open.chosen.is_some() => How::Replanned,
            None => How::Hand,
        }
    }

    /// A tap of the open payment left the client; `chosen` when the player
    /// chose that source themselves. A tap with no payment open is a stray
    /// one (mana asked for by itself).
    fn sent_tap(&mut self, tap: &manaplan::Step, chosen: bool, now_ms: u64) {
        if !self.told {
            return;
        }
        let t = self.since(now_ms);
        let Some(open) = &mut self.open else {
            self.keep(mana::Line::Stray(mana::Stray {
                t,
                step: step(tap),
                n: None,
            }));
            if self.sent.len() < MAX_OUTSTANDING {
                self.sent.push_back(Waiting::Stray(self.waiting.len() - 1));
            }
            return;
        };
        let dt = Self::dt(open, t);
        open.payment.times.first_tap.get_or_insert(dt);
        if open.payment.taps.len() < mana::MAX_STEPS {
            open.payment.taps.push(mana::Tap {
                step: step(tap),
                how: Self::how(open, tap, chosen),
                n: None,
            });
            let at = open.payment.taps.len() - 1;
            self.queue(Waiting::Tap(at));
        } else {
            self.queue(Waiting::Foreign);
        }
        self.event(
            now_ms,
            Happened::Sent {
                action: Sent::Tap,
                source: Some(wire_id(tap.source)),
            },
        );
    }

    /// A colour answer of the open payment left the client.
    fn sent_color(&mut self, answer: ManaColor, now_ms: u64) {
        let Some(open) = &mut self.open else {
            return;
        };
        // The colour a tap that asks was made for: its step says it now.
        if let Some(last) = open.payment.taps.last_mut()
            && last.n.is_none()
            && last.step.color.is_none()
        {
            last.step.color = Some(color(answer));
            let plan = open
                .suggestion
                .iter()
                .find(|s| wire_id(s.source) == last.step.source)
                .map(step);
            if last.how == How::Plan && plan.is_some_and(|p| p.color != last.step.color) {
                last.how = How::PlanEdited;
            }
        }
        if self.sent.len() < MAX_OUTSTANDING {
            self.sent.push_back(Waiting::Other);
        }
        self.event(
            now_ms,
            Happened::Sent {
                action: Sent::Color,
                source: None,
            },
        );
        self.event(
            now_ms,
            Happened::Color {
                color: color(answer),
            },
        );
    }

    /// The cast of a cast-first payment left the client: the window it
    /// opens is where the taps go.
    fn sent_cast_first(&mut self, now_ms: u64) {
        let Some(open) = &mut self.open else {
            return;
        };
        open.cast_sent = true;
        open.payment.route = mana::Route::CastFirst;
        if self.sent.len() < MAX_OUTSTANDING {
            self.sent.push_back(Waiting::Other);
        }
        self.event(
            now_ms,
            Happened::Sent {
                action: Sent::Cast,
                source: None,
            },
        );
    }

    /// The action that ends the open payment left the client: the cast or
    /// activation after the taps, or a window's taps as one `PayWindow`
    /// (`taps`, each with whether the player chose it).
    fn sent_closing(&mut self, action: Sent, taps: &[(manaplan::Step, bool)], now_ms: u64) {
        let t = self.since(now_ms);
        let Some(open) = &mut self.open else {
            return;
        };
        let dt = Self::dt(open, t);
        open.payment.times.done = Some(dt);
        if !taps.is_empty() {
            open.payment.times.first_tap.get_or_insert(dt);
        }
        for (tap, chosen) in taps {
            if open.payment.taps.len() < mana::MAX_STEPS {
                let how = Self::how(open, tap, *chosen);
                open.payment.taps.push(mana::Tap {
                    step: step(tap),
                    how,
                    n: None,
                });
            }
        }
        open.closing_sent = true;
        if self.sent.len() < MAX_OUTSTANDING {
            self.sent.push_back(Waiting::Closing);
        }
        self.event(
            now_ms,
            Happened::Sent {
                action,
                source: None,
            },
        );
    }

    /// The engine refused the action last sent. A refused closing action
    /// ends the payment as refused; anything else stays open, as the
    /// player tries again.
    pub fn refused(&mut self, now_ms: u64) {
        let Some(last) = self.sent.pop_back() else {
            return;
        };
        self.event(now_ms, Happened::Refused);
        match last {
            Waiting::Closing => {
                // A window comes back with the draft kept: the payment is
                // the same one, sent again.
                // Its taps, which went with it, were never made.
                if let Some(open) = &mut self.open {
                    open.closing_sent = false;
                    open.payment.taps.retain(|t| t.n.is_some());
                }
            }
            Waiting::Tap(at) => {
                if let Some(open) = &mut self.open
                    && at + 1 == open.payment.taps.len()
                {
                    open.payment.taps.pop();
                }
            }
            Waiting::Other | Waiting::Stray(_) | Waiting::Foreign => {}
        }
    }

    /// The draft went without being paid (another deed armed, the window
    /// closed): a payment nothing was sent for is called off. One whose
    /// Pay was said, or whose cast went first, goes on as its run or its
    /// window does.
    pub fn left(&mut self, now_ms: u64) {
        let idle = self.open.as_ref().is_some_and(|o| {
            o.payment.times.pay.is_none()
                && o.payment.taps.is_empty()
                && !o.cast_sent
                && !o.closing_sent
        });
        if idle {
            self.finish(Outcome::Cancelled, now_ms);
        }
    }

    /// The player took the cast back, or called the payment off.
    pub fn cancelled(&mut self, now_ms: u64) {
        self.event(now_ms, Happened::CancelCast);
        self.finish(Outcome::Cancelled, now_ms);
    }

    /// The open payment is over: its result read from what happened, and
    /// the line kept for sending.
    fn finish(&mut self, ended: Outcome, now_ms: u64) {
        let t = self.since(now_ms);
        let Some(open) = self.open.take() else {
            return;
        };
        let mut payment = open.payment;
        payment.result = match ended {
            Outcome::TakenWhole => {
                let plan = payment.taps.iter().any(|t| t.how != How::Hand);
                let hand = payment.taps.iter().any(|t| t.how != How::Plan);
                if !plan && !payment.taps.is_empty() {
                    Outcome::Declined
                } else if hand || open.edited {
                    Outcome::TakenChanged
                } else {
                    Outcome::TakenWhole
                }
            }
            other => other,
        };
        if payment.times.done.is_none() {
            payment.times.done =
                Some(u32::try_from(t.saturating_sub(payment.t)).unwrap_or(u32::MAX));
        }
        // What was sent for it and is still to be told is no longer its.
        self.sent.retain(|w| matches!(w, Waiting::Stray(_)));
        self.keep(mana::Line::Payment(Box::new(payment)));
    }

    fn keep(&mut self, line: mana::Line) {
        if self.waiting.len() >= MAX_WAITING {
            self.waiting.pop_front();
            self.waiting_from += 1;
            for w in &mut self.sent {
                if let Waiting::Stray(at) = w {
                    *at = at.saturating_sub(1);
                }
            }
        }
        self.waiting.push_back(line);
    }

    /// The finished lines not yet sent, from their index in the stream, at
    /// most [`mana::MAX_LINES`]; `None` when there are none. A stray tap
    /// still waiting to be told its record line is not handed out yet. The
    /// lines stay until [`Self::answered`] says the gateway kept them.
    #[must_use]
    pub fn batch(&self) -> Option<(u32, Vec<mana::Line>)> {
        let ready = self
            .waiting
            .iter()
            .enumerate()
            .take_while(|(at, _)| !self.sent.contains(&Waiting::Stray(*at)))
            .take(mana::MAX_LINES)
            .map(|(_, line)| line.clone())
            .collect::<Vec<_>>();
        (!ready.is_empty()).then_some((self.waiting_from, ready))
    }

    /// What the gateway answered a batch of `len` lines from `from`: it now
    /// holds `kept` lines of the stream. When that is where the batch ends,
    /// its lines are dropped here. Otherwise the gateway's stream is not this
    /// one's count: another client wrote lines before (this table was
    /// started again mid-game), or lines this one counted as sent never
    /// arrived. Nothing of this batch was kept then, so what is waiting is
    /// numbered on from where the gateway is and goes again.
    pub fn answered(&mut self, from: u32, len: usize, kept: u32) {
        let end = from.saturating_add(u32::try_from(len).unwrap_or(u32::MAX));
        if kept == end {
            self.sent_through(kept);
        } else {
            self.waiting_from = kept;
        }
    }

    /// The gateway holds the stream's first `kept` lines: those are dropped
    /// here.
    fn sent_through(&mut self, kept: u32) {
        while self.waiting_from < kept && !self.waiting.is_empty() {
            self.waiting.pop_front();
            self.waiting_from += 1;
            for w in &mut self.sent {
                if let Waiting::Stray(at) = w {
                    *at = at.saturating_sub(1);
                }
            }
        }
        self.waiting_from = self.waiting_from.max(kept);
    }

    /// Drops the `at`th line waiting to be sent: one the contract refuses,
    /// which would be refused every time. The lines after it keep their
    /// place in the stream.
    pub fn drop_line(&mut self, at: usize) {
        if self.waiting.remove(at).is_none() {
            return;
        }
        self.sent.retain(|w| *w != Waiting::Stray(at));
        for w in &mut self.sent {
            if let Waiting::Stray(later) = w
                && *later > at
            {
                *later -= 1;
            }
        }
    }

    /// Whether a payment is open.
    #[must_use]
    pub const fn paying(&self) -> bool {
        self.open.is_some()
    }
}

#[cfg(test)]
mod tests;
