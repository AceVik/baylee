//! A player leaving the game while a question is on the table (CR 800.4a).
//!
//! A concession is legal at any moment and from any seat (CR 104.3a), so
//! it often comes from a seat that is not the one being asked. What happens
//! to the question depends on where it lives.
//!
//! - **Priority, and the step machine's own questions** (attackers,
//!   blockers, the cleanup discard): the machine runs and asks them again
//!   from the board the leaver left behind. A priority held by anybody else
//!   stays with them (#275).
//! - **A question held in a slot above the machine**: a spell being cast
//!   ([`Engine::cast_wizard`]), an activation or a trigger waiting for its
//!   targets ([`Engine::pending_plan`]), a resolution waiting for a choice
//!   ([`Engine::resolution`]), or a payment window opened over one
//!   ([`Engine::mana_window`]). Nobody has priority in any of these
//!   (CR 117.2e; CR 601.2i gives the caster priority only once the spell
//!   *is* cast), so the machine must not run in between. None of them can
//!   be asked again from the board either. Running the machine once dropped
//!   the cast and handed priority to the next seat, and started a
//!   resolving spell over from its first instruction, so Brainstorm drew
//!   six (#277). The question stays, less what named the leaver or what
//!   they owned.
//! - **The leaver's own question in such a slot**: a cast, an activation or
//!   a trigger of theirs that has not reached the stack goes with them
//!   (CR 800.4a; a trigger is never put on the stack, CR 800.4d). A
//!   resolution goes on without them, whoever controls it (CR 608.2m), and
//!   what it asked of them is neither chosen nor paid (CR 800.4f).

use super::{Engine, PlanKind, resolve, sba};
use crate::choice::{Pending, PlayerAction};
use crate::event::LossReason;
use crate::resolve::{AwaitingOp, Flow, Resolution};
use crate::state::CardLookup;
use baylee_core::ids::{ObjectId, PlayerId};

/// How many questions in a row a resolution skips for players who have left:
/// more than the most often anything is repeated (`REPEAT_CAP`), with dozens
/// of questions each time.
const QUESTIONS_SKIPPED: usize = 64 * crate::resolve::REPEAT_CAP as usize;
/// `COMPAT(rules_revision 7)`: below it three questions repeated often enough
/// were more than this, and the rest of the ability was lost.
const QUESTIONS_SKIPPED_BEFORE: usize = 10_000;

impl<L: CardLookup, D: crate::engine::LoopDetection> Engine<L, D> {
    /// `player` concedes (CR 104.3a).
    pub(crate) fn concede(&mut self, player: PlayerId) {
        if self.state.archenemy().is_some() && self.cancel_team_declaration() {
            // Return the mana before the leaver takes their cards with them.
            // Any surviving primary must declare from the new board.
            sba::eliminate_player(&mut self.state, player, LossReason::Conceded);
            self.awaiting_answer = false;
            self.run_until_choice();
            return;
        }
        if !self.holds_a_question() {
            self.concede_to_the_machine(player);
            return;
        }
        let asked = self.pending.asked();
        // Targets named one at a time are asked for again as a group: what
        // was named may have left with its owner.
        let relation = self.whole_related();
        // A pass the leaver made earlier in the round is not a pass by a
        // player still in the game (CR 117.4), as in #275's path. The round
        // is only paused under this question: a refused draw offer hands it
        // back exactly as it was.
        if let Some(holder) = self.priority_holder
            && holder != player
            && self.passed_before(player, holder)
        {
            self.passes -= 1;
        }
        let exiled = sba::eliminate_player(&mut self.state, player, LossReason::Conceded);
        // CR 104.2a: the game is over the moment the last opponent leaves,
        // whatever was being asked.
        if let Some(result) = self.game_result() {
            self.end_game(result);
            return;
        }
        // The other players' choices still wait for the rest of the team.
        if matches!(self.pending_plan, Some(PlanKind::TeamDiscard(_))) && asked == Some(player) {
            self.awaiting_answer = false;
            self.answer_cleanup_discard(player, Vec::new());
            if !self.awaiting_answer {
                self.run_until_choice();
            }
            return;
        }
        // A spell's ending is asked again from the board the leaver left: a
        // spell of theirs went with them, and what they controlled may have
        // been what competed. Their leaving was an event of its own, so a
        // rule of theirs has nothing to say about the move still to come
        // (#291). Nobody chooses what is left alone.
        if let Some(PlanKind::SpellEnding { spell }) = self.pending_plan {
            self.pending_plan = None;
            self.awaiting_answer = false;
            crate::replacement::expire_departed_rules(&mut self.state);
            if !self.ask_spell_ending(spell) {
                self.finish_spell(spell, None);
                self.run_until_choice();
            }
            return;
        }
        // Tokens that are owed are created without the leaver's answer, or
        // not at all if they were the leaver's (CR 800.4a).
        if matches!(self.pending_plan, Some(PlanKind::OwedTokens)) {
            self.pending_plan = None;
            self.awaiting_answer = false;
            resolve::token_offer::drop_waiting(&mut self.state);
            self.run_until_choice();
            return;
        }
        if self.state.entries.waiting() {
            crate::entry::refresh_after_departure(&mut self.state);
            self.awaiting_answer = false;
            self.run_until_choice();
            return;
        }
        if self.refresh_damage_question() {
            return;
        }
        if let Some(res) = &mut self.resolution
            && let Some(pending) = resolve::coin_stakes::refresh_choice(&self.state, res)
        {
            self.pending = pending;
            self.awaiting_answer = true;
            return;
        }
        if self.ask_the_board_again(asked == Some(player)) {
            return;
        }
        if asked != Some(player)
            && let Some(res) = self.resolution.as_mut()
            && let Some(flow) = resolve::refresh_change(&mut self.state, res)
        {
            let res = self
                .resolution
                .take()
                .expect("the change of targets in progress");
            self.go_on_with(res, flow);
            return;
        }
        if self.took_away_what_was_asked_about(player, asked) {
            return;
        }
        if asked == Some(player) {
            self.drop_the_leavers_question(player);
        } else if !self.refresh_attack_sacrifice()
            && (!self.forget_the_departed(&exiled)
                || relation.is_some_and(|relation| !self.relate_again(relation)))
        {
            self.cannot_comply();
        }
    }

    /// What the leaver took along was a payment's artifact, an activation's
    /// cost or a target another player had named: the question ends or starts
    /// over. Returns whether it was one of these.
    fn took_away_what_was_asked_about(
        &mut self,
        player: PlayerId,
        asked: Option<PlayerId>,
    ) -> bool {
        if let Some(mut res) = self.payment_without_an_artifact() {
            let flow = resolve::resume_tax_choice(&mut self.state, &mut res, false);
            self.go_on_with(res, flow);
            return true;
        }
        if let Some(activator) = asked.filter(|p| *p != player)
            && (self.discard_lost_its_spell() || self.tap_pair_lost_a_creature(activator))
        {
            self.reverse_activation(activator);
            self.awaiting_answer = false;
            self.run_until_choice();
            return true;
        }
        if asked != Some(player) && self.must_reselect_opponents_objects() {
            if let Some(PlanKind::SyntheticTriggerTarget { trigger, .. }) = self.pending_plan.take()
            {
                self.trigger_queue.push_front(trigger);
            }
            self.awaiting_answer = false;
            self.run_until_choice();
            return true;
        }
        false
    }

    fn cancel_team_declaration(&mut self) -> bool {
        use super::PaymentContinuation::{AttackTax, BlockTax};
        let Some(window) = self
            .mana_window
            .take_if(|w| matches!(w.suspended, AttackTax { .. } | BlockTax { .. }))
        else {
            return false;
        };
        let (AttackTax { taxes, opened, .. } | BlockTax { taxes, opened, .. }) = window.suspended
        else {
            unreachable!()
        };
        self.resolution = None;
        self.give_back_window(taxes.primary.player, &opened);
        true
    }

    /// A departure can change control as well as remove an earlier
    /// target. Rebuild the mandatory group from the surviving opponents
    /// before taking another answer (CR 800.4a, 603.3d).
    fn must_reselect_opponents_objects(&self) -> bool {
        // COMPAT(rules_revision 9): earlier games kept the original group.
        self.state.rules_revision >= 9
            && matches!(&self.pending_plan,
                Some(PlanKind::Trigger { per_opponent: Some(group), .. }
                    | PlanKind::SyntheticTriggerTarget { per_opponent: Some(group), .. })
                    if group.min_per_player > 0
                        && matches!(group.spec, baylee_cards_dsl::TargetSpec::ObjectOfEachOpponent(_)))
    }

    /// The artifact's owner can leave while another opponent is deciding
    /// whether to pay or while that opponent is producing the mana.
    fn payment_without_an_artifact(&mut self) -> Option<Resolution> {
        let gone = |res: &Resolution| {
            matches!(
                res.awaiting,
                Some(AwaitingOp::PlayerMayPay {
                    outcome: resolve::ManaPaymentOutcome::AnyOpponent { .. },
                    ..
                })
            ) && res.targeted
                && resolve::this_to_affect(&self.state, res).is_none()
        };
        match self.pending {
            Pending::YesNo { .. } => self.resolution.take_if(|res| gone(res)),
            Pending::Priority { .. } => {
                let window = self.mana_window.take_if(|window| {
                    matches!(&window.suspended, super::PaymentContinuation::Tax(res) if gone(res))
                })?;
                let super::PaymentContinuation::Tax(res) = window.suspended else {
                    unreachable!()
                };
                Some(*res)
            }
            _ => None,
        }
    }

    /// Whether the question on the table lives in a slot above the machine,
    /// which running the machine would drop rather than ask again.
    ///
    /// A priority counts only inside a payment window. Anywhere else it
    /// belongs to the round, which #275's path answers.
    fn holds_a_question(&self) -> bool {
        match self.pending {
            Pending::Priority { .. } => self.mana_window.is_some(),
            _ => {
                self.mana_window.is_some()
                    || self.cast_wizard.is_some()
                    || self.pending_plan.is_some()
                    || self.resolution.is_some()
                    || self.combat_damage.is_some()
                    || self.attack_sacrifice.is_some()
                    || self.state.entries.waiting()
            }
        }
    }

    /// A question the state asks and nobody's spell or ability is asked
    /// again from the board the leaver left, of whoever is still in the game:
    /// an effect it names may have gone with its owner.
    ///
    /// A step that waits to end until somebody has said what their unspent
    /// mana becomes goes on ending. Running the machine instead would hand
    /// out priority in it a second time.
    fn ask_the_board_again(&mut self, theirs: bool) -> bool {
        if let Some(PlanKind::UnspentMana { said, .. }) = self
            .pending_plan
            .take_if(|plan| matches!(plan, PlanKind::UnspentMana { .. }))
        {
            self.awaiting_answer = false;
            // What the leaver took along no longer says anything.
            self.sync_static_effects();
            self.end_step(said);
            self.run_until_choice();
            return true;
        }
        // The leaver's own is declined with every other question of theirs.
        // COMPAT(rules_revision 6): below it a question of somebody else's
        // stood as it was.
        if theirs || self.state.rules_revision < 6 {
            return false;
        }
        let Some(res) = self
            .resolution
            .take_if(|res| resolve::departed::asked_by_the_board(res, &self.pending))
        else {
            return false;
        };
        self.decline_for_the_departed(res);
        true
    }

    fn refresh_damage_question(&mut self) -> bool {
        if let Some(mut work) = self.combat_damage.take() {
            self.awaiting_answer = false;
            if let Some(pending) = work.refresh(&mut self.state) {
                self.combat_damage = Some(work);
                self.pending = pending;
                self.awaiting_answer = true;
            } else {
                self.finish_combat_damage(&work);
                self.run_until_choice();
            }
            return true;
        }
        if self
            .resolution
            .as_ref()
            .is_some_and(|res| matches!(res.awaiting, Some(AwaitingOp::Damage(_))))
        {
            let mut res = self.resolution.take().expect("damage resolution");
            let flow = resolve::refresh_damage(&mut self.state, &mut res);
            self.go_on_with(res, flow);
            return true;
        }
        false
    }

    /// Leaving while the round or the step machine is asking. The machine
    /// runs after it: the game may be over, and the board the leaver's
    /// objects left behind is owed its state-based actions before anybody is
    /// asked anything (CR 117.5).
    fn concede_to_the_machine(&mut self, player: PlayerId) {
        // A priority the leaver held passes to the next player still in the
        // game, which the round does on its own (CR 800.4a). One held by
        // anybody else stays with them (#275): it is asked again, with what
        // is legal now. A pass the leaver had already made is no longer one
        // of the passes in succession the round waits for, because it is
        // not a pass by a player still in the game (CR 117.4).
        if let Pending::Priority { player: holder, .. } = self.pending
            && holder != player
        {
            if self.passed_before(player, holder) {
                self.passes -= 1;
            }
            self.regrant_priority = Some(holder);
        }
        sba::eliminate_player(&mut self.state, player, LossReason::Conceded);
        self.awaiting_answer = false;
        self.run_until_choice();
    }

    /// Takes out of the question on the table every object that has left
    /// the game, every object in `exiled` and every player who has left.
    /// Returns `false` when a target choice is left with fewer options than
    /// it must name.
    ///
    /// `exiled` is what the leaver controlled and did not own, which went to
    /// exile as they left (CR 800.4a). It keeps its handle there, so the arena
    /// alone would still offer it; it is a new object (CR 400.7).
    ///
    /// A choice of cards keeps what is left and asks for no more than that:
    /// a player can't choose what is impossible (CR 608.2d).
    pub(super) fn forget_the_departed(&mut self, exiled: &[ObjectId]) -> bool {
        // Nothing asked names an object, and a trigger does not depend on its
        // source (CR 113.7a): the asker's triggers stand and so does the order.
        if matches!(self.pending_plan, Some(PlanKind::TriggerOrder)) {
            return true;
        }
        if let Pending::ChooseDamageSource { player, .. } = self.pending {
            let filter = match self.resolution.as_ref().and_then(|r| r.awaiting.as_ref()) {
                Some(
                    AwaitingOp::ShieldFromChosenSource { sources, .. }
                    | AwaitingOp::ShieldFromChosenSourceWithLifeCondition { sources, .. }
                    | AwaitingOp::RedirectNextToChosenSource { sources, .. }
                    | AwaitingOp::ShieldNextWithThenFromChosenSource { sources, .. },
                ) => *sources,
                _ => &baylee_cards_dsl::Filter::Any,
            };
            let res_ref = self.resolution.as_ref().expect("source resolution");
            let context = res_ref.rule_context();
            let chosen_color = res_ref.source_chosen_color(&self.state);
            let chosen_subtype = res_ref.source_chosen_subtype(&self.state);
            let options = crate::prevention::source_options_with_choices(
                &mut self.state,
                filter,
                player,
                context,
                chosen_color,
                chosen_subtype,
            );
            if options.is_empty() {
                let mut res = self.resolution.take().expect("source resolution");
                let flow = resolve::resume_source(&mut self.state, &mut res, None);
                self.go_on_with(res, flow);
            } else {
                self.pending = Pending::ChooseDamageSource {
                    player,
                    options,
                    choice: self.state.next_source_choice(),
                };
            }
            return true;
        }
        let state = &self.state;
        let here = |id: &ObjectId| state.object(*id).is_some() && !exiled.contains(id);
        let playing = |p: &PlayerId| !state.players[usize::from(p.get())].has_lost();
        if let Some(total) = &mut self.target_total {
            total.retain(here);
        }
        if let Some(PlanKind::DrawOffer { remaining, .. }) = &mut self.pending_plan {
            remaining.retain(playing);
        }
        match &mut self.pending {
            Pending::ChooseTargets {
                options,
                player_options,
                ..
            } => {
                options.retain(here);
                player_options.retain(playing);
            }
            Pending::ChooseCards { options, .. } | Pending::LegendChoice { options, .. } => {
                options.retain(here);
            }
            Pending::ChoosePlayer { options, .. } => options.retain(playing),
            Pending::ChoosePile { piles, .. } => {
                // A face-down card is named by no object. One leaves with
                // its owner, and with them the effect that separated it.
                for pile in piles {
                    pile.retain(|id| id.is_face_down_in_pile() || here(id));
                }
            }
            Pending::Arrange { cards, .. } => cards.retain(here),
            _ => {}
        }
        // What is left is asked for no more than it can give: the one clamp
        // every question is held to (`Pending::fit_to_options`). Only a
        // target choice left short is this function's caller's to settle.
        self.pending.fit_to_options() || !matches!(self.pending, Pending::ChooseTargets { .. })
    }

    /// Conceding can take a borrowed creature away or end the effect
    /// that made it share a type with another creature.
    fn tap_pair_lost_a_creature(&mut self, player: PlayerId) -> bool {
        let Some(PlanKind::PayActivationCost {
            source,
            chosen,
            remaining: Some(n),
            ..
        }) = &self.pending_plan
        else {
            return false;
        };
        let Pending::ChooseCards {
            options,
            prompt: crate::choice::ChoicePrompt::CostTap,
            max: 1,
            ..
        } = &mut self.pending
        else {
            return false;
        };
        // COMPAT(rules_revision 9): earlier tap costs had no second
        // question restricted by the first creature's types.
        if self.state.rules_revision < 9
            || chosen.len() + usize::try_from(*n).unwrap_or_default() != 2
        {
            return false;
        }
        let still_here = |id| {
            self.state
                .object(id)
                .is_some_and(|o| o.controller == player && o.zone == crate::zone::Zone::Battlefield)
        };
        if !still_here(*source) || chosen.iter().any(|id| !still_here(*id)) {
            return true;
        }
        options.retain(|id| still_here(*id));
        super::cost_wizard::retain_partners(&self.state, options, chosen.first().copied());
        options.is_empty()
    }

    /// A discard whose price is the spell's mana value cannot pay
    /// for an activation whose sole target went with its owner.
    fn discard_lost_its_spell(&self) -> bool {
        // COMPAT(rules_revision 9): the discard used to stand on its own.
        self.state.rules_revision >= 9
            && self.activation_x.is_some()
            && matches!(
                self.pending,
                Pending::ChooseCards {
                    prompt: crate::choice::ChoicePrompt::CostDiscard,
                    ..
                }
            )
            && matches!(&self.pending_plan, Some(PlanKind::PayActivationCost { targets, .. })
                if matches!(targets.as_slice(), [spell] if self.state.object(*spell).is_none()))
    }

    /// A target choice that has lost the options it needed.
    fn cannot_comply(&mut self) {
        // A spell being cast: the casting is illegal, and the game returns
        // to the moment before it was proposed (CR 601.2). The wizard's own
        // failure path does exactly that when its target stage finds too
        // few, and gives the caster the priority they held.
        if self.cast_wizard.is_some() {
            self.continue_cast_wizard();
            return;
        }
        match self.pending_plan.take() {
            // An activation, likewise (CR 602.2b). Its targets come before
            // its costs, so nothing has been paid.
            Some(
                PlanKind::ActivateAbility { .. }
                | PlanKind::ActivateAbilitySecondTargets { .. }
                | PlanKind::ActivateAbilityThirdTargets { .. },
            ) => {
                let activator = self.pending.asked().expect("a target choice asks somebody");
                self.pending = Pending::Priority {
                    player: activator,
                    legal: Box::new(self.compute_legal(activator)),
                };
            }
            // A triggered ability with no legal choice is removed from the
            // stack (CR 603.3d). A queued one is still the queue's front, and
            // the machine asks for its targets again and removes it itself; a
            // synthetic one is carried by its plan, already off the queue, and
            // goes with the plan.
            Some(PlanKind::Trigger { .. } | PlanKind::SyntheticTriggerTarget { .. }) => {
                self.awaiting_answer = false;
                self.run_until_choice();
            }
            // A resolution's own target question (new targets for a spell,
            // CR 115.7) asks for what is left, as a choice of cards does.
            other => {
                self.pending_plan = other;
                if let Pending::ChooseTargets {
                    options,
                    player_options,
                    min,
                    ..
                } = &mut self.pending
                {
                    let n = options.len() + player_options.len();
                    *min = u32::try_from(n).unwrap_or(u32::MAX).min(*min);
                }
            }
        }
    }

    /// The leaver was asked about their commander, which another player's
    /// cost would return to their hand (CR 903.9b): the activation, cast or
    /// attack is that other player's and goes on. The commander left with
    /// its owner (CR 800.4a), so the payment asks nothing more about it and
    /// finds out for itself whether its cost can still be paid. Returns
    /// whether that was the question.
    fn go_on_past_a_departed_commanders_owner(&mut self, player: PlayerId) -> bool {
        if !matches!(
            self.pending,
            Pending::YesNo {
                prompt: crate::choice::YesNoPrompt::CommanderReplace { .. },
                ..
            }
        ) {
            return false;
        }
        if self.attack_waits_on_another_player(player) {
            self.awaiting_answer = false;
            self.refresh_attack_sacrifice();
            return true;
        }
        if let Some(PlanKind::ActivationCommander { activator, .. }) = &self.pending_plan
            && *activator != player
        {
            let Some(PlanKind::ActivationCommander {
                activator,
                source,
                ability_index,
                targets,
                target_players,
                locked_price,
                ..
            }) = self.pending_plan.take()
            else {
                unreachable!()
            };
            self.awaiting_answer = false;
            self.activation_target_players = target_players;
            if self
                .start_activation_with_price(
                    activator,
                    source,
                    ability_index,
                    targets,
                    locked_price,
                )
                .is_err()
            {
                self.reverse_activation(activator);
            }
            self.run_until_choice();
            return true;
        }
        if let Some(wizard) = self.cast_wizard.as_mut()
            && wizard.stage == super::cast_wizard::WizardStage::CommanderCost
            && wizard.player != player
        {
            wizard.stage = super::cast_wizard::WizardStage::Done;
            self.awaiting_answer = false;
            self.continue_cast_wizard();
            self.run_until_choice();
            return true;
        }
        false
    }

    /// The leaver was the one being asked.
    fn drop_the_leavers_question(&mut self, player: PlayerId) {
        if self.go_on_past_a_departed_commanders_owner(player) {
            return;
        }
        // Nothing was declared or paid. Nobody declares in the leaver's place
        // (CR 800.4j), so the step simply goes on without this continuation.
        if self.attack_sacrifice.take().is_some() {
            self.awaiting_answer = false;
            self.run_until_choice();
            return;
        }
        // A draw needs the agreement of the players in the game (CR 104.4i),
        // and they are no longer one of them: the offer goes on to the next.
        if let Some(PlanKind::DrawOffer { remaining, .. }) = &mut self.pending_plan {
            let state = &self.state;
            remaining.retain(|p| !state.players[usize::from(p.get())].has_lost());
            self.awaiting_answer = false;
            let _ = self.apply_inner(player, PlayerAction::YesNo(true));
            self.run_until_choice();
            return;
        }
        // Their own spell being cast, or their activation or trigger waiting
        // on an answer, has not reached the stack, and goes with them. A
        // trigger waiting on its mode or its targets is the queue's front,
        // and is never put on the stack (CR 800.4d); a synthetic one is
        // carried by the plan itself.
        self.target_total = None;
        let plan = self.pending_plan.take();
        if let Some(PlanKind::Trigger { .. } | PlanKind::ModalTrigger { .. }) = plan {
            self.trigger_queue.pop_front();
        }
        let their_own = plan.is_some() | self.cast_wizard.take().is_some();
        // A payment window asks only its payer, and they pay nothing
        // (CR 800.4f). A colour one of their mana abilities was asking in
        // the meantime goes with them (#167 put it in the resolution slot).
        if let Some(window) = self.mana_window.take() {
            self.resolution = None;
            let res = match window.suspended {
                super::PaymentContinuation::Tax(res) => res,
                // Nothing was declared yet: the step goes on without them,
                // and nobody declares in their place (CR 800.4j).
                super::PaymentContinuation::AttackTax { .. }
                | super::PaymentContinuation::BlockTax { .. } => {
                    self.awaiting_answer = false;
                    self.run_until_choice();
                    return;
                }
                super::PaymentContinuation::LandMana(mut work) => {
                    work.resolution.awaiting = None;
                    work.resolution.pc += 1;
                    let flow = resolve::run(&mut self.state, &mut work.resolution);
                    self.go_on_with(work.resolution, flow);
                    return;
                }
                _ => {
                    self.awaiting_answer = false;
                    self.finish_nested_cast();
                    self.run_until_choice();
                    return;
                }
            };
            let mut res = *res;
            let flow = resolve::resume_tax_choice(&mut self.state, &mut res, false);
            self.go_on_with(res, flow);
            return;
        }
        // A search they were making for another player (Opposition Agent)
        // is that player's own again: the effect that gave them control of
        // the searcher has ended (CR 800.4a), and a player nobody controls
        // makes their own choices (CR 724.5). Same cards, same limits, and
        // the finds go where the search sends them.
        if !their_own
            && let Some(res) = &mut self.resolution
            && let Some(operation) = res.awaiting.as_mut().map(AwaitingOp::search_operation_mut)
            && let AwaitingOp::SearchTakeover {
                inspected,
                agent,
                finds,
                reveal,
                library,
                split,
            } = operation
            && *agent == player
            && !self.state.has_left(*library)
            && let Pending::ChooseCards { player: asked, .. } = &mut self.pending
        {
            let receiver = *library;
            *operation = AwaitingOp::SearchLibrary {
                inspected: inspected.clone(),
                finds,
                reveal: *reveal,
                library: *library,
                receiver,
                split: *split,
            };
            *asked = receiver;
            return;
        }
        // A resolution goes on without them, their own included: a spell
        // that leaves the stack once it has started to resolve still
        // resolves fully (CR 608.2m), and what it does to a player who has
        // left reads their last known information (CR 800.4i). What it
        // asked of them is neither chosen nor paid (CR 800.4f).
        if !their_own && let Some(res) = self.resolution.take() {
            self.decline_for_the_departed(res);
            return;
        }
        self.awaiting_answer = false;
        if their_own {
            self.finish_nested_cast();
        }
        self.run_until_choice();
    }

    /// Resumes `res` past the question its departed chooser was asked, as
    /// if they had chosen nothing and paid nothing.
    ///
    /// Everything they owned has left the game, so a choice among their
    /// cards or permanents has nothing left to name, and the chains that ask
    /// player after player skip one with nothing to pick. An optional
    /// clause is not taken, and cards looked at stay where they are. A
    /// question with no empty answer (a colour, a number, a player) ends the
    /// resolution there: nobody else can make it for them.
    /// `resolve::departed` says which question is which, for every one.
    fn decline_for_the_departed(&mut self, mut res: Resolution) {
        // What the leaver took along no longer says anything.
        // COMPAT(rules_revision 6): below it the next question still named it.
        if self.state.rules_revision >= 6
            && resolve::departed::asked_by_the_board(&res, &self.pending)
        {
            self.sync_static_effects();
        }
        let flow = resolve::departed::go_on_without(&mut self.state, &mut res, &self.pending);
        self.go_on_with(res, flow);
    }

    /// Where a resumed resolution goes next: its next question, or the end.
    fn go_on_with(&mut self, mut res: Resolution, mut flow: Flow) {
        self.awaiting_answer = false;
        // Nor does a later question of a chain wait for somebody who has left.
        // Each one skipped is an instruction or an object further, so the
        // bound is only there for a chain that would ask the same for ever.
        let skipped = if self.state.rules_revision >= 7 {
            QUESTIONS_SKIPPED
        } else {
            QUESTIONS_SKIPPED_BEFORE
        };
        for _ in 0..skipped {
            let Flow::Wait(question) = &flow else { break };
            if !question.asked().is_some_and(|p| self.state.has_left(p)) {
                break;
            }
            flow = resolve::departed::go_on_without(&mut self.state, &mut res, question);
        }
        if let Flow::Wait(question) = &flow
            && question.asked().is_some_and(|p| self.state.has_left(p))
        {
            debug_assert!(
                self.state.rules_revision < 7,
                "a resolution waits for a player who left"
            );
            flow = Flow::Complete;
        }
        match flow {
            Flow::Enter => {
                self.resolution = Some(res);
                self.awaiting_answer = false;
            }
            Flow::Wait(pending) => {
                self.resolution = Some(res);
                self.pending = pending;
                self.awaiting_answer = true;
            }
            Flow::Complete => self.finish_resolution(&res),
        }
        self.run_until_choice();
    }
}
