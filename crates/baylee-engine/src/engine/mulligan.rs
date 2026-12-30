//! The opening mulligans, which every seat answers at once.
//!
//! House rule 4 (`house_rules_tests`). CR 103.5 has the starting player
//! declare first and each other player in turn order after them, and only
//! then do all who chose to mulligan take them at the same time, over and
//! over until nobody does. That makes every seat wait for the ones before
//! it, at every round. Here nobody waits for anybody (#257): every seat is
//! asked its own question from the start, answers it when it likes, and is
//! shown its new hand at once. Turn 1 begins once every seat has kept or
//! left; a seat that has left does not begin it (CR 800.4k).
//!
//! Each seat's shuffles run on its own stream ([`GameRng::for_seat`]), so
//! the hands a seat is dealt depend only on its own answers, never on
//! whether it answered before or after the seat beside it.
//!
//! While the window is open [`Engine::pending`] shows the lowest seat still
//! deciding, so a caller that only knows `pending()` still gets through it
//! one seat at a time; [`Engine::pending_for`] and [`Engine::awaited`] are
//! what a host that asks everyone at once reads. The machine does not run
//! until the window closes: nothing happens in a game before turn 1.

use super::{Engine, EngineError};
use crate::choice::{ArrangePrompt, ChoicePrompt, Pending, PlayerAction};
use crate::event::{Cause, LossReason};
use crate::rng::GameRng;
use crate::sba;
use crate::state::CardLookup;
use crate::zone::{ZoneLocation, ZonePosition};
use baylee_core::ids::{PlayerId, SeatSet};

mod scry;

/// Kind of CR 103.6 pre-game opening-hand action offered to a seat.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum OpeningHandAction {
    /// Gemstone Caverns (`CR 103.6a`, non-starting player only).
    GemstoneCaverns,
    /// Begin the game on the battlefield (*Leyline* cycle, `CR 103.6a`).
    Battlefield,
    /// Reveal until the first turn begins and trigger at the first upkeep
    /// (*Chancellor* cycle / *Sphinx of Foresight*, `CR 103.6b`).
    RevealAtFirstUpkeep(&'static [baylee_cards_dsl::Effect]),
}

/// One seat's place in the opening mulligans.
#[derive(Clone, Debug)]
pub(crate) struct SeatMulligan {
    /// What this seat is being asked, a `Mulligan`, `MulliganBottom`, or
    /// an opening scry or hand action (CR 103.6), or `None` while waiting.
    question: Option<Pending>,
    /// An Archenemy declaration waits until both teams have declared.
    redraw: Option<u8>,
    /// The stream this seat's mulligans shuffle with.
    rng: GameRng,
    /// Whether this seat's kept opening hand has been scanned for CR 103.6 actions.
    opening_hand_scanned: bool,
    /// Remaining opening-hand `(card, ability_index, action)` items to offer this seat.
    opening_hand_queue:
        std::collections::VecDeque<(baylee_core::ids::ObjectId, u32, OpeningHandAction)>,
    /// The opening-hand action currently being asked about.
    opening_hand_current: Option<(baylee_core::ids::ObjectId, u32, OpeningHandAction)>,
}

impl SeatMulligan {
    /// Everything about this seat's place that decides what happens next,
    /// folded for [`Engine::snapshot_hash`]. Every field is named, so a new
    /// one does not compile until it is folded or left out on purpose.
    pub(crate) fn fingerprint(&self) -> u64 {
        let Self {
            question,
            redraw,
            rng,
            opening_hand_scanned,
            opening_hand_queue,
            opening_hand_current,
        } = self;
        let (asked, taken, free, count) = match question {
            None if redraw.is_some() => (6, redraw.unwrap_or_default(), false, 0),
            None => (0, 0, false, 0),
            Some(Pending::Mulligan {
                taken,
                next_is_free,
                ..
            }) => (1, *taken, *next_is_free, 0),
            Some(Pending::MulliganBottom { count, .. }) => (2, 0, false, *count),
            Some(Pending::YesNo { .. }) => (3, 0, false, 0),
            Some(Pending::ChooseCards { min, max, .. }) => (4, *min, false, *max),
            // Library order and seat-specific depth are already in the
            // state and Adventure preset hashes. Only the phase is new.
            Some(Pending::Arrange {
                prompt: ArrangePrompt::Scry,
                ..
            }) => (5, 0, false, 0),
            Some(other) => unreachable!("a mulligan window asked {other:?}"),
        };
        let word_pos = rng.word_pos();
        let queue_hash = crate::state::structural_fingerprint(&(
            opening_hand_scanned,
            opening_hand_queue,
            opening_hand_current,
        ));
        [
            asked,
            u64::from(taken),
            u64::from(free),
            u64::from(count),
            word_pos as u64,
            (word_pos >> 64) as u64,
            rng.calls(),
            queue_hash,
        ]
        .into_iter()
        .fold(0, |acc: u64, v| acc.wrapping_mul(31).wrapping_add(v))
    }
}

/// The window as a game opens: every seat asked whether it keeps.
pub(crate) fn open(
    table: &GameRng,
    seats: usize,
    rules: &baylee_core::preset::HouseRules,
) -> Vec<SeatMulligan> {
    (0..seats)
        .map(|seat| SeatMulligan {
            redraw: None,
            question: Some(Pending::Mulligan {
                player: PlayerId::new(seat as u8),
                taken: 0,
                next_is_free: rules.opening_for(seat as u8).free_mulligans > 0,
                // The initial hand bottoms nothing yet (CR 103.5).
                can_take: true,
            }),
            rng: table.for_seat(seat as u8),
            opening_hand_scanned: false,
            opening_hand_queue: std::collections::VecDeque::new(),
            opening_hand_current: None,
        })
        .collect()
}

impl<L: CardLookup, D: crate::engine::LoopDetection> Engine<L, D> {
    /// Whether a seat that has taken `taken` mulligans may take another:
    /// until its hand would open with no cards (CR 103.5), past which the
    /// bottom question asks for more cards than the hand holds and nothing
    /// can answer it. What `Pending::Mulligan::can_take` states.
    pub(crate) fn may_mulligan(&self, player: PlayerId, taken: u8) -> bool {
        self.mulligan_bottom_count(player, taken) < self.house_rules.opening_for(player.get()).cards
    }

    /// The question `seat` is being asked, if it is being asked one.
    ///
    /// During the opening mulligans that is each seat's own; after them, it
    /// is [`Engine::pending`] for the one seat that is asked, and `None` for
    /// every other seat and once the game is over. A query, not an action:
    /// the game still moves only through [`Engine::apply`].
    #[must_use]
    pub fn pending_for(&self, seat: PlayerId) -> Option<&Pending> {
        match &self.mulligans {
            Some(window) if self.state.archenemy().is_some() => {
                let question = window.get(usize::from(seat.get()))?.question.as_ref()?;
                let first = self.pending.asked()?;
                (self.state.turn_member(first, seat)
                    && std::mem::discriminant(question) == std::mem::discriminant(&self.pending))
                .then_some(question)
            }
            Some(window) => window.get(seat.get() as usize)?.question.as_ref(),
            None => (self.decision_actor() == Some(seat)).then_some(&self.pending),
        }
    }

    /// Private information from a choice remains visible to its resource
    /// player and to the actor controlling that player. This does not confer
    /// authority to answer; hosts use `pending_for` for answer packets.
    #[must_use]
    pub fn information_pending_for(&self, seat: PlayerId) -> Option<&Pending> {
        if self.mulligans.is_some() {
            return self.pending_for(seat);
        }
        (self.pending.asked() == Some(seat) || self.decision_actor() == Some(seat))
            .then_some(&self.pending)
    }

    /// Every seat being asked a question right now: all that have not yet
    /// kept during the opening mulligans, the one [`Engine::pending`] names
    /// after them, and nobody once the game is over.
    #[must_use]
    pub fn awaited(&self) -> SeatSet {
        match &self.mulligans {
            Some(_) if self.state.archenemy().is_some() => self
                .state
                .players
                .iter()
                .filter_map(|p| self.pending_for(p.id).map(|_| p.id))
                .collect(),
            Some(window) => window
                .iter()
                .filter_map(|seat| seat.question.as_ref()?.asked())
                .collect(),
            None => self.decision_actor().into_iter().collect(),
        }
    }

    /// An answer while the mulligans are open: a seat's own mulligan
    /// question, or a concession (CR 104.3a). Nothing else is legal before
    /// turn 1.
    #[allow(clippy::too_many_lines)]
    pub(super) fn apply_in_mulligans(
        &mut self,
        player: PlayerId,
        action: PlayerAction,
    ) -> Result<(), EngineError> {
        let seat = player.get() as usize;
        let question = self.pending_for(player).cloned();
        // The seat's own question states what it takes, as every question
        // does (`Pending::answer_fault`); a concession answers none of them
        // and is always legal.
        if !matches!(action, PlayerAction::Concede)
            && let Some(fault) = question.as_ref().and_then(|q| q.answer_fault(&action))
        {
            return Err(fault.into());
        }
        let next = match (question, action) {
            (_, PlayerAction::Concede) => {
                self.mulligans.as_mut().expect("open window")[seat].redraw = None;
                sba::eliminate_player(&mut self.state, player, LossReason::Conceded);
                None
            }
            (Some(Pending::Mulligan { taken, .. }), PlayerAction::MulliganKeep) => {
                let count = self.mulligan_bottom_count(player, taken);
                (count > 0).then_some(Pending::MulliganBottom { player, count })
            }
            (Some(Pending::Mulligan { taken, .. }), PlayerAction::MulliganTake)
                if self.state.archenemy().is_some() =>
            {
                self.mulligans.as_mut().expect("open window")[seat].redraw = Some(taken);
                None
            }
            (Some(Pending::Mulligan { taken, .. }), PlayerAction::MulliganTake) => {
                // Until the opening hand would be zero cards, and no further
                // (CR 103.5): the question says so (`can_take`), and the
                // check above refused a mulligan past it.
                debug_assert!(self.may_mulligan(player, taken), "can_take was checked");
                Some(self.redraw_opening(player, taken)?)
            }
            (Some(Pending::MulliganBottom { .. }), PlayerAction::ChooseObjects { objects }) => {
                // The count, and no card named twice, were the question's
                // (`answer_fault`): `[c, c]` had the right length and both
                // halves in hand, and bottomed one card for two and kept an
                // eighth (CR 103.5). That they are in the hand is the
                // engine's, the question offering the whole hand.
                if !objects.iter().all(|card| self.in_hand(player, *card)) {
                    return Err(EngineError::IllegalAction("card not in hand"));
                }
                for card in objects {
                    self.state.move_object(
                        card,
                        ZoneLocation::Library(player),
                        ZonePosition::Bottom,
                        Cause::Effect,
                    )?;
                }
                None
            }
            (Some(Pending::YesNo { .. }), PlayerAction::YesNo(yes)) => {
                self.apply_opening_hand_yes_no(player, seat, yes)?
            }
            (
                Some(Pending::Arrange {
                    prompt: ArrangePrompt::Scry,
                    ..
                }),
                PlayerAction::Arrange { piles },
            ) => {
                // answer_fault checked the exact partition before any move.
                let [top, bottom] = piles.as_slice() else {
                    return Err(EngineError::MismatchedAction);
                };
                let count = self.opening_scry_depth(player);
                crate::resolve::finish_scry(&mut self.state, player, top, bottom, Some(count));
                None
            }
            (
                Some(Pending::ChooseCards {
                    prompt: ChoicePrompt::OpeningHandAction,
                    ..
                }),
                PlayerAction::ChooseObjects { objects },
            ) => {
                let seat_state = &mut self.mulligans.as_mut().expect("open window")[seat];
                if let Some(card) = objects.first() {
                    let queue = &mut seat_state.opening_hand_queue;
                    let index = queue
                        .iter()
                        .position(|(id, ..)| id == card)
                        .ok_or(EngineError::MismatchedAction)?;
                    seat_state.opening_hand_current = queue.remove(index);
                    self.apply_opening_hand_yes_no(player, seat, true)?
                        .or_else(|| self.opening_choice(player))
                } else {
                    seat_state.opening_hand_queue.clear();
                    None
                }
            }
            (Some(Pending::ChooseCards { .. }), PlayerAction::ChooseObjects { objects }) => {
                if !objects.iter().all(|card| self.in_hand(player, *card)) {
                    return Err(EngineError::IllegalAction("card not in hand"));
                }
                for card in objects {
                    self.state.move_object(
                        card,
                        ZoneLocation::Exile(player),
                        ZonePosition::Top,
                        Cause::Effect,
                    )?;
                    if let Some(window) = self.mulligans.as_mut() {
                        window[seat]
                            .opening_hand_queue
                            .retain(|&(c, _, _)| c != card);
                    }
                }
                self.opening_choice(player)
            }
            (Some(_), _) => return Err(EngineError::MismatchedAction),
            (None, _) => {
                return Err(EngineError::IllegalAction(
                    "this seat has no question before turn 1",
                ));
            }
        };
        if let Some(window) = self.mulligans.as_mut() {
            window[seat].question = next;
        }
        if self.state.archenemy().is_some() {
            self.finish_declarations()?;
        }
        self.settle_mulligans();
        Ok(())
    }

    fn redraw_opening(&mut self, player: PlayerId, taken: u8) -> Result<Pending, EngineError> {
        let hand = self.state.zones.list(ZoneLocation::Hand(player)).clone();
        for card in hand {
            self.state.move_object(
                card,
                ZoneLocation::Library(player),
                ZonePosition::Bottom,
                Cause::Effect,
            )?;
        }
        let window = self.mulligans.as_mut().expect("open window");
        self.state
            .shuffle_library_with(player, &mut window[usize::from(player.get())].rng);
        let opening = self.house_rules.opening_for(player.get());
        self.state
            .deal_opening(player, opening.cards, &self.house_rules.adventure);
        Ok(Pending::Mulligan {
            player,
            taken: taken + 1,
            next_is_free: taken + 1 < opening.free_mulligans,
            can_take: self.may_mulligan(player, taken + 1),
        })
    }

    /// CR 805.3a. Nobody sees a replacement hand while a declaration is due.
    fn finish_declarations(&mut self) -> Result<(), EngineError> {
        if self
            .mulligans
            .iter()
            .flatten()
            .any(|s| matches!(s.question, Some(Pending::Mulligan { .. })))
        {
            return Ok(());
        }
        for n in 0..self.state.players.len() {
            let player = self.state.apnap_player(n);
            let seat = usize::from(player.get());
            let taken = self.mulligans.as_mut().expect("open window")[seat]
                .redraw
                .take();
            if let Some(taken) = taken {
                let question = self.redraw_opening(player, taken)?;
                self.mulligans.as_mut().expect("open window")[seat].question = Some(question);
            }
        }
        Ok(())
    }

    /// Publishes the window's state after an answer: the lowest seat still
    /// deciding as [`Engine::pending`], or, once nobody is, turn 1.
    ///
    /// A concession can leave a side alone at the table, and then the game
    /// is over before it began.
    fn settle_mulligans(&mut self) {
        // A mulligan draws a new hand and a concession takes a player's
        // objects out of the game (CR 800.4a), while the loop that refreshes
        // the projection is not running yet: whoever is asked next, or told
        // the game is over, is shown the board as it now is. That includes
        // the effects of the statics that left with a conceder's permanents,
        // which only the sync drops.
        self.sync_static_effects();
        self.state.refresh_characteristics();
        if let Some(result) = self.game_result() {
            self.mulligans = None;
            self.end_game(result);
            return;
        }
        let Some(window) = &self.mulligans else {
            return;
        };
        let next = if self.state.archenemy().is_some() {
            (0..window.len())
                .filter_map(|n| {
                    window[usize::from(self.state.apnap_player(n).get())]
                        .question
                        .as_ref()
                })
                .min_by_key(|q| !matches!(q, Pending::Mulligan { .. }))
                .cloned()
        } else {
            window.iter().find_map(|seat| seat.question.clone())
        };
        if let Some(question) = next {
            self.pending = question;
            self.awaiting_answer = true;
            return;
        }
        self.state.bind_team_cards();
        // CR 103.6a: after all mulligans are complete, players may take
        // opening-hand actions in turn order starting with the starting player.
        if self.offer_next_opening_hand_action() {
            return;
        }
        self.clear_opening_hand_reveals();
        self.mulligans = None;
        // CR 800.4k: a player who has left does not begin a turn, and the
        // next one in turn order does.
        let first = self.state.turn.active;
        if self.state.players[first.get() as usize].has_lost() {
            self.state.turn.active = self.next_alive_after(first);
        }
        if self.state.planar.is_some() {
            crate::planar::set_starting_plane(&mut self.state);
        }
        self.begin_turn(true);
        self.awaiting_answer = false;
        self.run_until_choice();
    }

    fn apply_opening_hand_yes_no(
        &mut self,
        player: PlayerId,
        seat: usize,
        yes: bool,
    ) -> Result<Option<Pending>, EngineError> {
        let current = self
            .mulligans
            .as_mut()
            .and_then(|w| w.get_mut(seat))
            .and_then(|s| s.opening_hand_current.take());
        let Some((card, _, action)) = current else {
            return Ok(None);
        };
        if !yes || !self.in_hand(player, card) {
            return Ok(None);
        }
        match action {
            OpeningHandAction::GemstoneCaverns => {
                if let Some(obj) = self.state.object_mut(card) {
                    obj.kind = crate::object::ObjectKind::Permanent;
                    obj.set_controller(player);
                }
                self.state.move_object(
                    card,
                    ZoneLocation::Battlefield,
                    ZonePosition::Top,
                    Cause::Effect,
                )?;
                if self
                    .state
                    .object(card)
                    .is_some_and(|o| o.zone == crate::zone::Zone::Battlefield)
                {
                    crate::replacement::put_counters_by(
                        &mut self.state,
                        player,
                        card,
                        baylee_cards_dsl::counters::LUCK,
                        1,
                    );
                }
                let options = self.state.zones.list(ZoneLocation::Hand(player)).clone();
                Ok((!options.is_empty()).then_some(Pending::ChooseCards {
                    player,
                    options,
                    min: 1,
                    max: 1,
                    prompt: crate::choice::ChoicePrompt::Generic,
                    total: None,
                }))
            }
            OpeningHandAction::Battlefield => {
                if let Some(obj) = self.state.object_mut(card) {
                    obj.kind = crate::object::ObjectKind::Permanent;
                    obj.set_controller(player);
                }
                self.state.move_object(
                    card,
                    ZoneLocation::Battlefield,
                    ZonePosition::Top,
                    Cause::Effect,
                )?;
                Ok(None)
            }
            OpeningHandAction::RevealAtFirstUpkeep(effects) => {
                let source_version = self.state.object(card).map_or(0, |o| o.version);
                if let Some(obj) = self.state.object_mut(card)
                    && !obj
                        .riders
                        .contains(&crate::object::Rider::RevealedFromOpeningHand)
                {
                    obj.riders
                        .push(crate::object::Rider::RevealedFromOpeningHand);
                }
                self.state
                    .journal
                    .record(crate::event::GameEvent::Revealed {
                        player,
                        cards: vec![card],
                    });
                self.state.delayed.push(crate::state::DelayedTrigger {
                    controller: player,
                    when: crate::state::DelayedWhen::NextUpkeepOfAnyone,
                    action: crate::state::DelayedAction::Trigger {
                        source: card,
                        source_version,
                        effects,
                        text: crate::text_changes::TextChangeMap::IDENTITY,
                    },
                });
                Ok(None)
            }
        }
    }

    /// CR 805.3b. Only the player sees these options. Every nonempty hand
    /// has the same chance to act, including one without a Leyline. An
    /// action is public and opens another chance until the player passes.
    fn opening_choice(&self, player: PlayerId) -> Option<Pending> {
        self.state.archenemy()?;
        if self.state.zones.list(ZoneLocation::Hand(player)).is_empty() {
            return None;
        }
        let queue = &self.mulligans.as_ref()?[usize::from(player.get())].opening_hand_queue;
        let options: Vec<_> = queue
            .iter()
            .map(|&(card, ..)| card)
            .filter(|&card| self.in_hand(player, card))
            .collect();
        Some(Pending::ChooseCards {
            player,
            min: 0,
            max: u8::from(!options.is_empty()),
            options,
            prompt: ChoicePrompt::OpeningHandAction,
            total: None,
        })
    }

    fn scan_opening_hand(&mut self, p: PlayerId) {
        use baylee_cards_dsl::{AbilityDef, ReplacementRule};
        let seat_idx = usize::from(p.get());
        let mut candidates = std::collections::VecDeque::new();
        for &card in self.state.zones.list(ZoneLocation::Hand(p)) {
            let Some(obj) = self.state.object(card) else {
                continue;
            };
            for (idx, ability) in obj.abilities(&self.lookup).iter().enumerate() {
                let idx_u32 = u32::try_from(idx).unwrap_or(0);
                match ability {
                    AbilityDef::Replacement(
                        ReplacementRule::OpeningHandBattlefieldWithLuckCounterExilingHandCard,
                    ) if !self.state.is_active_player(p) => {
                        candidates.push_back((card, idx_u32, OpeningHandAction::GemstoneCaverns));
                    }
                    AbilityDef::Replacement(ReplacementRule::OpeningHandOnBattlefield) => {
                        candidates.push_back((card, idx_u32, OpeningHandAction::Battlefield));
                    }
                    AbilityDef::Replacement(ReplacementRule::OpeningHandRevealAtFirstUpkeep(
                        effects,
                    )) => {
                        candidates.push_back((
                            card,
                            idx_u32,
                            OpeningHandAction::RevealAtFirstUpkeep(effects),
                        ));
                    }
                    _ => {}
                }
            }
        }
        if let Some(w) = self.mulligans.as_mut() {
            w[seat_idx].opening_hand_scanned = true;
            w[seat_idx].opening_hand_queue = candidates;
        }
    }

    fn offer_next_opening_hand_action(&mut self) -> bool {
        let seats = self.state.players.len();
        let mut first = None;
        for offset in 0..seats {
            let p = self.state.apnap_player(offset);
            if first.is_some_and(|other| !self.state.turn_member(other, p)) {
                break;
            }
            let seat_idx = usize::from(p.get());
            if self.state.has_left(p) {
                continue;
            }
            let scanned = self
                .mulligans
                .as_ref()
                .is_some_and(|w| w[seat_idx].opening_hand_scanned);
            if !scanned {
                self.scan_opening_hand(p);
                // The scan is once per kept hand, after every player's
                // London bottoms, and the queue survives the private scry.
                if self.offer_opening_scry(p) {
                    return true;
                }
            }
            if self.state.archenemy().is_some() {
                if !scanned && let Some(q) = self.opening_choice(p) {
                    if first.is_none() {
                        first = Some(p);
                        self.pending = q.clone();
                        self.awaiting_answer = true;
                    }
                    self.mulligans.as_mut().expect("open window")[seat_idx].question = Some(q);
                }
                continue;
            }
            while let Some((card, ability_idx, action)) = self
                .mulligans
                .as_mut()
                .and_then(|w| w[seat_idx].opening_hand_queue.pop_front())
            {
                if !self.in_hand(p, card) {
                    continue;
                }
                let source = self
                    .state
                    .object(card)
                    .and_then(|o| o.card)
                    .map(|c| baylee_core::ids::AbilityRef::new(c.index, ability_idx));
                let prompt = match action {
                    OpeningHandAction::GemstoneCaverns => crate::choice::YesNoPrompt::Generic,
                    OpeningHandAction::Battlefield => {
                        crate::choice::YesNoPrompt::OpeningHandBattlefield
                    }
                    OpeningHandAction::RevealAtFirstUpkeep(_) => {
                        crate::choice::YesNoPrompt::OpeningHandReveal
                    }
                };
                let q = Pending::YesNo {
                    player: p,
                    prompt,
                    source,
                };
                if let Some(w) = self.mulligans.as_mut() {
                    w[seat_idx].opening_hand_current = Some((card, ability_idx, action));
                    w[seat_idx].question = Some(q.clone());
                }
                self.pending = q;
                self.awaiting_answer = true;
                return true;
            }
        }
        first.is_some()
    }

    pub(crate) fn clear_opening_hand_reveals(&mut self) {
        let seats = self.state.players.len();
        for seat in 0..seats {
            let p = PlayerId::new(seat as u8);
            let hand = self.state.zones.list(ZoneLocation::Hand(p)).clone();
            for card in hand {
                if let Some(obj) = self.state.object_mut(card) {
                    obj.riders
                        .retain(|r| *r != crate::object::Rider::RevealedFromOpeningHand);
                }
            }
        }
    }
}
