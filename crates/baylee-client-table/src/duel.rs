//! The duel's methods: what the table reads off a `Duel`, and what a
//! host's frame or a player's answer does to it.

#[allow(clippy::wildcard_imports)] // the crate root's own vocabulary
use super::*;
use baylee_engine::engine::DecisionNote;

impl Duel {
    /// The result, once the game has one.
    ///
    /// `Pending::GameOver` is the only question that is not a question: it
    /// carries the answer instead of asking for one, and three readers want
    /// it — the veil that darkens a table nobody is playing on any more, the
    /// end screen, and the prompt slip, which uses it to *stop* speaking.
    /// Written once here rather than matched three times.
    #[must_use]
    pub fn ending(&self) -> Option<&baylee_engine::win::GameResult> {
        match self.interaction.as_ref()?.pending() {
            Pending::GameOver(result) => Some(result),
            _ => None,
        }
    }

    fn prompt_for_shelf(&self) -> Option<baylee_client_core::interaction::Prompt> {
        self.cast_menu
            .as_ref()
            .map(CastMenu::prompt)
            .or_else(|| {
                // Read against the view, which shows whose library a
                // question is about when it is another player's.
                self.interaction.as_ref().map(|i| {
                    self.view
                        .as_ref()
                        .map_or_else(|| i.prompt(), |v| i.prompt_in(v))
                        .with_mulligans(&self.mulligans)
                })
            })
            .or_else(|| {
                self.view
                    .as_ref()
                    .and_then(baylee_client_core::interaction::Prompt::after_keeping)
            })
    }

    /// The sentence the shelf speaks, if any: the client's own cast chooser
    /// while it stands, else the question being asked, else — with no
    /// question — the opening-hand wait (`Prompt::after_keeping`). Nothing
    /// once the game is over, which the end screen says instead.
    ///
    /// One method because two systems ask it: the ledge, which draws it, and
    /// the overlay, which rebuilds on it. Two copies of the chain would be
    /// two places for a third source to be added to one of.
    ///
    /// `texts` names the creatures a question is about in the player's
    /// language ([`crate::face::name_of`]); client-core decides which.
    ///
    /// While a vote is in progress the sentence ends with its tally
    /// ([`baylee_client_core::interaction::ballots_line`]), whatever the
    /// question: the voter's own and every waiting seat's alike.
    #[must_use]
    pub fn headline(
        &self,
        lang: baylee_client_core::i18n::Lang,
        texts: &crate::cardtext::CardTexts,
    ) -> Option<String> {
        if self.ending().is_some() {
            return None;
        }
        if self.my_seat_eliminated() {
            return Some(self.after_loss(lang));
        }
        let prompt = self.prompt_for_shelf()?;
        // Whose turn it is, for the one line that changes with it. A seat
        // holds priority on every turn at the table, so the bar has to be
        // told which one this is or it says "Your move" through the whole
        // game. The turn is the deciding player's: deciding for the player
        // whose turn this seat controls (CR 724.5), it is "their" move on
        // their own turn, not a response on somebody else's.
        let turn = self
            .view
            .as_ref()
            .map_or(baylee_client_core::Turn::Mine, |v| {
                baylee_client_core::Turn::for_player(
                    v,
                    baylee_client_core::decision::resource_player(v),
                )
            });
        let name = |id: baylee_core::ids::ObjectId| {
            let view = self.view.as_ref()?;
            Some(crate::face::name_of(view.object(id)?, view, texts))
        };
        if matches!(prompt, baylee_client_core::interaction::Prompt::Priority)
            && let Some(payment) = self
                .view
                .as_ref()
                .and_then(|v| v.owed.filter(|_| v.awaiting == Some(v.seat)))
        {
            return Some(baylee_client_core::interaction::payment_line(lang, payment));
        }
        if matches!(
            prompt,
            baylee_client_core::interaction::Prompt::ChoosePlayer { .. }
        ) && self
            .view
            .as_ref()
            .and_then(|v| v.table?.emperor)
            .is_some_and(|ring| ring.choosing_defender)
        {
            return Some(
                baylee_client_core::i18n::Phrase::EmperorDefend
                    .text(lang)
                    .to_owned(),
            );
        }
        let mut headline = prompt.headline_naming_targets(
            lang,
            turn,
            self.told_statics(),
            self.view.as_ref().is_some_and(|v| v.owed.is_some()),
            &name,
            &|source| {
                Some(crate::choices::target_label(
                    lang,
                    baylee_view::TargetRef::Object(source),
                    crate::choices::FaceNames {
                        view: self.view.as_ref(),
                        texts: Some(texts),
                    },
                    self.told_statics(),
                ))
            },
        );
        if let Some(offer) = self.token_offer(lang, texts) {
            headline = offer;
        }
        if self
            .cast_menu
            .as_ref()
            .is_some_and(|menu| menu.suspend_cost.is_some())
        {
            headline = baylee_client_core::i18n::Phrase::ChooseCardAction
                .text(lang)
                .to_string();
        }
        if let Some(line) = self.view.as_ref().and_then(|view| {
            baylee_client_core::interaction::second_from_the_top_line(&prompt, view, lang)
        }) {
            headline = line;
        }
        // A vote in progress tells every ballot cast so far, to the voter
        // and to every seat waiting on it alike (CR 608.2d, 701.38a); an
        // in-progress APNAP choice sequence tells earlier held choices the
        // same way (CR 101.4b, CR 101.4d).
        if let Some(view) = self.view.as_ref() {
            if let Some(ballots) = baylee_client_core::interaction::ballots_line(
                lang,
                self.reader(),
                view,
                self.told_statics(),
                &name,
            ) {
                headline = format!("{headline} {ballots}");
            }
            if let Some(held) = baylee_client_core::interaction::held_choices_line(
                lang,
                self.reader(),
                view,
                self.told_statics(),
                &name,
            ) {
                headline = format!("{headline} {held}");
            }
        }
        Some(headline)
    }

    /// The line of an offer of other tokens than those about to be created:
    /// the note beside the question names both.
    fn token_offer(
        &self,
        lang: baylee_client_core::i18n::Lang,
        texts: &crate::cardtext::CardTexts,
    ) -> Option<String> {
        self.interaction
            .as_ref()
            .filter(|_| self.cast_menu.is_none())?
            .token_offer(lang, &|token| {
                crate::face::offered_token_name(token, texts, lang)
            })
    }

    /// Whether the stack entry currently at the top of the stack (resolving
    /// next) is the one the player marked with [`Duel::stack_selected`].
    #[must_use]
    pub fn at_marked_stack_top(&self) -> bool {
        self.stack_selected
            .zip(self.view.as_ref().and_then(|v| v.stack.last()))
            .is_some_and(|(marked, top)| marked == top.id)
    }

    /// The marked stack entry, while there is still something to resolve
    /// before it: on the stack and not on top.
    ///
    /// The one reading of the mark that a hold may be built from
    /// ([`Duel::hold_action`]) and a button labelled by
    /// (`hud::stack::entry::spawn_controls`). A mark on top has been reached
    /// ([`Duel::at_marked_stack_top`]), and stopping before it is where the
    /// seat already stands.
    #[must_use]
    pub fn stack_mark_ahead(&self) -> Option<ObjectId> {
        let view = self.view.as_ref()?;
        mark_ahead(self.stack_selected, view)
    }

    /// Queues an action for the host.
    ///
    /// Queuing rather than sending directly keeps every mutation of the game on
    /// one system boundary, which is what lets input handlers stay plain
    /// functions of the board model.
    ///
    /// It is also the one door there is, so this is where an action that has
    /// no place in the question standing stays: [`guard::admits`] decides,
    /// for a click, a drag, a key, the controller and the client's own
    /// standing orders alike. What stays is said in one sentence, where there
    /// is one to say. Returns whether it left.
    pub fn submit(&mut self, action: PlayerAction) -> bool {
        self.send(action, true)
    }

    /// [`Self::submit`] for what the client sends on the player's standing
    /// word and not on a press: kept back, it says nothing.
    pub(crate) fn submit_quietly(&mut self, action: PlayerAction) -> bool {
        self.send(action, false)
    }

    fn send(&mut self, action: PlayerAction, aloud: bool) -> bool {
        if self.link_note.is_some() {
            return false;
        }
        if let Err(held) = baylee_client_core::guard::admits(self.standing(), &action) {
            if aloud {
                self.say_held(held);
            }
            return false;
        }
        if self.refuses_unsettled(&action) {
            return false;
        }
        if self.trigger_sheet.is_some()
            && let PlayerAction::Arrange { piles } = &action
        {
            self.trigger_answer = piles.first().cloned();
        }
        self.note_answer(&action);
        self.note_search(&action);
        if !action.is_automation_setting()
            && self
                .interaction
                .as_ref()
                .is_some_and(|i| i.is_mine() && matches!(i.pending(), Pending::Priority { .. }))
        {
            self.stack_stop_requested = false;
            if self.at_marked_stack_top() {
                self.stack_selected = None;
            }
        }
        if let PlayerAction::SetPriorityHold(hold) = &action {
            self.stack_stop_requested = matches!(
                hold,
                baylee_engine::choice::PriorityHold::UntilTopOfStack { .. }
                    | baylee_engine::choice::PriorityHold::Always
            );
            self.autopilot = None;
        }
        // Whatever was typed belonged to the question just answered.
        self.subtype_filter.clear();
        self.naming.search = baylee_client_core::cardsearch::SearchBox::default();
        self.subtype_group = 0;
        // And so did the last refusal. Cleared here rather than when a new
        // question arrives, because the acting seat is re-sent its own
        // question every time anybody says anything — a refusal would have
        // flashed and been gone before it was read. It stands until this
        // player tries something else.
        self.last_error = None;
        // And so does a chime announcing a question this player is about to
        // answer. The standing orders and the autopilot answer in the same
        // half-frame that installs a question (`poll_host` → `run_autopilot`,
        // both in `DuelSet::Sync`, both ahead of the drain in
        // `DuelSet::Present`), so a question the player never saw makes no
        // sound. A player answering a question they *did* hear reaches this
        // line frames later, when the queue no longer holds it, and the call
        // is then the no-op it should be.
        self.cues.retract(baylee_client_core::cue::Cue::YourMove);
        // And a grant that only hands this action back says nothing
        // (DESIGN-v7 §4.3, rule 3).
        self.cues.note_own_action();
        // A "pay or …" answered yes opens the window "Don't pay" will have
        // to name the price of; any other answer to a yes-or-no forgets it.
        if let PlayerAction::YesNo(yes) = &action
            && let Some(Pending::YesNo { prompt, .. }) =
                self.interaction.as_ref().map(Interaction::pending)
        {
            self.pay_reason = (*yes
                && matches!(
                    prompt,
                    baylee_engine::choice::YesNoPrompt::PayPact { .. }
                        | baylee_engine::choice::YesNoPrompt::PayTax { .. }
                        | baylee_engine::choice::YesNoPrompt::PayMana { .. }
                ))
            .then_some(*prompt);
        }
        // An answer leaves its draft behind: the same question asked again
        // after it is a new one (`Interaction::new_keeping`). A setting is
        // no answer, and the question it leaves standing keeps its draft.
        if !action.is_automation_setting()
            && let Some(i) = self.interaction.as_mut()
        {
            i.mark_sent();
        }
        self.outbox.push(action);
        true
    }

    /// Whether the link note says the ranked game is held waiting for a host, a review, a command, the seats or the verifier.
    pub fn ranked_hold(&self) -> bool {
        self.link_note.is_some_and(|note| {
            matches!(
                note.phrase,
                Phrase::RankedHostHold
                    | Phrase::RankedReviewHold
                    | Phrase::RankedCommandHold
                    | Phrase::RankedSeatsHold
                    | Phrase::RankedVerifierHold
            )
        })
    }

    /// Only Central can pause both clocks. Losing the local link may
    /// leave the last confirmed decision clock running.
    pub fn clock_paused(&self) -> bool {
        self.ranked_clock_running == Some(false)
            || self.link_note.is_some_and(|note| {
                matches!(
                    note.phrase,
                    Phrase::RankedReviewHold | Phrase::RankedSeatsHold | Phrase::RankedVerifierHold
                )
            })
    }

    /// It is `now` for every clock of the table
    /// ([`Passing`](crate::passing::Passing)); none of them moves while Central
    /// holds the game.
    pub fn tell_the_time(&mut self, now: std::time::Duration) {
        let running = !self.clock_paused();
        self.clock.tell(now, running);
        self.seat_clocks.tell(now, running);
        self.lost_seats.tell(now, running);
    }

    /// Takes the ranked game's clocks as Central reports them for the seat `me`: the decision clock, both seats' clocks and whether they run.
    pub fn sync_ranked_clocks(&mut self, me: PlayerId, clocks: &host::RankedClocks) {
        self.ranked_clock_running = Some(clocks.running);
        let ms = |seconds: u16| u32::from(seconds) * 1000;
        self.clock.sync(
            clocks
                .decisions
                .get(usize::from(me.get()))
                .copied()
                .flatten()
                .map(ms),
            true,
        );
        let seats = [PlayerId::new(0), PlayerId::new(1)];
        let decisions = seats
            .into_iter()
            .zip(clocks.decisions)
            .filter_map(|(seat, left)| {
                Some(baylee_view::SeatClock {
                    seat,
                    remaining_ms: ms(left?),
                })
            })
            .collect::<Vec<_>>();
        self.seat_clocks.sync(&decisions);
        let reconnect = seats
            .into_iter()
            .zip(clocks.reconnect)
            .filter_map(|(seat, left)| {
                Some(baylee_view::LostSeat {
                    seat,
                    remaining_ms: Some(ms(left?)),
                })
            })
            .collect::<Vec<_>>();
        self.lost_seats.sync(&reconnect);
    }

    /// Installs the question the host is asking.
    ///
    /// The line this draws is what everything in it obeys: state that belongs
    /// to the *previous question* is cleared, state that belongs to *this
    /// player* is not. The acting seat is re-sent its own question every time
    /// anybody at the table says anything, so a refusal or an armed deed
    /// dropped here would be dropped by the opponent pressing `F6`.
    ///
    /// A method rather than a match arm because that is the only way a test
    /// can ask what a re-sent question does.
    /// A new view of the table.
    ///
    /// Two things beyond storing it, and they are here rather than at the
    /// message loop for the reason [`Self::receive_choice`] is: a method is
    /// the only shape a test can ask a question of. Cards the engine is
    /// *showing* this seat live in no zone the table can draw, so a reveal
    /// opens the sheet that does — on the edge, never per frame. And a life
    /// total that moved exists only as the difference between this view and
    /// the last one, so it has to be read on the edge too: a frame later the
    /// previous total is gone.
    pub fn receive_view(&mut self, view: PlayerView) {
        // A refusal goes with the next answer, and a seat with no question
        // has none to give: the table moving on takes it away instead. Only
        // on a new step, since the view that follows an engine's refusal
        // stands where the refused action did.
        let moved_on = self
            .view
            .as_ref()
            .is_some_and(|last| (last.turn, last.step) != (view.turn, view.step));
        if moved_on && self.interaction.is_none() {
            self.last_error = None;
        }
        self.stack_selected = self
            .stack_selected
            .filter(|id| view.stack.iter().any(|item| item.id == *id));
        // One reading of the difference, two things told about it: the number
        // over the bar and the sound in the room are the same event on the
        // same clock, which is what `Change::started` is for.
        let strikes = baylee_client_core::strike::between(self.view.as_ref(), &view);
        self.strikes.extend(strikes);
        let changes = self.life_flash.read(&view.seats);
        self.cues.note_life(&changes, view.seat);
        let tempted = self.ring_signs.read(&view.seats);
        let steps = self.dungeons.walks.read(&view);
        let map = self.dungeons.open.is_some() || crate::hud::dungeonmap::answers_here(self);
        self.cues.note_journeys(&tempted, &steps, view.seat, map);
        self.dungeons.sealed.extend(steps.completed);
        // The same edge, the second reading: a card that arrived in this hand
        // and a creature that grew exist only as the difference between this
        // view and the last, and a frame later the last one is gone. Unlike
        // the life ledger this one draws nothing, so it is read here and
        // nowhere else.
        let flow = self.tally.read(&view);
        self.cues.note_flow(&flow);
        // Two more readings on the same edge for the priority cue's policy
        // and the turn's click: whether the table moved by somebody else
        // since this seat last acted, and whether the turn passed.
        if baylee_client_core::cue::moved_by_another(self.view.as_ref(), &view) {
            self.cues.note_foreign();
        }
        self.cues.note_turn(view.active, view.turn);
        // The third reading on the same edge, and the one that is a *reset*
        // rather than a difference: the clock is restarted from what this
        // view says, and whether the sounds are re-armed is its own question
        // — see `DecisionClock::RESTART`, which tells a new question from a
        // correction by size, because the view carries no question identity.
        // The shelf counts this seat's own clock only (owner via the PM,
        // 08.10.2026): another seat's time stands beside its plate
        // (`seat_clocks`), and a second copy mid-shelf read as a stray. In
        // the mulligans `awaiting` is this seat while it still decides, so
        // the rule is the same there.
        let mine = view.awaiting == Some(view.seat);
        let left = view.decision_remaining_ms;
        #[cfg(feature = "dev-control")]
        let left = left.or_else(crate::host::dev_clock);
        self.clock.sync(left.filter(|_| mine), mine);
        self.seat_clocks.sync(&view.clocks);
        self.lost_seats.sync(&view.lost);
        self.known_cards.extend(view.cards());
        // My turn beginning brings the camera home (DESIGN-v7 §2.4): an edge
        // read against the view before this one, never a state per frame.
        if baylee_client_core::tableview::comes_home(&baylee_client_core::tableview::HomeEdge {
            me: view.seat,
            active_before: self
                .view
                .as_ref()
                .map(baylee_client_core::decision::turn_focus),
            active_now: Some(baylee_client_core::decision::turn_focus(&view)),
            combat_question_opened: false,
        }) {
            self.visiting = None;
            self.inspection.reset();
            self.follow_pending = None;
        }
        self.follow_the_turn(&view);
        self.end_a_controlled_decision(&view);
        self.follow_moved_grants(&view);
        self.table_mana = manasources::table_mana(&view);
        self.protections.read(&view);
        // A chair shown that this seat no longer controls is shown no
        // longer: the control ended mid-perspective.
        if self.perspective.read(&view) {
            self.perspective_epoch = self.perspective_epoch.wrapping_add(1);
        }
        let statics = self.statics.as_ref();
        self.recall
            .responses
            .see(&view, |a, b| crate::hud::same_team(statics, a, b));
        self.view = Some(view);
        self.settle_search();
        // The view and the question arrive in either order.
        self.list_the_often();
        if self.ending().is_some() {
            self.hovered = None;
            self.hovered_at = None;
        }
        let was_choosing = self.browser.for_choice();
        if let Some(v) = self.view.as_ref() {
            self.browser.saw_reveal(v);
            if baylee_client_core::browser::Browser::asks_nothing_of_the_shown(
                v,
                self.interaction.as_ref(),
            ) {
                self.browser.follow(v, self.interaction.as_ref());
            }
            // If no decision is pending and no cards are being shown to this
            // seat, a `ForChoice` browser has nothing left to answer and must
            // not stay stranded un-dismissible on screen (report 01a23111).
            // One kept over a lost link comes back with its question.
            if self.interaction.is_none()
                && self.kept_draft.is_none()
                && v.looking_at.is_empty()
                && self.browser.for_choice()
            {
                self.browser.follow(v, None);
            }
        }
        self.clear_hover_for_new_browser(was_choosing);
        // The view and the question arrive in either order; capping only
        // ever lowers, so asking on both edges is safe.
        self.cap_x();
        self.refresh_owed_plan();
    }

    /// Points everything chosen but not yet sent at an equal ability where
    /// the permanent that granted it is gone from `next`
    /// ([`crate::abilities::grants::moved`]): one of two Great Divide Guides
    /// sacrificed for mana leaves the land its "any color" from the other,
    /// and the tap the player lit or the row they armed is still that tap.
    /// Without an equal one the old index stands and is refused as before.
    fn follow_moved_grants(&mut self, next: &PlayerView) {
        let Some(last) = self.view.as_ref() else {
            return;
        };
        let moved = |object, index| crate::abilities::grants::moved(last, next, object, index);
        let retap = |source, tap| match tap {
            baylee_client_core::manaplan::Tap::Ability(index) => {
                moved(source, index).map(baylee_client_core::manaplan::Tap::Ability)
            }
            baylee_client_core::manaplan::Tap::Intrinsic => None,
        };
        self.pay_staged.retap(&retap);
        if let Some(run) = self.mana_run.as_mut() {
            run.retap(&retap);
        }
        if let Some(armed) = self.armed.as_mut() {
            let object = armed.object;
            match &mut armed.deed {
                Deed::Ability(PlayerAction::ActivateAbility {
                    source,
                    ability_index,
                }) => {
                    if let Some(index) = moved(*source, *ability_index) {
                        *ability_index = index;
                    }
                }
                Deed::Run { plan, then } => {
                    for step in &mut plan.steps {
                        if let Some(tap) = retap(step.source, step.tap) {
                            step.tap = tap;
                        }
                    }
                    if let RunEnd::Ability(index) = then
                        && let Some(now) = moved(object, *index)
                    {
                        // The draft is this deed's and stays its own.
                        if self.pay_for == Some(PayFor::Armed(object, RunEnd::Ability(*index))) {
                            self.pay_for = Some(PayFor::Armed(object, RunEnd::Ability(now)));
                        }
                        *index = now;
                    }
                }
                _ => {}
            }
        }
    }

    /// Lets go of what this seat held for a player it controlled once `next`
    /// no longer hands it that player's decision: the controlled turn ended
    /// (CR 724.1), or the decision passed to this seat's own question in it
    /// (CR 724.8) or to somebody else.
    ///
    /// A seat is sent questions only while it is asked one, so nothing else
    /// would ever replace a controlled question this seat did not answer
    /// itself (a clock that ran out): it stood as this seat's own, the shelf
    /// offering to pass a priority the controlled player no longer holds.
    /// An armed deed goes whenever the deciding player changes, since it
    /// is that player's card and that player's mana; a game without control
    /// never changes it, so nothing here touches one.
    fn end_a_controlled_decision(&mut self, next: &PlayerView) {
        let now = baylee_client_core::decision::resource_player(next);
        let before = self
            .view
            .as_ref()
            .map(baylee_client_core::decision::resource_player);
        if before.is_some_and(|before| before != now) {
            self.armed = None;
        }
        let stale = self
            .interaction
            .as_ref()
            .is_some_and(|i| i.subject() != next.seat && i.subject() != now);
        if stale {
            self.interaction = None;
            self.mana_run = None;
            self.cast_answer = None;
            self.life_answers = None;
            self.cast_menu = None;
            self.ability_menu = None;
        }
    }

    /// A decision arriving shows the table from the chair it is for, unless
    /// *Dem gesteuerten Spieler folgen* is off (`perspective::decision`).
    ///
    /// A decision arrives when a question is installed where none stood (the
    /// last one was answered, `flush_outbox`) or one for another player
    /// replaced it; the same question asked again is not one, so a chair the
    /// player chose by hand holds until the next.
    fn follow_the_decision(&mut self, asked_before: Option<PlayerId>) {
        let (Some(view), Some(interaction)) = (self.view.as_ref(), self.interaction.as_ref())
        else {
            return;
        };
        if !interaction.is_mine() || asked_before == Some(interaction.subject()) {
            return;
        }
        if self
            .perspective
            .decision(view, interaction.subject(), !self.control_follow_off)
        {
            self.perspective_epoch = self.perspective_epoch.wrapping_add(1);
            self.hand_scroll = 0.0;
        }
    }

    /// The chair the bottom of the table is shown from: this seat's own, or
    /// a player's it controls (`perspective`).
    #[must_use]
    pub fn shown_seat(&self) -> Option<PlayerId> {
        self.view.as_ref().map(|v| self.perspective.shown(v))
    }

    /// Shows the table from `player`'s chair, a press on its chip: this
    /// seat's own, or a player it controls; any other is refused. Holds
    /// until the next decision. Answers whether the chair changed.
    pub fn show_from(&mut self, player: PlayerId) -> bool {
        let changed = self
            .view
            .as_ref()
            .is_some_and(|v| self.perspective.choose(v, player));
        self.perspective_moved(changed)
    }

    /// The next chair this seat may show the table from, or the one before
    /// it (`Action::CyclePerspective`). Answers whether the chair changed.
    pub fn cycle_perspective(&mut self, forward: bool) -> bool {
        let changed = self
            .view
            .as_ref()
            .is_some_and(|v| self.perspective.cycle(v, forward));
        self.perspective_moved(changed)
    }

    /// A chair changed by hand: the hand row is drawn again from it.
    fn perspective_moved(&mut self, changed: bool) -> bool {
        if changed {
            self.perspective_epoch = self.perspective_epoch.wrapping_add(1);
            self.hand_scroll = 0.0;
            self.hovered = None;
            self.hovered_at = None;
            rebuild_board(self);
        }
        changed
    }

    /// Caps a cast's X question at what this seat's own mana pays (#20).
    ///
    /// The engine bounds X by the mana already floating, but a cast whose
    /// mana is made in its payment window is bounded only by the number type
    /// there, so the question offered every X up to four billion. A player
    /// who announced more than the board pays had the cast reversed (CR
    /// 601.2h) or, worse, read the range as a promise. The cap is the
    /// planner's: the largest X the pool and the sources this seat could tap
    /// at its last priority pay ([`manaplan::greatest_x`]). Where nothing
    /// plans even X = 0 the sources are ones this client cannot read, and
    /// the engine's range stands.
    ///
    /// A multikicker's count is open the same way and capped the same way
    /// ([`manaplan::greatest_repeat`]): the number the player is shown is the
    /// most their lands pay on top of the spell.
    ///
    /// A spell with convoke, improvise or delve counts its creatures,
    /// artifacts and graveyard beside the mana ([`manaplan::Assist`]): capped
    /// by the mana alone, Chord of Calling beside five Forests and three
    /// green creatures was offered X up to 3 where 5 is paid (Carbon b4,
    /// attempt 8, q158, the seat's same reading; CR 702.51a).
    ///
    /// Restricted mana counts where the offer names it for this cast (CR
    /// 106.6), earmarked for the spell's own symbols
    /// ([`manaplan::greatest_x_earmarked`]): Invoke the Firemind
    /// (`{X}{U}{U}{R}`) over a floating `{U}{U}{R}`, two Islands and Vodalian
    /// Arcanist's `{C}` for instants and sorceries pays X = 3 where the
    /// Islands alone pay 2 (Carbon b7, attempt 22, q214, which the seat
    /// answers the same way). Mana the offer does not name for the cast pays
    /// nothing here, as it pays nothing at the payment.
    ///
    /// [`manaplan::greatest_x`]: baylee_client_core::manaplan::greatest_x
    /// [`manaplan::greatest_repeat`]: baylee_client_core::manaplan::greatest_repeat
    /// [`manaplan::Assist`]: baylee_client_core::manaplan::Assist
    /// [`manaplan::greatest_x_earmarked`]: baylee_client_core::manaplan::greatest_x_earmarked
    fn cap_x(&mut self) {
        let Some(cap) = self.x_cap() else {
            return;
        };
        if let Some(interaction) = self.interaction.as_mut() {
            interaction.cap_number(cap);
        }
    }

    fn x_cap(&self) -> Option<u32> {
        let interaction = self.interaction.as_ref()?;
        let view = self.view.as_ref()?;
        let Pending::ChooseNumber { player, reason, .. } = interaction.pending() else {
            return None;
        };
        let kick = match *reason {
            baylee_engine::choice::NumberPrompt::X => None,
            baylee_engine::choice::NumberPrompt::Multikicker { cost } => Some(cost),
            _ => return None,
        };
        // The caster's own pool and lands, which are the controlled player's
        // while this seat casts for them (CR 724.5a).
        if *player != baylee_client_core::decision::resource_player(view) {
            return None;
        }
        let card = view.casting?;
        let legal = self
            .priority_legal
            .as_ref()
            .filter(|(of, _)| of == player)
            .map(|(_, legal)| legal)?;
        let cost = spell_cost(view, legal, card)?;
        let caster = baylee_client_core::decision::resource_player(view);
        let pool = view.seat(caster)?.mana_pool;
        if let Some(each) = kick {
            return baylee_client_core::manaplan::greatest_repeat(
                &cost.with_x(view.announced_x.unwrap_or(0)),
                &each,
                &pool,
                // As the window's plan reads them: without the taps that ask
                // (`manasources::spend_inputs`), which it cannot pay with.
                &manasources::sources_in(view, legal, false),
            );
        }
        // The cast's own mana, as its payment will be planned: restricted
        // mana the offer names for this cast is earmarked for it (CR 106.6).
        let mana = manasources::spend_inputs(
            view,
            legal,
            &pool,
            baylee_engine::choice::Spend::cast(card, baylee_engine::choice::CastModeKind::Normal),
        );
        let assist = casting_face(view, card)
            .map_or_else(baylee_client_core::manaplan::Assist::default, |face| {
                baylee_client_core::manaplan::Assist::read(view, caster, face, &mana.sources)
            });
        baylee_client_core::manaplan::greatest_x_earmarked(
            &cost,
            &mana.pool,
            mana.earmarked(),
            &mana.sources,
            &assist,
        )
    }

    /// Works out afresh which lands would settle an open payment window.
    ///
    /// Both edges call it and neither is redundant: a view with no pending
    /// yet has an `owed` and no mana abilities to pay it with, and a pending
    /// arriving against a stale view would plan against the wrong pool.
    ///
    /// `owed` is the **total** and this passes it whole, because
    /// `manaplan::plan` spends the pool first by its own contract — so the
    /// plan is already for the remainder and nothing here subtracts anything.
    /// A second arithmetic would be a second thing to keep in step with the
    /// pool, which is the reason the view carries the total in the first
    /// place.
    pub fn refresh_owed_plan(&mut self) {
        self.keep_staging();
        if self.owed_cost().is_none() {
            self.carried_plan = None;
        }
        self.owed_plan = self.compute_owed_plan();
        self.note_first_suggestion();
    }

    /// The fixed cost this seat's own open window owes, if one is open.
    fn owed_cost(&self) -> Option<baylee_core::mana::ManaCost> {
        let view = self.view.as_ref()?;
        // Only while this seat is the one being asked. `owed` names what the
        // *awaited* seat owes, and the pair is one sentence.
        if view.awaiting != Some(view.seat) {
            return None;
        }
        match view.owed? {
            baylee_core::mana::ManaPayment::Fixed(cost) => Some(cost),
            baylee_core::mana::ManaPayment::AnyAmount { .. }
            | baylee_core::mana::ManaPayment::Variable { .. } => None,
        }
    }

    /// The payment this client drafts taps for, if any: an armed deed that
    /// taps for its mana ([`Deed::Run`]), which wins, or this seat's own open
    /// fixed-cost window. A pour is no payment: it is one tap the player
    /// already chose.
    #[must_use]
    pub fn draft_owner(&self) -> Option<PayFor> {
        if let Some(Armed {
            object,
            deed: Deed::Run { then, .. },
        }) = self.armed.as_ref()
            && *then != RunEnd::Float
        {
            return Some(PayFor::Armed(*object, *then));
        }
        self.owed_cost().map(PayFor::Window)
    }

    /// Whether a payment is being drafted: the taps it would make are on the
    /// table, and a click on a source corrects them instead of tapping it.
    #[must_use]
    pub fn drafting(&self) -> bool {
        self.draft_owner().is_some()
    }

    /// Keeps the draft in step with the payment it is for: emptied when that
    /// payment ends or another begins (a window closes or opens, another
    /// deed is armed), and rid of every tap the engine no longer offers. A
    /// refused payment hands the same window back with the same sources, so
    /// what the player chose survives it.
    fn keep_staging(&mut self) {
        let owner = self.draft_owner();
        if self.owed_cost().is_none() && matches!(self.pay_for, Some(PayFor::Window(_))) {
            self.pay_reason = None;
        }
        if self.pay_for != owner {
            self.note_mana_left();
            self.pay_for = owner;
            self.pay_staged.clear();
            self.pay_colours = None;
        }
        if owner.is_some()
            && let Some(legal) = self
                .interaction
                .as_ref()
                .and_then(Interaction::legal_actions)
        {
            self.pay_staged.keep_offered(legal);
        }
    }

    /// What the payment being drafted costs, and the mana it could be paid
    /// with: an armed deed's price as it was armed and the mana the engine
    /// says may pay that deed, or what the open window owes and the mana
    /// that may pay it.
    pub(crate) fn payment_inputs(
        &self,
    ) -> Option<(
        baylee_core::mana::ManaCost,
        baylee_client_core::paystage::WindowMana,
    )> {
        let cost = match self.draft_owner()? {
            PayFor::Armed(object, then) => return self.armed_inputs(object, then),
            PayFor::Window(cost) => cost,
        };
        let view = self.view.as_ref()?;
        let pool = view
            .seat(baylee_client_core::decision::resource_player(view))?
            .mana_pool;
        // The restricted mana the engine says may pay what the window owes
        // (CR 106.6), still in a land or floating, is planned like any other,
        // earmarked for the window: a Cavern of Souls' green for the Elf whose
        // cast opened it, Great Hall's black for the Hymn beside Study Hall.
        let Some(legal) = self
            .interaction
            .as_ref()
            .and_then(Interaction::legal_actions)
        else {
            let window = baylee_client_core::paystage::WindowMana {
                pool,
                ..Default::default()
            };
            return Some((cost, window));
        };
        Some((cost, manasources::window_inputs(view, legal, &pool)))
    }

    /// [`Self::payment_inputs`] for an armed deed: the price it was armed
    /// with (`Plan::cost`, which a commander's tax or a chosen way is already
    /// in) less what the player pays with life, and the mana the engine names
    /// for that deed ([`Self::spend_window`]).
    fn armed_inputs(
        &self,
        object: ObjectId,
        then: RunEnd,
    ) -> Option<(
        baylee_core::mana::ManaCost,
        baylee_client_core::paystage::WindowMana,
    )> {
        let Some(Armed {
            deed: Deed::Run { plan, .. },
            ..
        }) = self.armed.as_ref()
        else {
            return None;
        };
        // Each Phyrexian symbol as the player has it: its mana, or gone from
        // the price where they pay it with life (`phyrexian`).
        let price = self.pay_staged.price(&plan.cost);
        Some((price, self.spend_window(object, then)?))
    }

    /// The mana the engine says may pay for doing `then` with `object`: what
    /// floats and every source but the permanent itself, which an activation
    /// may be about to tap.
    pub(crate) fn spend_window(
        &self,
        object: ObjectId,
        then: RunEnd,
    ) -> Option<baylee_client_core::paystage::WindowMana> {
        let view = self.view.as_ref()?;
        let legal = self.interaction.as_ref()?.legal_actions()?;
        let mut pool = view
            .seat(baylee_client_core::decision::resource_player(view))?
            .mana_pool;
        let spend = match then {
            RunEnd::Cast => baylee_engine::choice::Spend::cast(
                object,
                self.cast_answer
                    .filter(|(card, _)| *card == object)
                    .map_or(baylee_engine::choice::CastModeKind::Normal, |(_, kind)| {
                        kind
                    }),
            ),
            RunEnd::Ability(_) => {
                pool = abilities::pool_for(view, object)?;
                baylee_engine::choice::Spend::Activate(object)
            }
            RunEnd::Suspend | RunEnd::Foretell => baylee_engine::choice::Spend::Activate(object),
            RunEnd::Float => return None,
        };
        let mut window = manasources::spend_inputs(view, legal, &pool, spend);
        window.sources.retain(|source| source.id != object);
        Some(window)
    }

    /// The suggestion of the payment being drafted: for an armed deed nobody
    /// has corrected, exactly the plan it was armed with; otherwise the taps
    /// that pay what the pool and the chosen taps leave owing, over the
    /// sources neither chosen nor struck ([`Self::suggest_around_struck`]).
    fn compute_owed_plan(&self) -> Option<baylee_client_core::manaplan::Plan> {
        if let Some(PayFor::Armed(..)) = self.draft_owner()
            && !self.pay_staged.is_edited()
            && let Some(Armed {
                deed: Deed::Run { plan, .. },
                ..
            }) = self.armed.as_ref()
        {
            return Some(plan.clone());
        }
        if let Some(plan) = self.carried_suggestion() {
            return Some(plan);
        }
        self.interaction.as_ref()?.legal_actions()?;
        let (cost, window) = self.payment_inputs()?;
        self.carried_and_the_rest(&cost, &window)
            .or_else(|| self.suggest_around_struck(&cost, &window))
            .or_else(|| self.suggest_all_but_phyrexian(&window))
    }

    /// Where a Phyrexian symbol has no mana left and the player has not
    /// switched it to life: the taps for everything else. They stay lit
    /// while the symbol stands open on the pay row, and Pay stays shut.
    fn suggest_all_but_phyrexian(
        &self,
        window: &baylee_client_core::paystage::WindowMana,
    ) -> Option<baylee_client_core::manaplan::Plan> {
        let cost = self.phyrexian_cost()?;
        let by_life = self.pay_staged.by_life();
        baylee_client_core::phyrexian::with_more_life(by_life, cost.phyrexian_count())
            .filter(|&way| way != by_life)
            .find_map(|way| self.suggest_around_struck(&cost.with_phyrexian_settled(way), window))
    }

    /// The taps of the plan a cast-first cast was armed with
    /// ([`Self::carried_plan`]) that its payment window still takes, while
    /// the player has not touched the draft: those of them on offer, in the
    /// plan's order, and `None` where one is not.
    fn carried_taps(
        &self,
        window: &baylee_client_core::paystage::WindowMana,
    ) -> Option<Vec<baylee_client_core::manaplan::Step>> {
        let plan = self.carried_plan.as_ref().filter(|plan| !plan.is_empty())?;
        if self.pay_staged.is_edited() || !matches!(self.draft_owner(), Some(PayFor::Window(_))) {
            return None;
        }
        plan.steps
            .iter()
            .all(|step| window.sources.iter().any(|s| s.id == step.source))
            .then(|| plan.steps.clone())
    }

    /// The plan a cast-first cast was armed with as the suggestion of its
    /// payment window: the taps the player saw lit before saying Pay, as many
    /// of them as the window owes, where they pay it. The same price is paid
    /// by the whole plan, a lower one by its first taps that cover it. The
    /// window pays this and nothing else unseen
    /// ([`Self::pays_what_was_shown`]).
    fn carried_suggestion(&self) -> Option<baylee_client_core::manaplan::Plan> {
        let (cost, window) = self.payment_inputs()?;
        let taps = self.carried_taps(&window)?;
        // The shortest run of its first taps that covers the window, each
        // run staged in one go: a permanent tapped twice (Druids'
        // Repository, a step a counter) is two steps of one plan, and a
        // staging extended step by step takes the second for a duplicate.
        (0..=taps.len()).find_map(|len| {
            let plan = baylee_client_core::manaplan::Plan {
                steps: taps[..len].to_vec(),
                cost,
            };
            let mut staged = self.pay_staged.clone();
            staged.extend(&plan);
            staged.covers_in(&cost, &window).then_some(plan)
        })
    }

    /// Where the window owes more than the armed plan pays (an X announced
    /// after the click, a kicker said yes to): the taps the player saw, and
    /// the planner's taps for the rest beside them. Lit, never sent unseen:
    /// the player's Pay sends it ([`Self::pays_what_was_shown`]).
    fn carried_and_the_rest(
        &self,
        cost: &baylee_core::mana::ManaCost,
        window: &baylee_client_core::paystage::WindowMana,
    ) -> Option<baylee_client_core::manaplan::Plan> {
        let taps = self.carried_taps(window)?;
        let mut staged = self.pay_staged.clone();
        let shown = baylee_client_core::manaplan::Plan {
            steps: taps,
            cost: *cost,
        };
        staged.extend(&shown);
        let rest = staged.suggest_in(cost, window)?;
        let mut steps = shown.steps;
        steps.extend(rest.steps);
        Some(baylee_client_core::manaplan::Plan { steps, cost: *cost })
    }

    /// Whether this seat's own window is paid by exactly what the player saw
    /// before saying Pay: the corrected draft that covers it, or the plan the
    /// cast was armed with ([`Self::carried_suggestion`]). Anything else is a
    /// new plan the player has not seen, and waits for their Pay
    /// (`mana_run::advance_cast_first`).
    #[must_use]
    pub fn pays_what_was_shown(&self) -> bool {
        self.staged_covers()
            || self
                .carried_suggestion()
                .is_some_and(|plan| self.owed_plan.as_ref() == Some(&plan))
    }

    /// The suggestion over `window`, reaching first for a **different kind**
    /// of source than any the player struck: a struck Forest of five would
    /// otherwise be replaced by its twin, the pile would light the same, and
    /// the click would read as one that did nothing. Only where nothing else
    /// pays does a twin of a struck source come back.
    fn suggest_around_struck(
        &self,
        cost: &baylee_core::mana::ManaCost,
        window: &baylee_client_core::paystage::WindowMana,
    ) -> Option<baylee_client_core::manaplan::Plan> {
        let staging = &self.pay_staged;
        if let Some(view) = self.view.as_ref()
            && !staging.struck().is_empty()
        {
            let kinds: Vec<_> = staging
                .struck()
                .iter()
                .filter_map(|id| view.object(*id))
                .map(baylee_view::PublicObject::summary_key)
                .collect();
            let mut narrow = window.clone();
            narrow.sources.retain(|source| {
                staging.holds(source.id)
                    || !view
                        .object(source.id)
                        .is_some_and(|o| kinds.contains(&o.summary_key()))
            });
            if let Some(plan) = staging.suggest_in(cost, &narrow) {
                return Some(plan);
            }
        }
        staging.suggest_in(cost, window)
    }

    /// What the payment still owes once the pool and the chosen taps have
    /// paid what they can; empty when they cover it. `None` while nothing is
    /// drafted.
    #[must_use]
    pub fn payment_remaining(&self) -> Option<Vec<baylee_core::mana::ManaSymbol>> {
        let (cost, window) = self.payment_inputs()?;
        Some(self.pay_staged.remaining_in(&cost, &window))
    }

    /// What the payment being drafted costs: an armed deed's price as it was
    /// armed, or what the open window owes.
    #[must_use]
    pub fn draft_cost(&self) -> Option<baylee_core::mana::ManaCost> {
        match self.draft_owner()? {
            PayFor::Window(cost) => Some(cost),
            PayFor::Armed(..) => match self.armed.as_ref()? {
                Armed {
                    deed: Deed::Run { plan, .. },
                    ..
                } => Some(plan.cost),
                _ => None,
            },
        }
    }

    /// What the payment would still owe once **all** its taps were made —
    /// the chosen ones and the suggestion's: empty when Pay pays it, the
    /// symbols nothing plans for when it would not. What the pay row draws
    /// open.
    #[must_use]
    pub fn draft_remaining(&self) -> Option<Vec<baylee_core::mana::ManaSymbol>> {
        let (cost, window) = self.payment_inputs()?;
        let mut all = self.pay_staged.clone();
        if let Some(plan) = self.owed_plan.as_ref() {
            all.extend(plan);
        }
        Some(all.remaining_in(&cost, &window))
    }

    /// Whether the pool and the staged taps pay what is owed, so that Go is
    /// the answer rather than "Pay now".
    #[must_use]
    pub fn staged_covers(&self) -> bool {
        self.payment_inputs()
            .is_some_and(|(cost, window)| self.pay_staged.covers_in(&cost, &window))
    }

    /// How many staged taps the window does not need (`Staging::spare_in`),
    /// for the confirm to say so; zero outside this seat's own window.
    #[must_use]
    pub fn staged_spare(&self) -> usize {
        self.payment_inputs()
            .map_or(0, |(cost, window)| self.pay_staged.spare_in(&cost, &window))
    }

    /// Chooses a tap for the payment being drafted, or — a permanent chosen
    /// already — chooses it again in the mode and colour `step` says (a
    /// colour picked in its bubble). Nothing is sent. Returns whether the
    /// draft took it.
    pub fn stage(&mut self, step: baylee_client_core::manaplan::Step) -> bool {
        if !self.drafting() || self.mana_run.is_some() {
            return false;
        }
        if self
            .pay_staged
            .steps()
            .iter()
            .any(|s| s.source == step.source && *s != step)
        {
            self.pay_staged.unstage(step.source);
        }
        self.pay_staged.choose(step);
        self.draft_changed();
        self.note_mana_edit(baylee_protocol::mana::Happened::Stage {
            source: crate::mana_stream::wire_id(step.source),
        });
        true
    }

    /// Strikes `source` from the payment being drafted: its chosen tap is
    /// taken back, and the suggestion reaches for another source where one
    /// pays (another kind first, [`Self::suggest_around_struck`]). Returns
    /// whether the draft changed.
    pub fn strike(&mut self, source: ObjectId) -> bool {
        if !self.drafting() || self.mana_run.is_some() || !self.pay_staged.strike(source) {
            return false;
        }
        self.draft_changed();
        self.note_mana_edit(baylee_protocol::mana::Happened::Strike {
            source: crate::mana_stream::wire_id(source),
        });
        true
    }

    /// What every edit of the draft does after it: the last refusal was about
    /// the draft before, and the suggestion is planned again around it.
    pub(crate) fn draft_changed(&mut self) {
        self.last_error = None;
        self.pay_colours = None;
        self.owed_plan = self.compute_owed_plan();
    }

    /// Whether `source` taps in the payment being drafted: chosen by the
    /// player or in the suggestion.
    #[must_use]
    pub fn will_tap(&self, source: ObjectId) -> bool {
        self.pay_staged.holds(source)
            || self
                .owed_plan
                .as_ref()
                .is_some_and(|plan| plan.steps.iter().any(|s| s.source == source))
    }

    /// The armed deed's draft as it stands, for the press that says Pay to
    /// it: `None` when nothing armed taps for its mana, or the draft was
    /// kept for another payment.
    #[must_use]
    pub fn confirmed_draft(&self) -> Option<crate::Confirmed> {
        let owner = self.draft_owner()?;
        let PayFor::Armed(..) = owner else {
            return None;
        };
        if self.pay_for != Some(owner) {
            return None;
        }
        let Some(Armed {
            deed: Deed::Run { plan, .. },
            ..
        }) = self.armed.as_ref()
        else {
            return None;
        };
        Some(crate::Confirmed {
            chosen: self.pay_staged.steps().to_vec(),
            suggested: self.owed_plan.as_ref().map_or_else(Vec::new, |p| {
                p.steps
                    .iter()
                    .filter(|s| !self.pay_staged.holds(s.source))
                    .copied()
                    .collect()
            }),
            struck: self.pay_staged.struck().to_vec(),
            edited: self.pay_staged.is_edited(),
            cost: plan.cost,
            first: self.first_suggestion(),
        })
    }

    /// Notes the suggestion while the player has not touched the draft: the
    /// latest plan for this payment, so a plan worked out against a view
    /// that was not yet fresh (the two edges arrive in either order) gives
    /// way to the one the player saw. Once the player chose or struck
    /// anything it stands; a draft for another payment forgets it.
    fn note_first_suggestion(&mut self) {
        if self.pay_first.as_ref().map(|(owner, _)| *owner) != self.pay_for {
            self.pay_first = None;
        }
        if !self.pay_staged.is_edited()
            && let (Some(owner), Some(plan)) = (self.pay_for, self.owed_plan.as_ref())
        {
            self.pay_first = Some((owner, plan.steps.clone()));
        }
        self.note_mana_shown();
    }

    /// Hands the window a cast-first cast opened the suggestion the player
    /// saw before the cast, when they corrected it there: that is the first
    /// suggestion of this payment, not the window's own.
    pub(crate) fn carry_first_suggestion(&mut self, first: &[baylee_client_core::manaplan::Step]) {
        if let Some(owner @ PayFor::Window(_)) = self.pay_for {
            self.pay_first = Some((owner, first.to_vec()));
        }
    }

    /// The taps the client suggested for the payment being drafted as the
    /// player saw them before touching the draft; empty when none was
    /// noted. Beside [`Self::drafted_steps`] (what Pay sends) and
    /// `Staging::struck` it says what the player corrected.
    #[must_use]
    pub fn first_suggestion(&self) -> Vec<baylee_client_core::manaplan::Step> {
        self.pay_first
            .as_ref()
            .filter(|(owner, _)| Some(*owner) == self.pay_for)
            .map_or_else(Vec::new, |(_, steps)| steps.clone())
    }

    /// Takes a draft the player confirmed before a cast into the window the
    /// cast opened: the sources struck stay struck, the taps chosen are
    /// chosen, and the suggestion's taps the player saw are added only while
    /// the window still owes anything — a window that owes less than the
    /// draft was priced at (a reduction applied on casting) taps no land the
    /// player did not choose for nothing. What it owes beyond them is the
    /// window's own suggestion's, around what was struck.
    pub fn take_confirmed(&mut self, confirmed: &crate::Confirmed) {
        if !matches!(self.draft_owner(), Some(PayFor::Window(_))) {
            return;
        }
        for &source in &confirmed.struck {
            self.pay_staged.strike(source);
        }
        for &step in &confirmed.chosen {
            self.pay_staged.choose(step);
        }
        let legal = self
            .interaction
            .as_ref()
            .and_then(Interaction::legal_actions)
            .cloned();
        if let Some(legal) = legal.as_ref() {
            self.pay_staged.keep_offered(legal);
        }
        for &step in &confirmed.suggested {
            if self.staged_covers() {
                break;
            }
            let offered = legal
                .as_ref()
                .is_some_and(|l| baylee_client_core::paystage::tap_action(&step, l).is_some());
            if offered && self.pay_staged.free(step.source) {
                self.pay_staged.choose(step);
            }
        }
        self.draft_changed();
    }

    /// The colours `object`'s mana bubble may offer while a draft asks
    /// which one to tap it for (`pay_colours`): `None` where it may offer
    /// every colour it makes.
    #[must_use]
    pub fn bubble_colours(&self, object: ObjectId) -> Option<&[baylee_core::mana::ManaColor]> {
        self.pay_colours
            .as_ref()
            .filter(|(source, _)| *source == object && self.ability_menu == Some(object))
            .filter(|_| self.drafting())
            .map(|(_, colors)| colors.as_slice())
    }

    /// The taps the payment being drafted makes, in the order they would be
    /// made: the chosen ones, then the suggestion's.
    #[must_use]
    pub fn drafted_steps(&self) -> Vec<baylee_client_core::manaplan::Step> {
        let mut steps = self.pay_staged.steps().to_vec();
        if let Some(plan) = self.owed_plan.as_ref() {
            steps.extend(
                plan.steps
                    .iter()
                    .filter(|s| !self.pay_staged.holds(s.source)),
            );
        }
        steps
    }

    /// Stages a granted mana action in the open window, or takes it back.
    /// Nothing is sent. Returns whether the window took it.
    pub fn stage_granted(&mut self, granted: baylee_client_core::paystage::GrantedMana) -> bool {
        if !self.paying() || self.mana_run.is_some() {
            return false;
        }
        self.pay_staged.toggle_granted(granted);
        self.draft_changed();
        self.note_mana_edit(baylee_protocol::mana::Happened::Granted {
            color: crate::mana_stream::color(granted.color),
            amount: granted.amount,
        });
        true
    }

    /// Takes back the chosen tap of `source`, if there is one, without
    /// striking it: the suggestion may reach for it again.
    pub fn unstage(&mut self, source: ObjectId) -> bool {
        if !self.pay_staged.unstage(source) {
            return false;
        }
        self.draft_changed();
        self.note_mana_edit(baylee_protocol::mana::Happened::Unstage {
            source: crate::mana_stream::wire_id(source),
        });
        true
    }

    /// Restores the suggestion (`Esc`'s first rung, the reset on the pay
    /// row): every chosen tap taken back and every struck source forgotten.
    /// Returns whether the player had touched the draft at all.
    pub fn unstage_all(&mut self) -> bool {
        if !self.pay_staged.is_edited() {
            return false;
        }
        self.pay_staged.clear();
        self.draft_changed();
        self.note_mana_edit(baylee_protocol::mana::Happened::Reset);
        true
    }

    /// "Pay now": stages the plan for whatever the pool and the staged taps
    /// leave owing, visibly and without sending anything. Returns whether a
    /// plan was staged.
    pub fn stage_owed_plan(&mut self) -> bool {
        let Some(plan) = self.owed_plan.clone().filter(|p| !p.is_empty()) else {
            return false;
        };
        // What the player chose themselves, before the suggestion joins it.
        let chosen = self.pay_staged.steps().to_vec();
        self.note_mana_pay(&chosen);
        self.pay_staged.extend(&plan);
        self.draft_changed();
        true
    }

    /// Go: sends the staged taps, in staging order, as one
    /// `PlayerAction::PayWindow`. The engine applies them all and settles
    /// the window, or refuses the whole of it in one sentence and hands the
    /// same window back — with the staging still here to correct.
    pub fn send_payment(&mut self) -> bool {
        if !self.paying() || self.mana_run.is_some() {
            return false;
        }
        let Some(steps) = self
            .interaction
            .as_ref()
            .and_then(Interaction::legal_actions)
            .and_then(|legal| self.pay_staged.wire(legal))
        else {
            self.last_error = Some(Refusal::Said(Phrase::PlanLandGone));
            return false;
        };
        self.submit(PlayerAction::PayWindow { steps });
        true
    }

    /// What declining this window costs, as far as this client knows: a
    /// cast is taken back, a pact's debt loses the game. `None` where the
    /// effect's other branch is the card's to say.
    #[must_use]
    pub fn declining_costs(&self) -> Option<Phrase> {
        if !self.paying() {
            return None;
        }
        if self.view.as_ref().is_some_and(|v| v.casting.is_some()) {
            return Some(Phrase::DeclinePaymentCast);
        }
        match self.pay_reason {
            Some(baylee_engine::choice::YesNoPrompt::PayPact { .. }) => Some(Phrase::DeclinePact),
            _ => None,
        }
    }

    /// Whether this seat is in a payment window it owes a fixed amount in
    /// (CR 605.3a): a miracle's cost, a tax, a pact, a "you may cast it".
    #[must_use]
    pub fn paying(&self) -> bool {
        self.view.as_ref().is_some_and(|v| {
            v.awaiting == Some(v.seat)
                && matches!(v.owed, Some(baylee_core::mana::ManaPayment::Fixed(_)))
        })
    }

    /// The spell this seat may take back now (CR 734): the view's
    /// `casting`, which the engine names only in the caster's own view and
    /// only through the cast's own questions and its payment window, while
    /// this seat is the one asked. A cast an effect made, or a mana
    /// ability's colour asked inside the window, names none.
    #[must_use]
    pub fn cancellable_cast(&self) -> Option<ObjectId> {
        self.interaction.as_ref().filter(|i| i.is_mine())?;
        self.view.as_ref().and_then(|v| v.casting)
    }

    /// Takes the cast back (`PlayerAction::CancelCast`), and with it the run
    /// that was paying for it or waiting on its question: the engine puts
    /// the card, the lands and the floating mana back as they were, and a
    /// run that outlived it would tap them again. Nothing if no cast is
    /// cancellable now.
    pub fn cancel_cast(&mut self) {
        if self.cancellable_cast().is_none() {
            return;
        }
        self.mana_run = None;
        self.armed = None;
        self.cast_answer = None;
        self.life_answers = None;
        self.submit(PlayerAction::CancelCast);
    }

    /// What a confirm press does in a payment window, by key or by button.
    ///
    /// Go when the pool and the staged taps cover what is owed
    /// ([`Self::send_payment`]); otherwise "Pay now", which stages the plan
    /// for the rest ([`Self::stage_owed_plan`]) and, once that covers the
    /// cost, sends it in the same press. The plan was lit on the table
    /// before the press, so the lands it taps are the ones the player saw;
    /// a "Pay now (tap 2)" that only staged them and fell back to "Pay"
    /// read as a press that did nothing (QA 06.12.2026, #6). With nothing
    /// that plans, it says so and sends nothing: passing the window short
    /// refuses the payment (#01), and declining is the other button's.
    pub fn confirm_payment(&mut self) {
        if !self.paying() || self.mana_run.is_some() {
            return;
        }
        if !self.staged_covers() && !self.stage_owed_plan() {
            self.last_error = Some(Refusal::Said(Phrase::PaymentShort));
            return;
        }
        if self.staged_covers() {
            self.send_payment();
        }
    }

    /// What this client is proposing, if anything.
    ///
    /// An armed deed wins: it is a commitment the player made, and a payment
    /// window that opened underneath it does not get to relight the board.
    /// The engine withdraws the arming path's own option anyway, and every
    /// reader re-resolves an `Armed` before it fires one.
    #[must_use]
    pub fn proposing(&self) -> Proposing<'_> {
        let owner = self.draft_owner();
        // The draft is read only for the payment it was kept for: a deed
        // armed a moment ago, before anything refreshed it, is drawn with
        // the plan it was armed with.
        let current = owner.is_some() && self.pay_for == owner;
        let draft = |armed| Proposing::Paying {
            armed,
            plan: self.owed_plan.as_ref(),
            staged: self.pay_staged.steps(),
            struck: self.pay_staged.struck(),
        };
        if let Some(armed) = self.armed.as_ref() {
            return match &armed.deed {
                Deed::Run { then, .. } if *then == RunEnd::Float => Proposing::Armed(armed),
                Deed::Run { .. } if current => draft(Some(armed)),
                Deed::Run { plan, .. } => Proposing::Paying {
                    armed: Some(armed),
                    plan: Some(plan),
                    staged: &[],
                    struck: &[],
                },
                Deed::Play | Deed::Ability(_) | Deed::Suspend | Deed::Foretell => {
                    Proposing::Armed(armed)
                }
            };
        }
        if current && (self.owed_plan.is_some() || self.pay_staged.is_edited()) {
            draft(None)
        } else {
            Proposing::Nothing
        }
    }

    /// Who is offering this seat `object`, in the two lights of [`Reach`].
    ///
    /// The one predicate behind both drawings of a pile card, the table's and
    /// the zone browser's, so the two cannot light the same card differently.
    /// The engine's offer is its three lists — a land to play, a spell to
    /// cast, an ability to activate — because a pile card is not a
    /// permanent, and `activatable` alone would leave the Opt that Snapcaster
    /// Mage made castable dark once its `{U}` was floating.
    ///
    /// While an X is being dialled nothing is offered, and a card the spell
    /// could target at that X says so instead ([`crate::xpreview`]).
    #[must_use]
    pub fn reach_of(&self, object: ObjectId) -> Option<Reach> {
        if crate::xpreview::would_be_target(self, object) {
            return Some(Reach::AtThisX);
        }
        let offered = self.activatable.contains(&object)
            || self
                .interaction
                .as_ref()
                .and_then(Interaction::legal_actions)
                .is_some_and(|legal| {
                    legal.lands.contains(&object) || legal.castable.contains(&object)
                });
        if offered {
            Some(Reach::Offered)
        } else if self.reachable.contains(&object) || self.ability_reach.contains(&object) {
            Some(Reach::Taps)
        } else {
            None
        }
    }

    /// A newly opened chooser takes focus from the card that launched it.
    /// Re-sent views leave the player's hover inside that chooser intact.
    fn clear_hover_for_new_browser(&mut self, was_choosing: bool) {
        if !was_choosing && self.browser.for_choice() {
            self.hovered = None;
            self.hovered_at = None;
            self.hovered_log = None;
        }
    }

    /// A versioned source chooser has no current-object preview to inherit.
    fn clear_hover_for_source_choice(&mut self, pending: &Pending) {
        if let Pending::ChooseDamageSource { choice, .. } = pending
            && self.interaction.as_ref().and_then(Interaction::decision_id)
                != Some(baylee_client_core::interaction::DecisionId::Source(*choice))
        {
            self.hovered = None;
            self.hovered_at = None;
            self.hovered_log = None;
        }
    }

    /// A Raging River label is a question about one attacker, and the
    /// table's way of pointing at a card is the cursor: it goes onto the
    /// attacker as each label is asked, so the card is lifted on the table,
    /// stands in the preview, and the keyboard cursor starts from it. Played
    /// live, the two attackers looked alike and the preview showed whichever
    /// card the pointer had last crossed. Only when the label is new: a view
    /// re-sending the same question leaves a player's own hover alone.
    fn hover_the_river_label(&mut self, before: Option<ObjectId>) {
        let Some(attacker) = self
            .interaction
            .as_ref()
            .filter(|i| i.is_mine())
            .and_then(river_label)
        else {
            return;
        };
        if before != Some(attacker) {
            self.hovered = Some(attacker);
            self.hovered_at = None;
            self.hovered_log = None;
        }
    }

    /// Makes `pending` the question, keeping what the last one carries over,
    /// and returns the attacker the last one was a river label for.
    fn install_question(
        &mut self,
        pending: Pending,
        note: Option<Box<DecisionNote>>,
        seat: PlayerId,
    ) -> Option<ObjectId> {
        let label_before = self.interaction.as_ref().and_then(river_label);
        self.mulligans.observe(
            &pending,
            self.view
                .as_ref()
                .map_or(seat, baylee_client_core::decision::resource_player),
        );
        // The priority this seat answered, for itself or for the player it
        // controls (`is_mine` reads the player it was installed for), kept
        // with that player: the lands one player could tap cap no X another
        // announces.
        if let Some((player, legal)) = self
            .interaction
            .as_ref()
            .filter(|i| i.is_mine() && matches!(i.pending(), Pending::Priority { .. }))
            .and_then(|i| Some((i.subject(), i.legal_actions()?)))
        {
            self.priority_legal = Some((player, legal.clone()));
        }
        // The same cards asked for by another card are another question.
        let asker = |note: Option<&DecisionNote>| note.map(|n| (n.source, n.ability));
        let kept = self.kept_draft.take();
        self.in_flight = None;
        let mut asked = Interaction::new_keeping(
            pending,
            self.view
                .as_ref()
                .map_or(seat, baylee_client_core::decision::resource_player),
            self.interaction
                .as_ref()
                .or(kept.as_ref())
                .filter(|old| asker(old.note()) == asker(note.as_deref())),
        )
        .about(note);
        if !asked.is_kept() {
            self.aside = aside::Aside {
                question: self.aside.question.wrapping_add(1),
                ..aside::Aside::default()
            };
        }
        let hand = self
            .view
            .as_ref()
            .map_or_default(baylee_client_core::decision::hand);
        if !hand.is_empty() {
            asked.know_the_hand(hand.iter().map(|card| card.id));
        }
        if let Some(view) = self.view.as_ref() {
            asked.know_the_symbols(view);
        }
        self.interaction = Some(asked);
        label_before
    }

    /// Whether the question standing is a card name, which has the search
    /// box every card list has and not the type chooser's plain one.
    #[must_use]
    pub fn naming_a_card(&self) -> bool {
        self.interaction.as_ref().is_some_and(|i| {
            matches!(
                i.prompt(),
                baylee_client_core::interaction::Prompt::ChooseCardName { .. }
            )
        })
    }

    /// Whether the question standing has a box that every written key goes
    /// into: a type's or a card name's.
    #[must_use]
    pub fn writes_into_a_chooser(&self) -> bool {
        use baylee_client_core::interaction::Prompt;
        !self.question_is_aside()
            && matches!(
                self.interaction.as_ref().map(Interaction::prompt),
                Some(Prompt::ChooseSubtype { .. } | Prompt::ChooseCardName { .. })
            )
    }

    /// What the chooser standing is searching for, and in which pool.
    #[must_use]
    pub fn chooser_search(&self) -> crate::choices::Search<'_> {
        crate::choices::Search {
            text: if self.naming_a_card() {
                self.naming.search.field.text()
            } else {
                &self.subtype_filter
            },
            pool: self.naming.pool.as_ref().map(|pool| pool.as_slice()),
            facts: self.pool_facts.as_deref(),
            lists: self.list_shelf.as_deref(),
            asks: self.interaction.as_ref().and_then(Interaction::note),
        }
    }

    /// Whether something at this table is asking what only a gateway
    /// answers, or could be about to: a name being chosen, the zone dialog's
    /// builder open, or a line in its box that names such a key. A player may
    /// reach a table without ever opening the deck builder.
    pub fn wants_pool_facts(&self) -> bool {
        self.naming_a_card()
            || self.browser.builder().is_some()
            || baylee_client_core::cardquery::parse(self.browser.filter())
                .mentions(baylee_client_core::cardquery::Key::asks_the_gateway)
    }

    /// Takes a new question from the engine: resets the target paging and filters, installs it as the interaction and follows the decision with the camera, the browser and the cues.
    pub fn receive_choice(&mut self, pending: Pending) {
        self.receive_question(pending, None);
    }

    /// [`Self::receive_choice`], with what the host says the question is
    /// about: which printed ability asks, where the view alone leaves it
    /// open.
    pub fn receive_question(&mut self, pending: Pending, note: Option<Box<DecisionNote>>) {
        // The question a setting brought back, or a later one.
        if self
            .setting_in_flight
            .is_some_and(|sent| self.view.as_ref().is_some_and(|v| v.seq > sent.seq))
        {
            self.setting_in_flight = None;
        }
        self.clear_hover_for_source_choice(&pending);
        self.target_page = 0;
        self.target_filter = None;
        let seat = self.seat().unwrap_or(PlayerId::new(0));
        if matches!(&pending, Pending::Priority { player, .. } if *player == seat)
            && self.view.as_ref().is_some_and(|view| view.stack.is_empty())
        {
            self.recall.responses.settle();
        }
        if !matches!(
            pending,
            Pending::ChooseSubtype { .. } | Pending::ChooseCardName { .. }
        ) {
            self.subtype_filter.clear();
            self.naming.search = baylee_client_core::cardsearch::SearchBox::default();
            self.subtype_group = 0;
        }
        let combat_before = self.interaction.as_ref().is_some_and(my_combat_question);
        let asked_before = self.interaction.as_ref().map(Interaction::subject);
        // An answer sent takes its question with it, so one that finds its
        // own kind standing is that question sent again.
        let again = self.interaction.as_ref().is_some_and(|before| {
            before.is_mine()
                && std::mem::discriminant(before.pending()) == std::mem::discriminant(&pending)
        });
        let label_before = self.install_question(pending, note, seat);
        self.question_number += u64::from(!again);
        // A phone's sheet would lie over the very cards it asks for. One the
        // player opened stays open while the question goes on.
        if crate::boards::answered_on_the_table(self) && (!again || self.decision_fold.any()) {
            let seq = self.decision_seq();
            self.decision_fold.fold(seq);
        }
        self.dungeons.asked |= !again && self.is_my_turn_to_act();
        self.follow_the_decision(asked_before);
        self.cap_x();
        self.refresh_owed_plan();
        // My own attackers or blockers being asked for brings the camera home
        // as the question opens: its subject is my board (DESIGN-v7 §2.4).
        // My priority, a target or a yes-no do not — a player visits a seat
        // to target what is on it.
        if baylee_client_core::tableview::comes_home(&baylee_client_core::tableview::HomeEdge {
            me: seat,
            active_before: None,
            active_now: None,
            combat_question_opened: !combat_before
                && self.interaction.as_ref().is_some_and(my_combat_question),
        }) {
            // A layout arrangement keeps my board on the felt whatever the
            // seat of interest is, so my blockers question brings the
            // attacker across instead of the side across the ring: the
            // creatures to block stand on the felt (DESIGN-v8 §1.1).
            let blocking = self
                .interaction
                .as_ref()
                .is_some_and(|i| matches!(i.pending(), Pending::ChooseBlockers { .. }));
            let attacker = self.view.as_ref().map(|v| v.active).filter(|a| *a != seat);
            self.inspection.reset();
            self.visiting = if self.arrangement.moves_cards() && blocking {
                attacker
            } else {
                None
            };
        }
        // The flank, not the state: `Cues` remembers whether the last
        // question was this seat's, so the acting seat being re-sent its own
        // question — which happens every time anybody at the table says
        // anything — is silent. A game ending is addressed to nobody, so it
        // clears the flag on its way past.
        self.cues
            .note_question(self.interaction.as_ref().is_some_and(Interaction::is_mine));
        if let Some(result) = self.ending() {
            let result = self.result_for(seat, *result);
            let outcome = baylee_client_core::interaction::outcome(&result, seat, self.my_team());
            self.cues.note_ending(outcome);
        }
        // Decided here and not per frame: a panel that re-decided
        // every frame whether to be open could never be closed.
        let was_choosing = self.browser.for_choice();
        if let Some(v) = self.view.as_ref() {
            self.browser.follow(v, self.interaction.as_ref());
        }
        self.lay_out_the_sheet();
        self.list_the_often();
        self.clear_hover_for_new_browser(was_choosing);
        self.hover_the_river_label(label_before);
        // A chooser belongs to the choice it was opened under. It
        // would heal itself anyway — the options are rebuilt from the
        // current `LegalActions` — but a menu that outlives its
        // question is a menu a player has to dismiss.
        self.ability_menu = None;
        // The cast chooser goes with it, and for the same reason twice over:
        // it is a chooser, and it is a chooser about a card the game may have
        // just moved.
        self.cast_menu = None;
        self.mode_ticks = baylee_client_core::modepick::Ticks::default();
        // …and so is a half-pressed concession. The game moved on.
        self.concede_armed = false;
        self.leave_armed = false;
        if self.ending().is_some() {
            self.hovered = None;
            self.hovered_at = None;
        }
        // An armed deed survives this, and that is the point. Only a question
        // that is *not* this seat's priority window takes it — everything
        // armable is a priority-window action. This seat's, whoever it
        // answers for: a controlled player's priority is the window it arms
        // that player's cards in (CR 724.5), and the deed is dropped when the
        // decision passes between them (`end_a_controlled_decision`).
        let my_priority = self
            .interaction
            .as_ref()
            .is_some_and(|i| i.is_mine() && matches!(i.pending(), Pending::Priority { .. }));
        if !my_priority {
            self.armed = None;
        }
        // A chosen way is owed to exactly one question, and this is where it
        // is written off when that question never comes: the seat is holding
        // priority again with nothing armed and no run going, so the spell is
        // on the stack and the engine had only one way to offer. Every step
        // in between fails one of the three — a run's taps come back as
        // priority *with* a run, a `ChooseColor` is not priority at all, and
        // the `ChooseCastMode` this is for is not either.
        if self.mana_run.is_none() && self.armed.is_none() && my_priority {
            self.cast_answer = None;
        }
        rebuild_board(self);
    }

    /// The actions queued for the host but not yet sent.
    ///
    /// Read-only, and there for the tests that ask what a click *did*: the
    /// outbox is the one place a client's decision is visible before the
    /// engine has seen it, and a test that reached past it would be checking
    /// the engine rather than the client.
    #[must_use]
    pub fn outbox(&self) -> &[PlayerAction] {
        &self.outbox
    }

    /// Takes the queued actions, as `flush_outbox` does on a frame.
    ///
    /// The `pub` half of the same seam, for a test that drives more than one
    /// round trip: reading [`Self::outbox`] and never emptying it makes the
    /// second step of a run look like the first one repeated.
    ///
    /// **It is not the whole of what a frame does, and the remainder is not
    /// bookkeeping.** `flush_outbox` drops [`Self::interaction`] after
    /// sending, because the answer is on its way and the next choice replaces
    /// it — so between a send and that choice the seat has no legal actions
    /// at all, and every card in hand is neither `playable` nor offered. A
    /// harness that calls this and stops has closed that window, which is the
    /// one a player is looking at while they wait.
    pub fn take_outbox(&mut self) -> Vec<PlayerAction> {
        std::mem::take(&mut self.outbox)
    }

    /// Queues a seat-level setting (`ShareHand`, `ShareHandOnce`,
    /// `RequestHand`, `DeclineHand`) to be sent on the next `flush_outbox`
    /// without clearing the active `Interaction`.
    pub fn submit_seat_setting(&mut self, setting: baylee_view::SeatSetting) {
        if self.link_note.is_some() {
            return;
        }
        self.last_error = None;
        self.seat_settings_outbox.push(setting);
    }

    /// The seat settings queued for the host but not yet sent.
    #[must_use]
    pub fn seat_settings_outbox(&self) -> &[baylee_view::SeatSetting] {
        &self.seat_settings_outbox
    }

    /// Takes the queued seat settings, as `flush_outbox` does on a frame.
    pub fn take_seat_settings_outbox(&mut self) -> Vec<baylee_view::SeatSetting> {
        std::mem::take(&mut self.seat_settings_outbox)
    }

    /// The fixed formation is public, including in a replay or a spectator view.
    #[must_use]
    pub fn emperor(&self) -> Option<baylee_view::EmperorTable> {
        self.view.as_ref()?.table?.emperor
    }

    /// The local seat, once the static payload has arrived.
    #[must_use]
    pub fn seat(&self) -> Option<PlayerId> {
        self.statics.as_ref().map(|s| s.your_seat)
    }

    /// The seat this table says "you" to, and `None` for someone who only watches.
    ///
    /// A spectator is told the table from seat 0 (`docs/protocol/watching.md`
    /// §"Spectators (protocol 26)"), so [`Self::seat`] answers for them too, and what is
    /// laid out from a seat should go on asking it. What is *said* asks here: nobody at
    /// that table is the watcher. A replay is watched as well, but from a seat it still
    /// reads as that seat; its public view is the spectators'.
    #[must_use]
    pub fn reader(&self) -> Option<PlayerId> {
        let public = self.replay.as_ref().map_or(self.watching, |replay| {
            replay.perspective == baylee_client_core::replay::Perspective::Public
        });
        self.view.as_ref().filter(|_| !public).map(|view| view.seat)
    }

    /// The player whose decision this seat is making, and whose cards, mana
    /// and permanents it spends: the local seat, or the player it controls
    /// while it is asked that player's question (CR 724.5, 724.5a;
    /// [`baylee_client_core::decision::resource_player`]). Its own questions
    /// in that turn (CR 724.8) are the local seat's again.
    ///
    /// [`Self::seat`] stays the answer wherever the meaning is this client's
    /// own chair: whose camera, whose cues, whose result.
    #[must_use]
    pub fn actor(&self) -> Option<PlayerId> {
        self.view
            .as_ref()
            .map(baylee_client_core::decision::resource_player)
            .or_else(|| self.seat())
    }

    /// The other player this seat is deciding for right now, if it is
    /// (CR 724.5): [`Self::actor`] when that is not the local seat.
    #[must_use]
    pub fn deciding_for(&self) -> Option<PlayerId> {
        let view = self.view.as_ref()?;
        Some(baylee_client_core::decision::resource_player(view)).filter(|p| *p != view.seat)
    }

    /// The follow switch's half of a view arriving (DESIGN-v8 §1.1): a turn
    /// that changed hands shows its active seat, now or once nothing holds
    /// the table still; a seat waiting to be shown is shown when that is so.
    fn follow_the_turn(&mut self, view: &PlayerView) {
        // Only a free-for-all shrinks to a duel. Team sides stay seated,
        // so even the last two players can take turns on parked boards.
        // The layout still describes the previous view at this point.
        let team_table = view.seats.len() > 2
            && self
                .statics
                .as_ref()
                .is_some_and(|roster| roster.seats.iter().any(|seat| seat.team.is_some()));
        let remaining = view.seats.iter().filter(|s| !s.has_lost()).count();
        if remaining < 2 || (remaining == 2 && !team_table) {
            self.follow_pending = None;
            return;
        }
        let question_for_me = view.awaiting == Some(view.seat);
        let pointer_on_interest = self.hovered.is_some_and(|id| {
            view.object(id)
                .is_some_and(|o| Some(o.controller) == self.visiting)
        });
        let edge = baylee_client_core::tableview::FollowEdge {
            on: self.follow,
            me: view.seat,
            active_before: self
                .view
                .as_ref()
                .map(baylee_client_core::decision::turn_focus),
            active_now: Some(baylee_client_core::decision::turn_focus(view)),
            question_for_me,
            pointer_on_interest,
        };
        match baylee_client_core::tableview::follow(&edge) {
            // A turn changed hands: the dwell starts again for its seat. A
            // turn the house plays in a blink is never shown; the camera
            // lands where a turn lasts (the owner, 08.10.).
            baylee_client_core::tableview::Follow::Show(seat)
            | baylee_client_core::tableview::Follow::Defer(seat) => {
                self.follow_pending = Some(seat);
                self.follow_since = self.follow_now;
            }
            baylee_client_core::tableview::Follow::Stay => {}
        }
    }

    /// Whether the seat waiting to be shown may be shown now: its turn has
    /// lasted [`FOLLOW_DWELL`], no decision of mine is open, and the pointer
    /// is not reading the board shown.
    ///
    /// A bare priority grant on an empty stack is not a decision: the house
    /// answers inside the engine, so every view of another seat's turn
    /// already awaits this seat, and a switch that waited for a view not
    /// awaiting it never moved (beta.6 QA). A target, a choice, a block or
    /// something on the stack to answer holds the table until it is
    /// answered.
    #[must_use]
    pub fn follow_due(&self) -> Option<PlayerId> {
        if self.inspection.adjusted() || self.permanent_fan.is_some() || self.boards.hold() {
            return None;
        }
        let seat = self.follow_pending.filter(|_| self.follow)?;
        if self.follow_now - self.follow_since < FOLLOW_DWELL {
            return None;
        }
        let deciding = self.interaction.as_ref().is_some_and(|i| {
            i.is_mine()
                && !(matches!(i.pending(), Pending::Priority { .. })
                    && self.view.as_ref().is_some_and(|v| v.stack.is_empty()))
        });
        let pointer_on_interest = self.hovered.is_some_and(|id| {
            self.view
                .as_ref()
                .and_then(|v| v.object(id))
                .is_some_and(|o| Some(o.controller) == self.visiting)
        });
        (!deciding && !pointer_on_interest).then_some(seat)
    }

    /// Shows the seat [`Self::follow_due`] names.
    pub fn follow_show(&mut self, seat: PlayerId) {
        self.follow_pending = None;
        if self.visiting != Some(seat) {
            self.inspection.follow(seat);
            self.visiting = Some(seat);
            self.follow_settling = true;
        }
    }

    /// The table as it stands once whatever is moving has arrived: a tear's
    /// end, else the layout. What the camera frames and the slab is cut to,
    /// so neither breathes with the tear's stages.
    #[must_use]
    pub fn settled_layout(&self) -> Option<&TableLayout> {
        self.tear
            .as_ref()
            .map(Tear::to)
            .or_else(|| self.regroup.as_ref().map(|r| &r.to))
            .or(self.layout.as_ref())
    }

    /// The table the camera, the slab and a theme's dressing are framed to:
    /// [`Self::settled_layout`], except at a free table, where it is the
    /// ring the player's boards are laid over (`free::FreeTable::base`). A
    /// board the player moves moves on a table that holds still — the
    /// camera never refits under the pointer that carries it — and every
    /// board's middle is kept on that ring's felt, so the frame holds every
    /// board. What draws a seat where it **is** reads the laid boards.
    #[must_use]
    pub fn framed_layout(&self) -> Option<&TableLayout> {
        // Keep the entire old slab underneath moving mats until they land.
        // Recutting every tick would also rebake the cloth warp every tick.
        if let Some(change) = &self.regroup {
            return Some(&change.from);
        }
        self.tear
            .as_ref()
            .map(Tear::to)
            .or(self.free.base.as_ref())
            .or(self.layout.as_ref())
    }

    /// A seat's slot if its board is drawn: on the felt, or swinging out of
    /// a tear (DESIGN-v8 §0, the owner's tear).
    #[must_use]
    pub fn drawn_slot(&self, player: PlayerId) -> Option<&baylee_client_core::SeatSlot> {
        let layout = self.layout.as_ref()?;
        layout.shown(player).or_else(|| {
            self.tear
                .as_ref()
                .filter(|t| t.draws(player))
                .and_then(|_| layout.slot(player))
        })
    }

    /// The seat the **camera** visits: [`Self::visiting`] under a camera
    /// arrangement, nothing under a layout one, whose seat of interest is
    /// answered by moving cards while the camera stays home (DESIGN-v8 §0),
    /// and nothing while the free table's boards are being arranged: the
    /// hands that hold them hold the table still.
    #[must_use]
    pub fn camera_visit(&self) -> Option<PlayerId> {
        self.visiting.filter(|_| {
            !self.arrangement.moves_cards()
                && !self.inspection.overview(self)
                && !self.free.arranging
        })
    }

    /// Which tap the ability sheet is asking the colour of, if it is asking.
    ///
    /// [`Self::ability_tap`] and nothing else, gated on the sheet being open:
    /// the step *into* a tap belongs to the sheet it was taken on, so a value
    /// that outlives its sheet answers nothing rather than opening a bubble
    /// over the next card clicked.
    #[must_use]
    pub fn asking_tap(&self) -> Option<u32> {
        self.ability_menu.and(self.ability_tap)
    }

    /// CR 104.4e–h. A seat can have drawn even though a team won
    /// after the drawing seats left. The public result stays intact.
    #[must_use]
    pub fn result_for(
        &self,
        player: baylee_core::ids::PlayerId,
        result: baylee_engine::win::GameResult,
    ) -> baylee_engine::win::GameResult {
        if !self.watching
            && self
                .view
                .as_ref()
                .and_then(|v| v.table)
                .and_then(|t| t.emperor)
                .is_some_and(|ring| ring.drawn.contains(player))
        {
            return baylee_engine::win::GameResult {
                winner: None,
                reason: baylee_engine::win::EndReason::Draw,
            };
        }
        result
    }

    /// The local seat's side, if the table has sides at all.
    ///
    /// The roster and not the view: a seat's team is in `GameStatic` and no
    /// `PlayerView` carries it. It is the one thing about the table that
    /// reading a `Victor::Team` needs — see
    /// [`baylee_client_core::interaction::outcome`] — and it is asked twice,
    /// by the end screen and by the sound the end of a game makes, which is
    /// why it is written once here.
    #[must_use]
    pub fn my_team(&self) -> Option<u8> {
        let statics = self.statics.as_ref()?;
        statics
            .seats
            .iter()
            .find(|s| s.player == statics.your_seat)
            .and_then(|s| s.team)
    }

    /// Whether this seat is being asked something right now.
    #[must_use]
    pub fn is_my_turn_to_act(&self) -> bool {
        self.interaction.as_ref().is_some_and(Interaction::is_mine)
    }

    /// Whether this player's own seat has been eliminated while the game
    /// goes on for the remaining seats (a multi-player table).
    #[must_use]
    pub fn my_seat_eliminated(&self) -> bool {
        !self.watching
            && self.replay.is_none()
            && self
                .view
                .as_ref()
                .and_then(|v| v.seat(v.seat))
                .is_some_and(baylee_view::SeatView::has_lost)
    }

    fn after_loss(&self, lang: baylee_client_core::i18n::Lang) -> String {
        if self.offer_to_watch() {
            format!(
                "{} · {}",
                Phrase::PlateLost.text(lang),
                Phrase::SeatWatchHint.text(lang)
            )
        } else {
            Phrase::SeatEliminated.text(lang).to_owned()
        }
    }

    /// The handless spectator HUD is also useful to an eliminated seat.
    /// This does not change the perspective used by the game or result.
    pub(crate) fn spectator_layout(&self) -> bool {
        self.replay.is_none() && (self.watching || self.stayed_after_loss)
    }

    /// Stay on the same live, seat-filtered feed. No new role, permissions
    /// or subscription. An end result supersedes the offer immediately.
    pub(crate) fn offer_to_watch(&self) -> bool {
        !self.stayed_after_loss
            && self.closed.is_none()
            && self.ending().is_none()
            && self.link_note.is_none()
            && self.my_seat_eliminated()
            && self.view.as_ref().is_some_and(|v| {
                v.seats.len() > 2 && v.seats.iter().filter(|s| !s.has_lost()).nth(1).is_some()
            })
    }

    /// Whether this seat's own standing order is currently withholding its
    /// priority.
    ///
    /// Read off the view rather than remembered here on purpose: the engine
    /// drops a hold the moment its condition is met, and a client keeping its
    /// own copy would light an indicator for a hold that expired two
    /// resolutions ago.
    #[must_use]
    pub fn priority_held(&self) -> bool {
        self.view.as_ref().is_some_and(|v| v.priority_held)
    }

    /// What the two hold keys send, given which of them was pressed.
    ///
    /// One door for both keys and for the prompt bar's button, because the
    /// toggle rule is the part worth having in one place: a hold that is
    /// already running is **cancelled** by either key rather than replaced.
    /// A player who has stopped being asked and cannot remember which key did
    /// it should not have to guess to get the game back.
    ///
    /// `UntilStackEmpty` carries the stack depth this seat can see, and a
    /// stale view is safe by construction: if something was added since, the
    /// engine reads a depth above the one sent and cancels the hold on the
    /// spot — which is exactly right, because somebody just responded to what
    /// was being let through.
    ///
    /// A marked entry is a stop only while it is still **ahead** of this seat
    /// ([`Duel::stack_mark_ahead`]). One already on top has been reached, and
    /// "until it is on top" names a hold the engine drops before it begins —
    /// the press passed nothing and the seat stayed asked, which is what a
    /// player who had clicked their own fetchland's ability on the stack and
    /// then pressed "resolve" met (report 01a2383b). Resolving is then what
    /// the press means, so it asks for the stack to resolve.
    ///
    /// `None` before the first view arrives: there is no game to hold yet.
    /// `None` as well for "let the stack resolve" over an empty stack: the
    /// engine drops `UntilStackEmpty { depth: 0 }` before it begins and
    /// answers the unchanged setting with nothing at all, so the `F6` key
    /// sent a promise to do nothing (#18) where the shelf's button, which
    /// asks [`Duel::can_hold_for_stack`], shows none.
    #[must_use]
    pub fn hold_action(&self, until_turn_ends: bool) -> Option<PlayerAction> {
        let view = self.view.as_ref()?;
        let hold = if view.priority_held {
            baylee_engine::choice::PriorityHold::Always
        } else if until_turn_ends {
            baylee_engine::choice::PriorityHold::UntilEndOfTurn { turn: view.turn }
        } else if let Some(object) = self.stack_mark_ahead() {
            baylee_engine::choice::PriorityHold::UntilTopOfStack { object }
        } else if view.stack.is_empty() {
            return None;
        } else {
            baylee_engine::choice::PriorityHold::UntilStackEmpty {
                depth: u16::try_from(view.stack.len()).unwrap_or(u16::MAX),
            }
        };
        Some(PlayerAction::SetPriorityHold(hold))
    }

    /// Whether "let the stack resolve" is a thing this seat could ask for.
    ///
    /// Two facts, and each of them changes what the *same* press does rather
    /// than merely greying it out. On an empty stack [`hold_action(false)`]
    /// sends nothing, since `UntilStackEmpty { depth: 0 }` is a hold that is
    /// over before it begins — a button promising to do nothing. And while a hold is already
    /// running it sends `Always`, which **cancels** that hold: the button
    /// under the F6 cap would do the opposite of what its label says. §4.4 of
    /// the ledge design draws that second state as its own sentence, which is
    /// why this is a predicate and not a disabled control.
    ///
    /// Read by both the drawing and the press, so a stack that emptied between
    /// the two cannot be held against.
    ///
    /// [`hold_action(false)`]: Duel::hold_action
    #[must_use]
    pub fn can_hold_for_stack(&self) -> bool {
        self.view
            .as_ref()
            .is_some_and(|v| !v.stack.is_empty() && !v.priority_held)
    }

    /// Let the whole current stack resolve, then pass until the next turn.
    ///
    /// This is deliberately not [`Duel::hold_action`]: a stack entry selected
    /// as a manual response point must not shorten "skip turn" into "stop at
    /// that entry". A later stack still cancels the engine hold, and a real
    /// decision still stops the client autopilot.
    pub fn skip_turn(&mut self) {
        if self.rests_from_skipping() {
            return;
        }
        let Some(view) = self.view.as_ref() else {
            return;
        };
        let turn = view.turn;
        let row = baylee_client_core::automation::RailRow::current(view.phase, view.step);
        let depth = u16::try_from(view.stack.len()).unwrap_or(u16::MAX);
        let hold = !view.stack.is_empty() && !view.priority_held;
        if hold {
            self.submit(PlayerAction::SetPriorityHold(
                baylee_engine::choice::PriorityHold::UntilStackEmpty { depth },
            ));
        }
        self.autopilot = Some(AutoPilot::ToNextTurn {
            from_turn: turn,
            row,
        });
    }

    /// Whether the engine would take a draw offer right now.
    ///
    /// `Engine::offer_draw` refuses anything but the offerer's own priority,
    /// because the offer suspends a decision that has to be handed back
    /// untouched if anyone refuses (CR 104.4i). The button was drawn live
    /// whatever the game was doing, so the usual answer to pressing it was an
    /// `IllegalAction` in the prompt bar.
    ///
    /// Priority is the whole condition. The engine's other refusal — nobody
    /// left to offer to — cannot happen while this seat holds priority, since
    /// a game with one player in it has already ended.
    #[must_use]
    pub fn can_offer_draw(&self) -> bool {
        self.interaction.as_ref().is_some_and(|i| {
            i.is_mine() && matches!(i.pending(), baylee_engine::choice::Pending::Priority { .. })
        })
    }
}

impl Duel {
    /// Whether the hand's drawer stands open: the player's choice, or a
    /// question answered from the hand (`client-core::handdrawer`). Off a
    /// phone the drawer is not drawn, and this is read only there.
    ///
    /// The game menu has the hand's room as long as it is open: over an open
    /// hand its last row had none. The hand comes back when the menu goes.
    #[must_use]
    pub fn hand_drawer_open(&self) -> bool {
        !self.game_menu
            && self.hand_drawer.open(
                self.view.as_ref(),
                self.interaction.as_ref().map(Interaction::pending),
            )
    }

    /// The snapshot the question in hand was asked at: what a fold of its
    /// sheet is kept against, so the next question opens unfolded.
    #[must_use]
    pub fn decision_seq(&self) -> Option<u64> {
        self.view.as_ref().map(|v| v.seq)
    }

    /// Folds the question's sheet to its pill, or opens it again. It answers
    /// nothing: the question stands, folded or not.
    pub fn fold_decision(&mut self) {
        let seq = self.decision_seq();
        self.decision_fold.toggle(seq);
    }

    /// The tab tapped, or `I`: open becomes shut and shut open.
    pub fn toggle_hand_drawer(&mut self) {
        let view = self.view.as_ref();
        let pending = self.interaction.as_ref().map(Interaction::pending);
        self.hand_drawer.toggle(view, pending);
    }

    /// How many cards in the hand this seat plays from are castable now (the
    /// tab says so: a priority with something castable does not open the
    /// drawer by itself). Its own hand, or the controlled player's while it
    /// decides for them (`decision::hand`, CR 724.5a).
    #[must_use]
    pub fn castable_in_hand(&self) -> usize {
        let (Some(view), Some(legal)) = (
            self.view.as_ref(),
            self.interaction
                .as_ref()
                .and_then(Interaction::legal_actions),
        ) else {
            return 0;
        };
        baylee_client_core::decision::hand(view)
            .iter()
            .filter(|card| legal.castable.contains(&card.id) || legal.lands.contains(&card.id))
            .count()
    }

    /// Whether a spell in the hand this seat plays from can be cast now.
    #[must_use]
    pub fn a_spell_is_castable(&self) -> bool {
        let (Some(view), Some(legal)) = (
            self.view.as_ref(),
            self.interaction
                .as_ref()
                .and_then(Interaction::legal_actions),
        ) else {
            return false;
        };
        baylee_client_core::decision::hand(view)
            .iter()
            .any(|card| legal.castable.contains(&card.id))
    }
}

/// `marked`, while `view`'s stack still has something to resolve before it:
/// on the stack and not on top ([`Duel::stack_mark_ahead`]).
///
/// A free function because the stack panel labels its button from the view
/// and the mark it was built with, not from a `Duel`.
pub fn mark_ahead(marked: Option<ObjectId>, view: &PlayerView) -> Option<ObjectId> {
    let top = view.stack.last()?.id;
    marked.filter(|id| *id != top && view.stack.iter().any(|item| item.id == *id))
}

/// The printed face of `card`, the spell being cast: in the hand it was cast
/// from, or wherever the view shows it now.
fn casting_face(view: &PlayerView, card: ObjectId) -> Option<&'static baylee_cards_dsl::FaceDef> {
    reach::printed_face(casting_identity(view, card)?)
}

/// Which card, and which face of it, `card` is being cast as.
pub(crate) fn casting_identity(
    view: &PlayerView,
    card: ObjectId,
) -> Option<baylee_view::CardIdentity> {
    baylee_client_core::decision::hand(view)
        .iter()
        .find(|held| held.id == card)
        .map(|held| held.card)
        .or_else(|| view.object(card).and_then(|object| object.card))
}
