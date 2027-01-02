//! A turn's beginning, the skips offered, sagas, and the delayed triggers each step queues.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary
use super::*;
use crate::zone::ZoneLocation;

impl<L: CardLookup, D: crate::engine::LoopDetection> Engine<L, D> {
    /// Copy the actors before applying their turn-based actions. In an
    /// individual-turn game this always yields exactly the active player.
    pub(super) fn active_heads(&self) -> impl Iterator<Item = PlayerId> + use<L, D> {
        self.state.turn_members(self.state.turn.active)
    }

    fn turn_leader(&self, player: PlayerId) -> PlayerId {
        self.state.turn_primary(player)
    }

    fn next_normal_turn(&self, after: PlayerId) -> PlayerId {
        if self.state.shared_turns() {
            // Either pair may be seated first or on alternating seats.
            self.state
                .players
                .iter()
                .find(|seat| !seat.has_lost() && self.state.is_opponent(seat.id, after))
                .map_or(after, |seat| seat.id)
        } else {
            self.next_alive_after(after)
        }
    }

    /// An intervening extra turn leaves the older entries below it intact.
    fn start_extra_turn_triggers(&mut self) {
        use crate::state::DelayedWhen;
        let pending = DelayedWhen::ExtraTurnPending(self.state.extra_turns.len());
        let mut rules = Vec::new();
        self.state.delayed.retain(|trigger| {
            let crate::state::DelayedAction::RulesForTurn { source, during } = trigger.action
            else {
                return true;
            };
            if trigger.when == pending {
                rules.push((trigger.controller, source, during));
            }
            trigger.when != pending
        });
        for (controller, source, during) in rules {
            crate::resolve::apply_turn_rules(&mut self.state, controller, source, during);
        }
        for trigger in &mut self.state.delayed {
            if trigger.when == pending {
                trigger.when = DelayedWhen::AtStep {
                    step: baylee_cards_dsl::DelayedStep::EndStep,
                    players: None,
                    this_turn_only: true,
                    recurring: false,
                };
            }
        }
    }

    /// The next extra turn that is not skipped. What was to happen in a
    /// skipped one does not (CR 614.10a).
    fn next_extra_turn(&mut self) -> Option<PlayerId> {
        loop {
            let player = self.state.extra_turns.pop_front()?;
            let mut heads = self.state.turn_members(player);
            if !heads.any(|head| self.state.skips_extra_turns(head)) {
                return Some(player);
            }
            let skipped = crate::state::DelayedWhen::ExtraTurnPending(self.state.extra_turns.len());
            self.state.delayed.retain(|trigger| trigger.when != skipped);
        }
    }

    fn select_turn(&mut self, first_turn: bool) {
        // CR 502.2 asks the *previous* turn how many spells its active
        // player cast, and this turn's untap step is the first place that
        // can ask — by which time `per_turn.reset()` below has zeroed the
        // count and the swap under it has moved `turn.active` on. So the
        // pair is taken here, at the one instant both are still true.
        self.state.previous_turn = (!first_turn).then(|| {
            let active = self.state.turn.active;
            let spells = &self.state.per_turn.spells_cast;
            crate::state::PreviousTurn {
                active,
                // CR 502.2a checks whether either head individually cast
                // two spells, or neither cast any.
                spells_cast: self
                    .active_heads()
                    .map(|head| spells[usize::from(head.get())])
                    .max()
                    .unwrap_or(0),
                spells_by_all: spells.iter().sum(),
                most_by_one: spells.iter().copied().max().unwrap_or(0),
            }
        });
        if !first_turn {
            self.remember_completed_turn_life_loss();
            self.remember_completed_turn_noncombat_damage();
            for head in self.active_heads() {
                self.remember_completed_turn_attackers(head);
            }
            // Turn order goes on from the last normal turn that ended or
            // was skipped (CR 614.10).
            let after = match self.cleanup {
                Cleanup::Ended { after } => after,
                _ => self.order_after(),
            };
            self.cleanup = Cleanup::Due;
            // Extra turns (CR 500.7) come directly after the turn they were
            // added after, before the normal successor; that successor is
            // still the one `after`'s turn would have had.
            let extra = self.next_extra_turn();
            self.state.resume_after = extra.map(|_| after);
            let next = extra.map_or_else(
                || self.next_normal_turn(after),
                |seat| self.turn_leader(seat),
            );
            // In shared turns both heads expire goad below. A walk through
            // seat numbers could also expire the other team's goad.
            if extra.is_none() && !self.state.shared_turns() {
                self.state.advance_truce(after, next);
                crate::combat::goad::expire_between(&mut self.state, after, next);
                self.end_effects_of_turns_not_begun(after, next);
            }
            self.state.turn.active = next;
            self.state.turn.number += 1;
            // "When that creature dies this turn" watches no other turn.
            self.state
                .delayed
                .retain(|d| !d.when.lapses_with_the_turn());
            if extra.is_some() {
                self.start_extra_turn_triggers();
                for head in self.active_heads() {
                    self.state.game_facts.note_extra_turn(head);
                }
            }
            // Control of a player's turn ends as the next one begins, and
            // one waiting for this player's turn begins it (CR 724.1).
            self.begin_turn_controls();
        }
    }

    pub(crate) fn begin_turn(&mut self, first_turn: bool) {
        self.select_turn(first_turn);
        self.state.freeze_influence();
        if let Some(planar) = &mut self.state.planar {
            planar.rolls.fill(0);
            self.state.hand_plane_to(self.state.turn.active);
            self.sync_static_effects();
            self.state.refresh_characteristics();
        }
        // Summoning sickness uses each controller's most recent turn (CR 302.6).
        let stamp = self.state.timestamp;
        for head in self.active_heads() {
            let seat = &mut self.state.players[usize::from(head.get())];
            seat.turn_start_timestamp = stamp;
            seat.turns_started = seat.turns_started.saturating_add(1);
        }
        // Capture the turn boundary itself, before untap-step actions or
        // effects ending as this turn begins change the battlefield.
        // Always record it: an ability may arrive later and ask about it.
        let mut untapped_lands = 0_u32;
        let partner = self.state.other_head(self.state.turn.active);
        let mut partner_lands = 0_u32;
        // phasing: clear the previous history bit on phased-out permanents too.
        for id in self.state.zones.list(ZoneLocation::Battlefield) {
            let Some(object) = self.state.arena.get_mut(*id) else {
                continue;
            };
            let untapped = !object.status.contains(Status::TAPPED)
                && !object.status.contains(Status::PHASED_OUT);
            object.status.remove(Status::UNTAPPED_AT_TURN_START);
            if untapped {
                object.status.insert(Status::UNTAPPED_AT_TURN_START);
                if object
                    .characteristics()
                    .types
                    .contains(baylee_core::types::TypeSet::LAND)
                {
                    if object.controller == self.state.turn.active {
                        untapped_lands = untapped_lands.saturating_add(1);
                    } else if Some(object.controller) == partner {
                        partner_lands = partner_lands.saturating_add(1);
                    }
                }
            }
        }
        self.state.invalidate_projections();
        for head in self.active_heads() {
            self.expire_until_next_turn_effects(head);
        }
        self.start_awaited_attack_restrictions();
        self.state.per_turn.reset();
        self.begin_skipped_combats();
        // Continuous conditions reading turn history must not retain the
        // previous turn if an expiry refreshed layers before the reset.
        self.state.invalidate_projections();
        self.state.per_turn.untapped_lands_at_start = untapped_lands;
        self.state.remember_team_start();
        let hand_size = |head| {
            u32::try_from(self.state.zones.list(ZoneLocation::Hand(head)).len()).unwrap_or(u32::MAX)
        };
        self.state.per_turn.hand_size_at_start = hand_size(self.state.turn.active);
        if let Some(head) = partner {
            self.state.per_turn.other_head.hand_size_at_start = hand_size(head);
            self.state.per_turn.other_head.untapped_lands_at_start = partner_lands;
        }
        self.state.ability_fires.clear();
        self.loyalty_used_this_turn.clear();
        let active = self.state.turn.active;
        for player in &mut self.state.players {
            player.lands_played_this_turn = 0;
        }
        self.state.turn.phase = Phase::Beginning;
        self.state.turn.step = Step::Untap;
        self.combat_declared = CombatDeclared::None;
        self.state.journal.record(GameEvent::TurnStarted {
            number: self.state.turn.number,
            active,
        });
        // What a skipped turn left to do is "the first thing that happens
        // during the next step, phase, or turn to actually occur"
        // (CR 614.10b): this one. A permanent that has since left the
        // battlefield is a new object (CR 400.7) and is not untapped.
        for (id, version) in std::mem::take(&mut self.state.skip_followups) {
            if self
                .state
                .object(id)
                .is_some_and(|o| o.version == version && o.zone == Zone::Battlefield)
                && self.state.set_tapped(id, false)
            {
                // Journaled like every effect's untap, so "whenever ...
                // becomes untapped" sees it (`resolve::untap`).
                self.state
                    .record_tap_event(id, false, crate::event::Cause::Effect);
            }
        }
    }

    /// "This turn" is over for a combat phase nobody came to, and a turn
    /// without combat phases begins: however many effects said so, it is the
    /// same next turn.
    fn begin_skipped_combats(&mut self) {
        use baylee_cards_dsl::SkippedPart;
        let heads: SeatSet = self.active_heads().collect();
        let mut without = false;
        self.state
            .pending_skips
            .retain(|&(player, part)| match part {
                SkippedPart::CombatPhaseThisTurn => false,
                SkippedPart::CombatPhasesOfNextTurn if heads.contains(player) => {
                    without = true;
                    false
                }
                _ => true,
            });
        self.state.per_turn.skip_combat_phases |= without;
    }

    /// Between two normal turns lie those of players who left the game. What
    /// lasts until such a turn, or until a point in it, lasts until the turn
    /// would have begun, which is now (CR 800.4k, 800.4m).
    fn end_effects_of_turns_not_begun(&mut self, after: PlayerId, next: PlayerId) {
        // COMPAT(rules_revision 6): below it only goad ended here, and every
        // other effect of a player who left lasted for the rest of the game.
        if self.state.rules_revision < 6 {
            return;
        }
        let seats = self.state.players.len();
        for step in 1..seats {
            let seat = (usize::from(after.get()) + step) % seats;
            let player = PlayerId::new(u8::try_from(seat).expect("a seat"));
            if player == next {
                break;
            }
            if self.state.has_left(player) {
                self.state.effects.remove_where(|fx| {
                    fx.controller == player
                        && fx.duration == baylee_cards_dsl::Duration::UntilEndOfYourNextTurn
                });
                self.expire_until_next_turn_effects(player);
            }
        }
    }

    fn expire_until_next_turn_effects(&mut self, new_active: PlayerId) {
        crate::combat::goad::expire_for_turn(&mut self.state, new_active);
        // "Until the end of your next turn" transitions to "until end of turn"
        // when the controller's next turn starts, expiring in its cleanup step.
        self.state.effects.begin_turn(new_active);
        // "Until your next turn" effects end as their controller's turn
        // begins (Elspeth's flying, Teferi's sorcery-flash).
        self.state.effects.remove_where(|fx| {
            matches!(fx.duration, baylee_cards_dsl::Duration::UntilYourNextTurn)
                && fx.controller == new_active
        });
        crate::copiable_abilities::temporary::end_lasting(&mut self.state);
        self.state.delayed.retain(|d| {
            !(d.controller == new_active
                && matches!(
                    d.when,
                    crate::state::DelayedWhen::CreatureAttacksYouOrYourPlaneswalkerUntilYourNextTurn { .. }
                        | crate::state::DelayedWhen::OnEvent {
                            duration: baylee_cards_dsl::DelayedDuration::UntilYourNextTurn,
                            ..
                        }
                ))
        });
        self.state.play_permissions.retain_mut(|permission| {
            if permission.player == new_active {
                return permission.window.advance_turn_start();
            }
            true
        });
        if self
            .state
            .zones
            .list(ZoneLocation::Hand(new_active))
            .iter()
            .any(|&id| {
                self.state.object(id).is_some_and(|o| {
                    o.riders
                        .contains(&crate::object::Rider::RevealedInHandCantPlayUntilTurn)
                })
            })
        {
            let hand = self
                .state
                .zones
                .list(ZoneLocation::Hand(new_active))
                .clone();
            for card in hand {
                if let Some(obj) = self.state.object_mut(card) {
                    obj.riders
                        .retain(|r| *r != crate::object::Rider::RevealedInHandCantPlayUntilTurn);
                }
            }
        }
    }

    fn remember_completed_turn_attackers(&mut self, active: PlayerId) {
        // Arboria's "cast a spell or put a nontoken permanent onto the
        // battlefield during their last turn", for the turn ending now.
        let seat = usize::from(active.get());
        let acted = self
            .state
            .per_turn
            .spells_cast
            .get(seat)
            .is_some_and(|n| *n > 0)
            || self
                .state
                .per_turn
                .put_nontoken_permanent
                .get(seat)
                .copied()
                .unwrap_or(false);
        self.state.players[seat].last_turn_acted = acted;
        let history = &mut self.state.players[usize::from(active.get())].last_turn_attackers;
        history.clear();
        history.extend(
            self.state
                .per_turn
                .attacked
                .iter()
                .filter(|(_, _, player)| *player == active)
                .map(|&(object, version, _)| baylee_core::ids::DamageSourceRef { object, version }),
        );
        // Reuse the seat's buffer rather than allocate one tree node per attacker.
        history.sort_unstable();
        history.dedup();
        if self.state.last_turn_attacked_players.tracked {
            self.state
                .last_turn_attacked_players
                .items
                .retain(|rec| rec.attacker != active);
            for rec in &self.state.per_turn.opponents_attacked.items {
                if rec.attacker == active {
                    self.state.last_turn_attacked_players.items.push(
                        crate::state::per_turn::LastTurnAttackedRecord {
                            attacker: active,
                            defender: rec.defender,
                        },
                    );
                }
            }
        }
    }

    /// The player whose turn the normal order goes on from: the current
    /// turn's, or, during an extra turn, the normal turn it was added after
    /// (CR 500.7). In a duel an extra turn taken in the opponent's turn is
    /// followed by the extra turn's own player again, not by the opponent.
    pub(crate) fn order_after(&self) -> PlayerId {
        self.state.resume_after.unwrap_or(self.state.turn.active)
    }

    /// The turn after `after`'s would begin: an extra turn if one is queued
    /// (CR 500.7), else the next player's. "An effect that causes a player
    /// to skip an event, step, phase, or turn is a replacement effect"
    /// (CR 614.10), so the player whose turn it would be is first offered
    /// every skip they control; only then does it begin. Returns `true`
    /// when a question was asked.
    pub(crate) fn begin_next_turn(&mut self, after: PlayerId) -> bool {
        if let Some(limit) = self.house_rules.scenario.as_ref().and_then(|s| s.max_turns)
            && self.state.turn.number >= limit
            && !self.state.players[0].has_lost()
        {
            crate::sba::eliminate_player(
                &mut self.state,
                PlayerId::new(0),
                crate::event::LossReason::Effect,
            );
            if let Some(result) = self.game_result() {
                self.end_game(result);
                return true;
            }
        }
        self.cleanup = Cleanup::Ended { after };
        let next = self.state.extra_turns.front().copied().map_or_else(
            || self.next_normal_turn(after),
            |seat| self.turn_leader(seat),
        );
        if self.offer_turn_skip(next, Vec::new()) {
            return true;
        }
        self.begin_or_skip_turn(next);
        false
    }

    /// Finish replacement selection, consuming one mandatory skip if owed.
    /// Optional replacements already chosen do not consume this obligation.
    pub(crate) fn begin_or_skip_turn(&mut self, player: PlayerId) {
        for head in self.state.turn_members(self.turn_leader(player)) {
            let skips = &mut self.state.players[usize::from(head.get())].turns_to_skip;
            if *skips != 0 {
                *skips -= 1;
                self.skip_pending_turn();
                return;
            }
        }
        self.begin_turn(false);
    }

    /// Omit the pending normal or extra turn without starting or resetting it.
    pub(crate) fn skip_pending_turn(&mut self) {
        let Cleanup::Ended { after } = self.cleanup else {
            unreachable!("a turn can only be skipped at its boundary")
        };
        let after = if self.state.extra_turns.pop_front().is_some() {
            let skipped = crate::state::DelayedWhen::ExtraTurnPending(self.state.extra_turns.len());
            self.state.delayed.retain(|d| d.when != skipped);
            after
        } else {
            let next = self.next_normal_turn(after);
            self.state.advance_truce(after, next);
            next
        };
        self.cleanup = Cleanup::Ended { after };
    }

    /// Asks `player` about the first skip replacement they control that
    /// applies to the turn they would begin and that they have not
    /// declined for it: a tapped permanent with
    /// `ReplacementRule::SkipTurnToUntapSelf` (Time Vault). Each one gets a
    /// single opportunity at the event (CR 614.5), so `declined` carries
    /// those already answered no. Returns `false` when none is left.
    pub(crate) fn offer_turn_skip(&mut self, player: PlayerId, declined: Vec<ObjectId>) -> bool {
        use baylee_cards_dsl::{AbilityDef, ReplacementRule};
        if self.state.players[usize::from(player.get())].has_lost() {
            return false;
        }
        let state = &self.state;
        let Some((source, player)) = state
            .replacement_rules
            .iter()
            .filter(|r| {
                r.rule == ReplacementRule::SkipTurnToUntapSelf
                    && state.turn_member(r.controller, player)
            })
            .map(|r| (r.source, r.controller))
            .filter(|(s, _)| !declined.contains(s))
            .find(|(s, controller)| {
                state.object(*s).is_some_and(|o| {
                    o.zone == Zone::Battlefield
                        && o.controller == *controller
                        && o.status.contains(Status::TAPPED)
                        && !o.status.contains(Status::PHASED_OUT)
                })
            })
        else {
            return false;
        };
        let ability = state.printed_ability_list(source).and_then(|list| {
            let index = list.abilities.iter().position(|a| {
                matches!(
                    a,
                    AbilityDef::Replacement(ReplacementRule::SkipTurnToUntapSelf)
                )
            })?;
            list.entry(index)?.provenance.ability_ref()
        });
        self.pending_plan = Some(PlanKind::SkipTurn { source, declined });
        self.pending = Pending::YesNo {
            player,
            prompt: crate::choice::YesNoPrompt::SkipTurn { source },
            source: ability,
        };
        self.awaiting_answer = true;
        true
    }

    /// Asks about the first waiting draw Island Sanctuary could replace
    /// (`GameState::draws_to_offer`), after making every draw ahead of it
    /// that nobody may skip. The turn-based draw (CR 504.1) comes here, and
    /// so does anything queued outside a resolution. Returns `true` when a
    /// question was asked.
    pub(crate) fn offer_queued_draw(&mut self) -> bool {
        let defer_miracle = self.defer_miracle_reveal();
        let Some((player, source)) = self.state.next_draw_offer_deferring(defer_miracle) else {
            return false;
        };
        self.ask_draw_skip(player, source);
        true
    }

    /// Whether a spell or ability is being announced or paid for, so that a
    /// miracle reveal said yes to now waits, with its trigger, until the
    /// cast or activation is complete or reversed (CR 121.8). The reveal
    /// question itself is still asked as the card is drawn. Below rules
    /// revision 1 nothing is ever deferred, because nothing is asked then.
    pub(crate) fn defer_miracle_reveal(&self) -> bool {
        self.cast_wizard.is_some()
            || self.activation_payment.is_some()
            || self.mana_window.as_ref().is_some_and(|window| {
                matches!(
                    window.suspended,
                    super::super::PaymentContinuation::Activation(_)
                        | super::super::PaymentContinuation::Miracle { .. }
                        | super::super::PaymentContinuation::AssistMana(_)
                        | super::super::PaymentContinuation::GrantedAction { .. }
                        | super::super::PaymentContinuation::LandMana(_)
                        | super::super::PaymentContinuation::Cast { .. }
                )
            })
    }

    /// Puts the question about the front waiting draw on the table.
    pub(crate) fn ask_draw_skip(
        &mut self,
        player: PlayerId,
        source: crate::state::DrawReplacement,
    ) {
        self.pending_plan = Some(PlanKind::SkipDraw { source });
        self.pending = self.state.draw_offer_question(player, source);
        self.awaiting_answer = true;
    }

    /// Asks which complete replacement applies to the front waiting life gain.
    /// Returns `true` when a question was asked.
    pub(crate) fn offer_queued_life_gain(&mut self) -> bool {
        let Some(player) = self.state.next_life_gain_offer() else {
            return false;
        };
        self.pending_plan = Some(PlanKind::LifeGainReplacement);
        self.pending = self.state.life_gain_question(player);
        self.awaiting_answer = true;
        true
    }

    /// Creates the tokens owed to what happened outside a resolution. Returns
    /// `true` when a question was asked first.
    pub(crate) fn offer_owed_tokens(&mut self) -> bool {
        let since = self.state.journal.last_seq();
        self.state.entries.begin_event(since, None);
        let Some(question) = crate::resolve::token_offer::settle_owed(&mut self.state) else {
            return false;
        };
        self.pending_plan = Some(PlanKind::OwedTokens);
        self.pending = question;
        self.awaiting_answer = true;
        true
    }

    /// Queues delayed actions (suspend finishes, a pact's price) when the
    /// upkeep step begins.
    /// Whether `object` has suspend (CR 702.62b): either granted via
    /// [`crate::object::Rider::Suspend`] or printed as `AbilityDef::Suspend` on
    /// a face-up card. A face-down card in exile has no printed abilities
    /// (CR 708.2).
    pub(crate) fn object_has_suspend(&self, object: &crate::object::GameObject) -> bool {
        self.state.has_suspend(object)
    }

    fn advance_suspend(&mut self, active: PlayerId) {
        // Suspend countdown: decrement time counters, cast at zero (CR 702.62a-b).
        let suspended: Vec<ObjectId> = self
            .state
            .zones
            .list(ZoneLocation::Exile(active))
            .iter()
            .filter(|id| {
                self.state
                    .object(**id)
                    .is_some_and(|o| self.object_has_suspend(o))
            })
            .copied()
            .collect();
        for card in suspended {
            let remaining = self
                .state
                .object(card)
                .map_or(0, |o| o.counters.get(baylee_cards_dsl::CounterKind::Time));
            // COMPAT(rules_revision 9): the last counter used to disappear
            // without an event. Now queue_new_triggers sees the removal
            // and schedules the cast as it does for time travel (CR 702.62).
            if remaining == 1 && self.state.rules_revision < 9 {
                if let Some(obj) = self.state.object_mut(card) {
                    obj.counters.set(baylee_cards_dsl::CounterKind::Time, 0);
                }
                self.delayed_queue.push_back((
                    active,
                    crate::state::DelayedAction::CastFromExileWithoutPaying {
                        card,
                        version: self.state.object(card).map_or(0, |o| o.version),
                    },
                ));
            } else if remaining > 0 {
                crate::replacement::remove_counters(
                    &mut self.state,
                    card,
                    baylee_cards_dsl::CounterKind::Time,
                    1,
                );
            }
        }
    }

    pub(crate) fn queue_upkeep_delayed(&mut self) {
        // COMPAT(rules_revision 10): from it on the countdown is a triggered
        // ability (`exile_keywords`).
        if self.suspend_skips_the_stack() {
            for head in self.active_heads() {
                self.advance_suspend(head);
            }
        }
        // Delayed triggers registered for this upkeep.
        let mut i = 0;
        while i < self.state.delayed.len() {
            let fire = match self.state.delayed[i].when {
                crate::state::DelayedWhen::NextUpkeep | crate::state::DelayedWhen::EachUpkeep => {
                    self.state
                        .is_active_player(self.state.delayed[i].controller)
                }
                crate::state::DelayedWhen::NextUpkeepOfAnyone => true,
                _ => false,
            };
            if fire {
                let trigger = if self.state.delayed[i].when == crate::state::DelayedWhen::EachUpkeep
                {
                    let trigger = self.state.delayed[i].clone();
                    i += 1;
                    trigger
                } else {
                    self.state.delayed.remove(i)
                };
                self.delayed_queue
                    .push_back((trigger.controller, trigger.action));
            } else {
                i += 1;
            }
        }
        self.queue_at_step(baylee_cards_dsl::DelayedStep::Upkeep);
    }

    /// The name a synthetic ability on the stack goes by: its source's, or,
    /// for the monarch's abilities, which have none (CR 726.2), the
    /// designation's. Falling back to name `0` named them after whatever
    /// card was interned first.
    pub(super) fn synthetic_source_name(
        &mut self,
        source: ObjectId,
        source_version: Option<u32>,
        effects: &[baylee_cards_dsl::Effect],
    ) -> NameRef {
        if source == ObjectId::NO_SOURCE {
            return self.state.names.intern(sourceless_trigger_name(effects));
        }
        self.state
            .object(source)
            .or_else(|| self.state.damage_source(source, source_version))
            .map_or(NameRef::new(0), |o| o.base.name)
    }

    /// Pushes a synthetic trigger (prowess, ward, granted abilities, a
    /// reflexive one) with explicitly chosen targets onto the stack.
    pub(crate) fn push_synthetic_trigger_with_targets(
        &mut self,
        t: &crate::trigger::PendingTrigger,
        targets: SmallVec<[ObjectId; 2]>,
        players: baylee_core::ids::SeatSet,
    ) -> Option<ObjectId> {
        let synthetic = t.synthetic_effects?;
        // Identity, not a precondition — see the sibling branch in
        // `stack_triggers`. A cardless source triggers like any other.
        let card = self
            .state
            .object(t.source)
            .or_else(|| self.state.damage_source(t.source, t.source_version))
            .filter(|o| !o.status.contains(crate::object::Status::FACE_DOWN))
            .and_then(|o| o.card)
            .map(|c| c.index);
        let name = self.synthetic_source_name(t.source, t.source_version, synthetic);
        let base = self.state.bare_base(name);
        let id = self.state.arena.insert_with(|id| {
            let mut obj = GameObject::new_ability_on_stack(
                id,
                t.controller,
                AbilityLoc {
                    card,
                    index: baylee_core::ids::AbilityRef::SYNTHETIC,
                    source: t.source,
                },
                targets,
                base,
            );
            // Player targets belong to the same announcement as object
            // targets. Write both before the empty-effect check below, which
            // must see a player-only target as a real target.
            obj.target_players = players;
            if players.len() == 1 {
                obj.chosen_player = players.iter().next();
            }
            // What the targets were chosen against. CR 608.2b re-checks
            // them against it at resolution, as it does a spell's.
            obj.set_target_req(t.synthetic_target);
            obj
        });
        self.synthetic_fx.insert(id, synthetic);
        self.state
            .zones
            .insert(id, ZoneLocation::Stack, ZonePosition::Top, false);
        self.bind_top_trigger(t);
        self.state.capture_linked_references(id, synthetic);
        self.state.journal.record(GameEvent::AbilityTriggered {
            object: id,
            source: t.source,
            ability_index: baylee_core::ids::AbilityRef::SYNTHETIC,
            controller: t.controller,
        });
        if self.discard_empty_trigger_without_effect(id) {
            None
        } else {
            self.note_crime_if_any(t.controller, id);
            Some(id)
        }
    }

    /// Queues the delayed actions that fire as one of the active player's
    /// main phases begins (Mana Drain's mana).
    ///
    /// Either main phase: "your next main phase" is the next one to begin,
    /// so a Drain resolved in its controller's first main phase pays in that
    /// turn's second (the card's ruling of 2020-11-10). It used to wait for
    /// the next first main phase, a turn late.
    pub(crate) fn queue_main_phase_delayed(&mut self, first_main: bool) {
        let mut i = 0;
        while i < self.state.delayed.len() {
            let fire = matches!(
                (self.state.delayed[i].when, first_main),
                (crate::state::DelayedWhen::NextMain, _)
                    | (crate::state::DelayedWhen::NextFirstMain, true)
            ) && self
                .state
                .is_active_player(self.state.delayed[i].controller);
            if fire {
                let trigger = self.state.delayed.remove(i);
                self.delayed_queue
                    .push_back((trigger.controller, trigger.action));
            } else {
                i += 1;
            }
        }
        self.queue_at_step(baylee_cards_dsl::DelayedStep::MainPhase);
    }

    /// Whether `id` is a Saga.
    ///
    /// "Has a chapter ability" rather than "has the Saga subtype", because
    /// that is already how CR 715.4's sacrifice is recognised further down
    /// this file, and two sites answering the same question two ways is how
    /// a permanent gets a counter nobody then reads. It is also the reading
    /// that survives a copy: [`Object::abilities`] follows `own_abilities`,
    /// so a permanent that has become a copy of a Saga answers with the
    /// chapters it has become.
    pub(super) fn is_saga(&self, id: ObjectId) -> bool {
        self.state.object(id).is_some_and(|o| {
            o.abilities(&self.lookup)
                .iter()
                .any(baylee_cards_dsl::AbilityDef::is_saga_chapter)
        })
    }

    /// Whether a chapter ability of `source` has triggered and not yet left
    /// the stack — the clause that holds CR 715.4's sacrifice back.
    ///
    /// An ability on the stack carries the list its source had when it
    /// triggered (`own_abilities`), so the index in its [`AbilityLoc`] is
    /// read against *that* and not against the permanent as it stands now:
    /// the question is what this ability is, and it stopped being the
    /// permanent's business the moment it went on the stack (CR 113.7a).
    /// An ability with no such entry — a synthetic one, whose index is
    /// [`baylee_core::ids::AbilityRef::SYNTHETIC`] — is not a chapter.
    ///
    /// [`AbilityLoc`]: crate::object::AbilityLoc
    fn a_chapter_of_it_is_still_on_the_stack(&self, source: ObjectId) -> bool {
        self.state
            .zones
            .list(ZoneLocation::Stack)
            .iter()
            .filter_map(|id| self.state.object(*id))
            .filter(|o| o.kind == ObjectKind::AbilityOnStack)
            .any(|o| {
                o.ability.is_some_and(|loc| {
                    loc.source == source
                        && self.state.object(source).is_some_and(|current| {
                            o.riders.iter().any(|rider| {
                                matches!(
                                    rider,
                                    crate::object::Rider::AbilitySourceVersion(version)
                                        if *version == current.version
                                )
                            })
                        })
                        && o.printed_abilities(&self.lookup)
                            .get(loc.index as usize)
                            .is_some_and(baylee_cards_dsl::AbilityDef::is_saga_chapter)
                })
            })
    }

    /// A chapter is owed from counter placement until its ability leaves
    /// the stack (CR 715.4). Collection runs before SBAs, and frozen ability
    /// lists keep this true even when the Saga subsequently changes faces.
    fn a_chapter_of_it_has_triggered(&self, source: ObjectId) -> bool {
        let Some(version) = self.state.object(source).map(|object| object.version) else {
            return false;
        };
        self.a_chapter_of_it_is_still_on_the_stack(source)
            || self.trigger_queue.iter().any(|trigger| {
                trigger.source == source
                    && trigger.source_version == Some(version)
                    && self
                        .trigger_abilities(trigger)
                        .get(trigger.ability_index as usize)
                        .is_some_and(baylee_cards_dsl::AbilityDef::is_saga_chapter)
            })
    }

    /// One simultaneous SBA event, including Saga sacrifices and every
    /// answered legend choice, followed by its graveyard-order choices.
    pub(super) fn run_state_based_actions(&mut self) -> sba::SbaOutcome {
        let finished_sagas = self.finished_sagas();
        let since = self.state.journal.last_seq();
        let queued_sources: SmallVec<[baylee_core::ids::DamageSourceRef; 4]> = self
            .trigger_queue
            .iter()
            .filter_map(|trigger| {
                trigger
                    .source_version
                    .map(|version| baylee_core::ids::DamageSourceRef {
                        object: trigger.source,
                        version,
                    })
            })
            .collect();
        let outcome = sba::run_with_context(
            &mut self.state,
            &self.lookup,
            &finished_sagas,
            &queued_sources,
        );
        crate::graveyard_order::capture(&mut self.state, since);
        outcome
    }

    /// CR 715.4: a Saga whose lore counters cover its final chapter, and
    /// which no chapter of its own has triggered and not yet left the stack,
    /// is sacrificed by its controller.
    ///
    /// It is a state-based action and the rule says so in as many words, so
    /// what matters is that it is asked about a *state* and not about an
    /// event. This lived in [`Self::finish_resolution`] instead, on the way
    /// past a chapter that had just resolved, which answers the same in
    /// every game where every chapter resolves — and a chapter can leave the
    /// stack without resolving. Countered by Tishana's Tidebinder, the last
    /// chapter took the sacrifice with it and the Saga stayed on the
    /// battlefield for the rest of the game.
    ///
    /// "Has a chapter ability" is read through [`Object::abilities`] rather
    /// than off the printed face, so a permanent that has *become* a copy of
    /// a Saga answers with the chapters it has become — the same reading
    /// [`Self::is_saga`] uses, and the reason the rule's own "with one or
    /// more chapter abilities" needs no subtype here.
    ///
    /// The applicable Saga sacrifices, planned before the simultaneous
    /// SBA pass mutates any object (CR 704.3).
    ///
    /// [`Object::abilities`]: crate::object::GameObject::abilities
    fn finished_sagas(&self) -> Vec<ObjectId> {
        let mut finished_sagas = Vec::new();
        // A phased-out Saga is not sacrificed (CR 702.26b).
        for id in self.state.battlefield_view() {
            let finished = self.state.object(id).is_some_and(|o| {
                // Every Saga on the battlefield has at least one lore
                // counter (CR 715.3a), so this is the whole step for a
                // board with no Saga on it and costs one field read per
                // permanent rather than an abilities lookup.
                if o.counters.get(baylee_cards_dsl::CounterKind::Lore) == 0 {
                    return false;
                }
                let max = o
                    .abilities(&self.lookup)
                    .iter()
                    .map(baylee_cards_dsl::AbilityDef::max_saga_chapter)
                    .max()
                    .unwrap_or(0);
                max > 0 && o.counters.get(baylee_cards_dsl::CounterKind::Lore) >= u16::from(max)
            });
            // The second half of the sentence, asked only once the counters
            // say yes to the first: a Saga can arrive on several counters at
            // once and owe several chapters, and the stack is
            // last-in-first-out, so the *highest* one resolves first and
            // would otherwise carry the Saga to the graveyard with its
            // earlier chapters still waiting to resolve on a permanent that
            // is no longer there.
            if !finished || self.a_chapter_of_it_has_triggered(id) {
                continue;
            }
            finished_sagas.push(id);
        }
        finished_sagas
    }

    /// As the active player's precombat main phase begins, each Saga they
    /// control takes a lore counter and every chapter that count crosses
    /// triggers (CR 505.4, CR 715.3c, CR 715.2b).
    ///
    /// This counter is **not** doubled, which is the whole reason
    /// [`crate::replacement::record_counters`] exists beside `put_counters`:
    /// CR 614.16 reaches what a resolving spell or ability's effect places
    /// and what another replacement effect places, and a turn-based action
    /// is neither. The counter a Saga takes as it *enters* is a replacement
    /// effect and is doubled — the two halves of CR 715.3 land on opposite
    /// sides of the same rule.
    pub(crate) fn saga_precombat_main_counters(&mut self) {
        for id in self.state.battlefield_view() {
            if self
                .state
                .object(id)
                .is_none_or(|object| !self.state.is_active_player(object.controller))
                || !self.is_saga(id)
            {
                continue;
            }
            crate::replacement::record_counters(
                &mut self.state,
                id,
                baylee_cards_dsl::CounterKind::Lore,
                1,
            );
        }
    }

    /// Who was dealt noncombat damage in the turn that just ended, where a
    /// card asks about it (`Condition::NoncombatDamageLastTurn`).
    fn remember_completed_turn_noncombat_damage(&mut self) {
        if self.state.per_turn.noncombat_damage_last_turn.0.tracked {
            self.state.per_turn.noncombat_damage_last_turn.0.items =
                self.state.per_turn.dealt_noncombat_damage();
        }
    }

    /// The seats that lost life in the turn that just ended, for "if a player
    /// lost life last turn" (`Condition::LifeLostLastTurn`).
    fn remember_completed_turn_life_loss(&mut self) {
        let history = &mut self.state.per_turn.life_lost_last_turn.items;
        history.clear();
        history.extend(
            self.state
                .players
                .iter()
                .zip(&self.state.per_turn.life_lost)
                .filter_map(|(player, lost)| lost.then_some(player.id)),
        );
    }

    /// Queues delayed actions that fire at the beginning of the end step
    /// (Venser +2's returned permanents) — fires for ANY controller, not
    /// just the active player.
    pub(crate) fn queue_end_step_delayed(&mut self) {
        self.queue_delayed_at(crate::state::DelayedWhen::NextEndStep);
        self.queue_delayed_at(crate::state::DelayedWhen::NextYourEndStep);
        self.queue_at_step(baylee_cards_dsl::DelayedStep::EndStep);
    }

    /// Queues the delayed triggers that wait for "end of combat": they
    /// trigger as the end of combat step begins (CR 511.2), for any
    /// controller.
    pub(crate) fn queue_end_of_combat_delayed(&mut self) {
        self.queue_delayed_at(crate::state::DelayedWhen::EndOfCombat);
        self.queue_delayed_at(crate::state::DelayedWhen::EndOfCombatThisTurn);
        self.queue_at_step(baylee_cards_dsl::DelayedStep::CombatEnd);
    }

    /// End advance-payment windows before the turn-based draw or its replacement.
    pub(super) fn queue_draw_debts(&mut self) {
        let heads: SeatSet = self.active_heads().collect();
        let mut expired = std::collections::BTreeSet::new();
        let queue = &mut self.delayed_queue;
        self.state.delayed.retain(|delayed| {
            if delayed.when != crate::state::DelayedWhen::NextDraw
                || !heads.contains(delayed.controller)
            {
                return true;
            }
            if let crate::state::DelayedAction::DrawStepLifeLoss { obligation, .. } = delayed.action
            {
                expired.insert(obligation);
            }
            queue.push_back((delayed.controller, delayed.action.clone()));
            false
        });
        self.state
            .granted_actions
            .retain(|grant| !expired.contains(&grant.offer.id));
    }

    /// Queue every delayed trigger at this step, whoever controls it.
    pub(super) fn queue_delayed_at(&mut self, when: crate::state::DelayedWhen) {
        let mut i = 0;
        while i < self.state.delayed.len() {
            if self.state.delayed[i].when == when
                && (when != crate::state::DelayedWhen::NextYourEndStep
                    || self
                        .state
                        .is_active_player(self.state.delayed[i].controller))
            {
                let trigger = self.state.delayed.remove(i);
                self.delayed_queue
                    .push_back((trigger.controller, trigger.action));
            } else {
                i += 1;
            }
        }
    }

    /// Queue every [`DelayedWhen::AtStep`] matching `step` and the active turn's player.
    pub(super) fn queue_at_step(&mut self, step: baylee_cards_dsl::DelayedStep) {
        let mut i = 0;
        while i < self.state.delayed.len() {
            let matches_step = match self.state.delayed[i].when {
                crate::state::DelayedWhen::AtStep {
                    step: s,
                    players,
                    recurring,
                    ..
                } if s == step
                    && players
                        .is_none_or(|set| self.active_heads().any(|head| set.contains(head))) =>
                {
                    Some(recurring)
                }
                _ => None,
            };
            match matches_step {
                Some(true) => {
                    let trigger = self.state.delayed[i].clone();
                    i += 1;
                    self.delayed_queue
                        .push_back((trigger.controller, trigger.action));
                }
                Some(false) => {
                    let trigger = self.state.delayed.remove(i);
                    self.delayed_queue
                        .push_back((trigger.controller, trigger.action));
                }
                None => {
                    i += 1;
                }
            }
        }
    }
}

/// What a triggered ability with no source goes by: a designation's or a
/// rule's own (CR 726.2).
pub(super) const fn sourceless_trigger_name(effects: &[baylee_cards_dsl::Effect]) -> &'static str {
    if matches!(effects, [baylee_cards_dsl::Effect::Planeswalk]) {
        "Planeswalk"
    } else if matches!(effects, [baylee_cards_dsl::Effect::Radiation]) {
        "Radiation"
    } else if matches!(effects, [baylee_cards_dsl::Effect::IncreaseSpeed]) {
        "Speed"
    } else if matches!(
        effects,
        [baylee_cards_dsl::Effect::AddManaAmountFor {
            amount: baylee_cards_dsl::Amount::EventAmount,
            ..
        }]
    ) {
        "Delayed mana"
    } else {
        "Monarch"
    }
}

/// The engine's own steps, named for the card test crates (`test-support`) and
/// their kit: the steps stay the engine's, these only call them.
#[cfg(any(test, feature = "test-support"))]
impl<L: CardLookup, D: crate::engine::LoopDetection> Engine<L, D> {
    #[doc(hidden)]
    pub fn offer_queued_draw_for_tests(&mut self) -> bool {
        self.offer_queued_draw()
    }
}
