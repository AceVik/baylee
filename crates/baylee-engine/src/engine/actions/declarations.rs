//! Declaring attackers and blockers: the attack tax and its payment window, the blocks made, and what a declaration records (CR 508.1, 509.1).

use super::super::attack_sacrifice::{
    AttackCostKind, AttackSacrificeCost, AttackSacrificePayment, BlockTapCost, BlockTapWork,
    block_tap_options, block_tap_payable,
};
use super::super::combat_costs::CombatTaxes;
use super::{
    AttackerInfo, CardLookup, Cause, CombatDeclared, Engine, EngineError, GameEvent, ObjectId,
    ObjectKind, PlayerId, combat,
};

/// What a legal declaration of attackers costs, determined and not yet paid
/// (CR 508.1h).
struct AttackCosts {
    sacrifices: Vec<AttackSacrificeCost>,
    taxes: CombatTaxes,
}

impl<L: CardLookup, D: crate::engine::LoopDetection> Engine<L, D> {
    /// Validate the team declaration and determine all costs before
    /// asking any controller to pay (CR 508.1h).
    pub(crate) fn declare_attackers(
        &mut self,
        player: PlayerId,
        attackers: Vec<(ObjectId, baylee_core::ids::Defender)>,
    ) -> Result<(), EngineError> {
        let reach =
            self.combat_mana_reach(player, combat::AttackRules::new(&self.state).has_mana_tax());
        let costs = self.attack_costs(player, &attackers, reach)?;
        if !costs
            .taxes
            .payers()
            .all(|tax| tax.within_reach(&self.state))
        {
            return Err(EngineError::IllegalAction(
                "cannot pay mana required to declare those attackers",
            ));
        }
        if !costs.sacrifices.is_empty() {
            return self.ask_attack_sacrifices(attackers, costs.sacrifices, costs.taxes);
        }
        self.finish_attack_declaration(attackers, Vec::new(), costs.taxes, true)
    }

    /// What a mana tax the attacking player's pool does not cover may still
    /// be paid with (CR 508.1i): one unit from each source the payment
    /// window would offer, which is what the gate counts. Zero once a window
    /// for this step has closed short (`CombatDeclared::TaxDeclined`).
    pub(in crate::engine) fn attack_mana_reach(&self, player: PlayerId) -> u64 {
        if matches!(self.combat_declared, CombatDeclared::TaxDeclined { .. }) {
            return 0;
        }
        let mut legal = self.compute_legal(player);
        self.narrow_to_mana(&mut legal);
        let mut sources: Vec<ObjectId> = legal
            .mana_abilities
            .iter()
            .copied()
            .chain(legal.abilities.iter().map(|&(source, _)| source))
            .collect();
        if self.state.archenemy().is_some() {
            // A joint declaration and its payment stops are public. Any
            // card in hand might be a Spirit Guide. Only the payer sees
            // which of them can actually make mana in the window.
            sources.extend_from_slice(
                self.state
                    .zones
                    .list(crate::zone::ZoneLocation::Hand(player)),
            );
        }
        sources.sort_unstable();
        sources.dedup();
        u64::try_from(sources.len() + legal.granted_actions.len()).unwrap_or(u64::MAX)
    }

    /// Whether `attackers` is a legal declaration, and what it costs: CR
    /// 508.1a–d and 508.1h. `reach` is the mana a payment window could still
    /// make for its tax (`Self::attack_mana_reach`), and zero as that window
    /// closes, when the pool alone stands behind it.
    #[allow(clippy::too_many_lines)]
    fn attack_costs(
        &self,
        player: PlayerId,
        attackers: &[(ObjectId, baylee_core::ids::Defender)],
        reach: combat::ManaReach,
    ) -> Result<AttackCosts, EngineError> {
        // Checked against the same list the request offered, so a client
        // can never name a defender the engine did not put on the table:
        // an opponent's planeswalker that has since left, a player who has
        // lost, or the attacking player themself.
        let legal = combat::defender_options(&self.state, player);
        // A set and not a list: a declaration can name tens of thousands of
        // tokens, and a `contains` per attacker made it quadratic (33,600
        // attackers cost 190 ms in self-play, r001 game 431).
        let mut seen = std::collections::BTreeSet::new();
        let rules = combat::AttackRules::new(&self.state).with_reach(reach);
        if let Some(max) = rules.max_attackers()
            && attackers.len() > max
        {
            return Err(EngineError::IllegalAction("too many attackers declared"));
        }
        if !rules.within_defender_caps(attackers) {
            return Err(EngineError::IllegalAction(
                "too many creatures attack that player or planeswalker",
            ));
        }
        if attackers.len() > 1
            && attackers
                .iter()
                .any(|(creature, _)| rules.attacks_alone(*creature))
        {
            return Err(EngineError::IllegalAction(
                "that creature can attack only alone",
            ));
        }
        if rules.has_group_restrictions() {
            let group: Vec<ObjectId> = attackers.iter().map(|&(creature, _)| creature).collect();
            if !rules.satisfies_group(&group) {
                return Err(EngineError::IllegalAction(
                    "creature's co-attacker restriction is not met",
                ));
            }
        }
        for (creature, defending) in attackers {
            if !combat::can_attack(&self.state, player, *creature) {
                return Err(EngineError::IllegalAction("creature cannot attack"));
            }
            if !legal.contains(defending) {
                return Err(EngineError::IllegalAction("invalid defender"));
            }
            // CR 508.1c, the restrictions about the pair.
            if !rules.allows(*creature, *defending) {
                return Err(EngineError::IllegalAction(
                    "that creature can't attack that player or planeswalker",
                ));
            }
            if !seen.insert(*creature) {
                return Err(EngineError::IllegalAction("duplicate attacker"));
            }
        }
        // CR 508.1d: the declaration must obey the maximum simultaneously
        // satisfiable number of untaxed attack requirements. Paying an attack
        // cost is never required, and voluntarily paying one on one creature
        // cannot excuse skipping another creature's free requirement.
        let required_score = rules.max_total_requirement_score(player, &legal);
        if required_score > 0 {
            let declared_score: u32 = attackers
                .iter()
                .map(|&(id, defending)| {
                    rules
                        .requirement_score(id, defending)
                        .min(rules.max_free_requirement_score(id, &legal))
                })
                .sum();
            if declared_score < required_score {
                return Err(crate::choice::AnswerFault::MustAttack.into());
            }
        }
        let mut taxes = CombatTaxes::new(player, reach);
        let mut sacrifices = Vec::new();
        // Keep the existing question order within and across cost kinds.
        let payer = |id| {
            self.state
                .object(id)
                .expect("validated attacker")
                .controller
        };
        for &(creature, defending) in attackers {
            let tax = taxes.of_mut(payer(creature));
            tax.life_cost = tax
                .life_cost
                .saturating_add(rules.life_tax(creature, defending));
            if rules.has_mana_tax() {
                tax.mana = tax
                    .mana
                    .with_more_generic(rules.mana_tax_for(creature, defending));
            }
            sacrifices.extend(
                rules
                    .sacrifice_tax(creature)
                    .into_iter()
                    .map(|cost| AttackSacrificeCost::from(cost).for_payer(player, tax.player)),
            );
        }
        if !taxes.can_pay_life(&self.state) {
            return Err(EngineError::IllegalAction(
                "cannot pay life required to declare those attackers",
            ));
        }
        for &(creature, _) in attackers {
            sacrifices.extend(rules.return_tax(creature).into_iter().map(
                |(count, filter, you, source)| {
                    AttackSacrificeCost::return_to_hand(count, filter, you, source)
                        .for_payer(player, payer(creature))
                },
            ));
        }
        for &(creature, _) in attackers {
            sacrifices.extend(rules.tap_tax(creature).into_iter().map(
                |(count, filter, you, source)| {
                    AttackSacrificeCost::tap(count, filter, you, source)
                        .for_payer(player, payer(creature))
                },
            ));
        }
        for &(creature, defending) in attackers {
            sacrifices.extend(
                rules
                    .phyrexian_tax_for(creature, defending)
                    .into_iter()
                    .map(|(color, source)| {
                        AttackSacrificeCost::phyrexian(color, source)
                            .for_payer(player, payer(creature))
                    }),
            );
        }
        sacrifices.retain(|cost| !cost.is_empty_cost());
        // CR 508.1g, CR 702.154a–d: each instance of enlist on a declared
        // attacker offers an independent optional tap cost after mandatory
        // sacrifice costs.
        for &(creature, _) in attackers {
            let enlist_n = self.state.object(creature).map_or(0, |obj| {
                crate::layers::keyword_instances(
                    &self.state,
                    obj,
                    baylee_cards_dsl::KeywordSet::ENLIST,
                )
            });
            for _ in 0..enlist_n {
                sacrifices
                    .push(AttackSacrificeCost::enlist(creature).for_payer(player, payer(creature)));
            }
        }
        // COMPAT(rules_revision 9): formerly the same clause waited for
        // priority and asked on resolution. Only declared attackers pay.
        if self.state.rules_revision >= 9 {
            for &(id, _) in attackers {
                let Some(obj) = self.state.object(id) else {
                    continue;
                };
                for (i, ability) in obj.abilities(&self.lookup).iter().enumerate() {
                    if crate::trigger::attack_exertion(ability).is_some()
                        && let Ok(index) = u32::try_from(i)
                        && !crate::layers::ability_is_lost(&self.state, obj, index)
                    {
                        sacrifices.push(
                            AttackSacrificeCost::exert(id, index, obj.version)
                                .for_payer(player, obj.controller),
                        );
                    }
                }
            }
        }
        Ok(AttackCosts { sacrifices, taxes })
    }

    /// CR 701.43d. Only the clause whose cost was paid creates a reflexive
    /// trigger. Other exertion listeners see the ordinary journal event.
    fn exert_attacker(&mut self, attacker: ObjectId, index: u32) {
        let Some(obj) = self.state.object(attacker) else {
            return;
        };
        let controller = obj.controller;
        let version = obj.version;
        let timestamp = obj.timestamp;
        let list = obj.ability_list(&self.lookup);
        let Ok(i) = usize::try_from(index) else {
            return;
        };
        let Some(tail) = list
            .abilities
            .get(i)
            .and_then(crate::trigger::attack_exertion)
        else {
            return;
        };
        let text = list.base_text(i).then(self.state.text_changes.get(
            baylee_core::ids::DamageSourceRef {
                object: attacker,
                version,
            },
        ));
        if crate::resolve::wave4_combat::exert_permanent(
            &mut self.state,
            attacker,
            controller,
            Cause::Cost,
        ) && let [
            baylee_cards_dsl::Effect::Reflexive {
                effects, target, ..
            },
        ] = tail
        {
            let mut trigger = crate::trigger::PendingTrigger::reflexive(
                attacker, controller, timestamp, text, effects, *target,
            );
            trigger.source_version = Some(version);
            self.trigger_queue.push_back(trigger);
        }
    }

    /// Pays the already determined costs with the permanents their controller
    /// chose, then makes the declaration (CR 508.1h–k).
    #[allow(clippy::too_many_lines)] // CR 508.1h–k cost settlement + attacker registration
    pub(in crate::engine) fn finish_attack_declaration(
        &mut self,
        attackers: Vec<(ObjectId, baylee_core::ids::Defender)>,
        sacrifices: Vec<AttackSacrificePayment>,
        taxes: CombatTaxes,
        window: bool,
    ) -> Result<(), EngineError> {
        let player = taxes.primary.player;
        if !super::super::attack_sacrifice::valid_payments(
            &self.state,
            player,
            &attackers,
            &sacrifices,
        ) {
            return Err(EngineError::IllegalAction(
                "chosen permanents no longer pay the attack sacrifice cost",
            ));
        }
        if !taxes.can_pay_life(&self.state) {
            return Err(EngineError::IllegalAction(
                "cannot pay life required to declare those attackers",
            ));
        }
        let unpaid = taxes
            .payers()
            .find(|t| !t.covered(&self.state))
            .map(|t| t.player);
        if let Some(payer) = unpaid {
            if !window || !taxes.payers().all(|t| t.within_reach(&self.state)) {
                return Err(EngineError::IllegalAction(
                    "cannot pay mana required to declare those attackers",
                ));
            }
            self.open_combat_window(
                payer,
                super::PaymentContinuation::AttackTax {
                    attackers,
                    sacrifices,
                    taxes: Box::new(taxes),
                    opened: self.combat_window_start(player),
                },
            );
            return Ok(());
        }
        self.pay_combat_taxes(&taxes);
        // Lock in all payments before doing anything irreversible. Exert
        // before a sacrifice or return cost can remove the same attacker.
        for payment in &sacrifices {
            if let AttackCostKind::Exert { index, .. } = payment.cost.kind {
                self.exert_attacker(payment.cost.source, index);
            }
        }
        let mut enlists = Vec::new();
        for payment in sacrifices {
            let payer = payment.cost.payer(player);
            match payment.cost.kind {
                AttackCostKind::Sacrifice { .. } => {
                    for sac_id in payment.objects {
                        if let Some(obj) = self.state.object_mut(sac_id) {
                            obj.kind = ObjectKind::Card;
                        }
                        let _ = self.state.sacrifice_object(sac_id, Cause::TurnBased);
                    }
                }
                AttackCostKind::ReturnToHand { .. } => {
                    for ret_id in payment.objects {
                        if let Some(owner) = self
                            .state
                            .object(ret_id)
                            .filter(|o| o.zone == crate::zone::Zone::Battlefield)
                            .map(|o| o.owner)
                        {
                            let _ = self.state.move_object(
                                ret_id,
                                crate::zone::ZoneLocation::Hand(owner),
                                crate::zone::ZonePosition::Top,
                                Cause::Cost,
                            );
                        }
                    }
                }
                AttackCostKind::Tap { .. } => {
                    for tap_id in payment.objects {
                        if self.state.object(tap_id).is_some_and(|o| {
                            o.zone == crate::zone::Zone::Battlefield && o.controller == payer
                        }) {
                            self.state.set_tapped(tap_id, true);
                            self.state.record_tap_event(tap_id, true, Cause::Cost);
                        }
                    }
                }
                AttackCostKind::Enlist => {
                    for enlisted in payment.objects {
                        enlists.push((payment.cost.source, enlisted, payer));
                    }
                }
                AttackCostKind::Phyrexian { .. } | AttackCostKind::Exert { .. } => {}
            }
        }
        // CR 508.1k: only a creature its cost left under this player's control
        // becomes an attacker. A green land creature may pay with itself.
        let attackers: Vec<_> = attackers
            .into_iter()
            .filter(|(creature, _)| {
                self.state.object(*creature).is_some_and(|object| {
                    object.zone == crate::zone::Zone::Battlefield
                        && self.state.turn_member(object.controller, player)
                })
            })
            .collect();
        // CR 508.1j, CR 702.154c: pay chosen enlist tap costs and emit one
        // CreatureEnlisted event per paid enlist instance.
        for (attacker, enlisted, player) in enlists {
            if attackers.iter().any(|&(c, _)| c == attacker)
                && self.state.object(enlisted).is_some_and(|o| {
                    o.zone == crate::zone::Zone::Battlefield && o.controller == player
                })
            {
                self.state.set_tapped(enlisted, true);
                self.state.record_tap_event(enlisted, true, Cause::Cost);
                self.state.journal.record(GameEvent::CreatureEnlisted {
                    attacker,
                    enlisted,
                    player,
                });
            }
        }
        for &(creature, defending) in &attackers {
            if combat::attack_taps(&self.state, creature) {
                self.state.set_tapped(creature, true);
                self.state
                    .record_tap_event(creature, true, Cause::TurnBased);
            }
            self.state.journal.record(GameEvent::BecameAttacker {
                object: creature,
                defending,
            });
            // "If it attacked this turn" (CR 508.1): this declaration is the
            // one way a creature attacks, so it is the one writer.
            if let Some((version, player)) = self
                .state
                .object(creature)
                .map(|o| (o.version, o.controller))
            {
                self.state
                    .per_turn
                    .attacked
                    .push((creature, version, player));
                if let baylee_core::ids::Defender::Player(attacked_seat) = defending {
                    if !self
                        .state
                        .per_turn
                        .attacked_players
                        .items
                        .contains(&(player, attacked_seat))
                    {
                        self.state
                            .per_turn
                            .attacked_players
                            .items
                            .push((player, attacked_seat));
                    }
                    let declared_entry = (
                        baylee_core::ids::DamageSourceRef {
                            object: creature,
                            version,
                        },
                        attacked_seat,
                    );
                    if !self
                        .state
                        .combat
                        .declared_against_players
                        .contains(&declared_entry)
                    {
                        self.state
                            .combat
                            .declared_against_players
                            .push(declared_entry);
                    }
                }
                if let baylee_core::ids::Defender::Player(defender) = defending
                    && (self.state.per_turn.opponents_attacked.tracked
                        || self.state.last_turn_attacked_players.tracked)
                {
                    let rec = crate::state::per_turn::OpponentAttackedRecord {
                        attacker: player,
                        defender,
                    };
                    if !self.state.per_turn.opponents_attacked.items.contains(&rec) {
                        self.state.per_turn.opponents_attacked.items.push(rec);
                    }
                }
                self.state.combat.participants.push((creature, version));
                crate::combat::remember_attack(&mut self.state, creature, defending);
            }
        }
        self.state
            .combat
            .declare_attackers(
                attackers
                    .into_iter()
                    .map(|(creature, defending)| AttackerInfo {
                        creature,
                        defending,
                        blocked: false,
                        band: None,
                    }),
            );
        // `Filter::Attacking` is read by the layer system (Orcish Oriflamme's
        // "attacking creatures you control get +1/+0"), and which permanents
        // match it just changed without the effect table moving — the same
        // shape as a tap, and the same door.
        self.state.board_state_changed();
        self.combat_declared = CombatDeclared::Attackers;
        self.passes = 0;
        self.priority_holder = None;
        // The bands, which the declaration announces (CR 508.1e): asked
        // here, before the machine runs, so they stand before anything
        // triggers on the attack. The machine is also what refreshes the
        // projection, so it is refreshed first: the attack's taps
        // (CR 508.1f) already took Giant Tortoise's untapped-only +0/+3, and
        // the band question showed it at 1/4 (CR 611.3a).
        self.state.refresh_characteristics();
        self.state.record_attack_power();
        self.ask_band(player, None);
        Ok(())
    }

    /// Pays an attack or block tax from `player`'s pool (CR 508.1j, 509.1f),
    /// colorless mana first where the game says so
    /// ([`crate::casting::colorless_first`]). Atomic: an unpaid tax leaves
    /// the pool as it was.
    fn pay_tax(&mut self, player: PlayerId, tax: &baylee_core::mana::ManaCost) -> bool {
        let pool = &self.state.players[usize::from(player.get())].mana_pool;
        let prefer = crate::casting::colorless_first(
            &self.state,
            pool,
            baylee_core::mana::ManaSpending::EXACT,
            [0; 6],
        );
        let Some(paid) = crate::mana_pay::payment_preferring(pool, tax, false, prefer) else {
            return false;
        };
        self.state.players[usize::from(player.get())].mana_pool = paid;
        true
    }

    fn pay_combat_taxes(&mut self, taxes: &CombatTaxes) {
        for tax in taxes.payers() {
            if tax.life_cost > 0 {
                self.state
                    .change_life(tax.player, -tax.life_cost, Cause::TurnBased);
            }
            if !tax.mana.is_empty() {
                let paid = self.pay_tax(tax.player, &tax.mana);
                debug_assert!(paid, "mana tax was validated");
            }
        }
    }

    /// Recheck the attack after mana abilities, but pay the locked costs.
    pub(in crate::engine) fn settle_attack_tax(
        &mut self,
        attackers: Vec<(ObjectId, baylee_core::ids::Defender)>,
        sacrifices: Vec<AttackSacrificePayment>,
        taxes: CombatTaxes,
        opened: &super::WindowStart,
    ) -> bool {
        self.awaiting_answer = false;
        let player = taxes.primary.player;
        let reach = self.combat_mana_reach(player, false);
        if self.attack_costs(player, &attackers, reach).is_ok()
            && self
                .finish_attack_declaration(attackers, sacrifices, taxes, false)
                .is_ok()
        {
            return true;
        }
        self.give_back_window(player, opened);
        self.combat_declared = CombatDeclared::TaxDeclined { after: None };
        false
    }

    pub(crate) fn declare_blockers(
        &mut self,
        defending: PlayerId,
        blockers: &[(ObjectId, ObjectId)],
    ) -> Result<(), EngineError> {
        self.declare_blockers_paying(defending, blockers, true)
    }

    /// Validate the complete block and collect its required tap costs.
    #[allow(clippy::too_many_lines)]
    fn validate_blocks(
        &self,
        rules: &combat::BlockRules<'_>,
        defending: PlayerId,
        blockers: &[(ObjectId, ObjectId)],
        window: bool,
    ) -> Result<Vec<BlockTapCost>, EngineError> {
        // Sets for the reason `declare_attackers` keeps one.
        let mut seen = std::collections::BTreeSet::new();
        let mut blocks = std::collections::BTreeMap::<ObjectId, usize>::new();
        for (blocker, attacker) in blockers {
            if !self.state.combat.is_attacking(*attacker) {
                return Err(EngineError::IllegalAction("no such attacker"));
            }
            if !rules.can_declare(defending, *blocker, *attacker) {
                return Err(EngineError::IllegalAction("creature cannot block"));
            }
            if !seen.insert((*blocker, *attacker)) {
                return Err(EngineError::IllegalAction("duplicate block"));
            }
            // CR 509.1a: one attacker for each blocker, unless an effect
            // lets it block more.
            let count = blocks.entry(*blocker).or_default();
            *count += 1;
            if rules.capacity(*blocker).is_some_and(|most| *count > most) {
                return Err(EngineError::IllegalAction(
                    "creature cannot block that many attackers",
                ));
            }
        }
        if rules.max_blockers().is_some() || rules.has_group_restrictions() {
            let mut distinct_blockers: std::collections::BTreeSet<ObjectId> = self
                .state
                .combat
                .blockers
                .iter()
                .map(|b| b.blocker)
                .collect();
            distinct_blockers.extend(blocks.keys().copied());
            if rules
                .max_blockers()
                .is_some_and(|max| distinct_blockers.len() > max)
            {
                return Err(EngineError::IllegalAction("too many blockers declared"));
            }
            if rules.has_group_restrictions()
                && !rules
                    .satisfies_blocker_group(&distinct_blockers.into_iter().collect::<Vec<_>>())
            {
                return Err(EngineError::IllegalAction(
                    "creature's co-blocker restriction is not met",
                ));
            }
        }
        // The counts the declaration is held to as a whole (CR 509.1b),
        // menace's two or more (CR 702.111b) among them. `apply` refused a
        // declaration short of one already, because the question states
        // them (`Pending::ChooseBlockers::bounds`, from the same
        // `combat::block_bound`); this is the rule where the declaration is
        // made, for a caller that did not come through `apply`.
        //
        // Zero is legal and one is not: "can't be blocked except by two or
        // more creatures" says nothing about a creature nobody blocks.
        for attacker in self.state.combat.attackers() {
            if let Some(bound) = combat::block_bound(&self.state, attacker.creature) {
                let count = blockers
                    .iter()
                    .filter(|(_, a)| *a == attacker.creature)
                    .count();
                let count = u32::try_from(count).unwrap_or(u32::MAX);
                if count > 0 && count < bound.min_blockers {
                    return Err(crate::choice::AnswerFault::TooFewBlockers.into());
                }
                if count > bound.max_blockers {
                    return Err(crate::choice::AnswerFault::TooManyBlockers.into());
                }
            }
        }
        // CR 509.1c: as many requirements obeyed as the most a declaration
        // could obey without breaking a restriction. `BlockRules` says how
        // the most is found, and where it is only a good declaration's. A
        // blocker that costs mana counts on neither side, since nobody has
        // to pay to obey (`BlockRules::demands`); the options still offer it.
        if rules.has_requirements() {
            let mana_reach = self.combat_mana_reach(defending, window && rules.has_mana_tax());
            let options = combat::block_options_with_reach(&self.state, defending, mana_reach);
            let most = rules.obeyed(&rules.obeying(&options));
            if rules.obeyed(blockers) < most {
                return Err(crate::choice::AnswerFault::MustBlock.into());
            }
        }
        let mut tap_costs = Vec::new();
        for &blocker in blocks.keys() {
            let payer = self
                .state
                .object(blocker)
                .expect("validated blocker")
                .controller;
            for (count, filter, you, source) in rules.tap_tax(blocker) {
                if count > 0 {
                    tap_costs.push(BlockTapCost {
                        count,
                        filter,
                        you,
                        source,
                        payer,
                    });
                }
            }
        }
        Ok(tap_costs)
    }

    /// The block declaration, with a payment window only on the outer call.
    fn declare_blockers_paying(
        &mut self,
        defending: PlayerId,
        blockers: &[(ObjectId, ObjectId)],
        window: bool,
    ) -> Result<(), EngineError> {
        let rules = combat::BlockRules::new(&self.state);
        let tap_costs = self.validate_blocks(&rules, defending, blockers, window)?;
        let taxes = self.block_taxes(&rules, defending, blockers, window);
        drop(rules);
        if !tap_costs.is_empty() {
            if !block_tap_payable(
                &self.state,
                blockers,
                &tap_costs,
                &std::collections::BTreeSet::new(),
            ) {
                return Err(EngineError::IllegalAction(
                    "cannot pay tap cost required to declare those blockers",
                ));
            }
            if !taxes.payers().all(|t| t.within_reach(&self.state)) {
                return Err(EngineError::IllegalAction(
                    "cannot pay mana required to declare those blockers",
                ));
            }
            return self.advance_block_taps(BlockTapWork {
                defending,
                blockers: blockers.to_vec(),
                remaining: tap_costs.into(),
                tapped: Vec::new(),
                reserved: std::collections::BTreeSet::new(),
                window,
            });
        }
        self.finish_block_declaration(defending, blockers, &[], taxes, window)
    }

    fn block_taxes(
        &self,
        rules: &combat::BlockRules<'_>,
        defending: PlayerId,
        blockers: &[(ObjectId, ObjectId)],
        window: bool,
    ) -> CombatTaxes {
        let reach = self.combat_mana_reach(
            defending,
            window && rules.has_mana_tax() && !blockers.is_empty(),
        );
        let mut taxes = CombatTaxes::new(defending, reach);
        if !rules.has_mana_tax() {
            return taxes;
        }
        for &(blocker, attacker) in blockers {
            if let Some(obj) = self.state.object(blocker) {
                let tax = taxes.of_mut(obj.controller);
                tax.mana = tax
                    .mana
                    .with_more_generic(rules.mana_tax(blocker, attacker));
            }
        }
        taxes
    }

    fn advance_block_taps(&mut self, work: BlockTapWork) -> Result<(), EngineError> {
        if work.remaining.is_empty() {
            let rules = combat::BlockRules::new(&self.state);
            let taxes = self.block_taxes(&rules, work.defending, &work.blockers, work.window);
            drop(rules);
            return self.finish_block_declaration(
                work.defending,
                &work.blockers,
                &work.tapped,
                taxes,
                work.window,
            );
        }
        let &BlockTapCost {
            count,
            filter,
            you,
            source,
            payer,
        } = work.remaining.front().expect("block tap cost");
        let mut owed: Vec<_> = work.remaining.iter().copied().collect();
        owed[0].count -= 1;
        let legal: Vec<ObjectId> = block_tap_options(
            &self.state,
            payer,
            &work.blockers,
            filter,
            you,
            source,
            &work.reserved,
        )
        .into_iter()
        .filter(|id| {
            let mut reserved = work.reserved.clone();
            reserved.insert(*id);
            block_tap_payable(&self.state, &work.blockers, &owed, &reserved)
        })
        .collect();
        self.pending_plan = Some(super::PlanKind::BlockTapCost(Box::new(work)));
        self.pending = crate::choice::Pending::ChooseCards {
            player: payer,
            options: legal,
            min: count,
            max: count,
            prompt: crate::choice::ChoicePrompt::CostTap,
            total: None,
        };
        self.awaiting_answer = true;
        Ok(())
    }

    pub(in crate::engine) fn answer_block_tap(
        &mut self,
        mut work: BlockTapWork,
        objects: Vec<ObjectId>,
    ) -> Result<(), EngineError> {
        let Some(BlockTapCost {
            count,
            filter,
            you,
            source,
            payer,
        }) = work.remaining.pop_front()
        else {
            return Err(EngineError::IllegalAction("no block tap cost waiting"));
        };
        let legal = block_tap_options(
            &self.state,
            payer,
            &work.blockers,
            filter,
            you,
            source,
            &work.reserved,
        );
        let mut picked = std::collections::BTreeSet::new();
        if objects.len() != usize::from(count)
            || objects
                .iter()
                .any(|&id| !legal.contains(&id) || !picked.insert(id))
        {
            return Err(EngineError::IllegalAction(
                "those permanents cannot pay this block tap cost",
            ));
        }
        work.reserved.extend(objects.iter().copied());
        let rem: Vec<_> = work.remaining.iter().copied().collect();
        if !block_tap_payable(&self.state, &work.blockers, &rem, &work.reserved) {
            return Err(EngineError::IllegalAction(
                "those permanents would leave another block tap cost unpayable",
            ));
        }
        work.tapped.extend(objects);
        self.advance_block_taps(work)
    }

    fn finish_block_declaration(
        &mut self,
        defending: PlayerId,
        blockers: &[(ObjectId, ObjectId)],
        tapped: &[ObjectId],
        taxes: CombatTaxes,
        window: bool,
    ) -> Result<(), EngineError> {
        for &id in tapped {
            if blockers.iter().any(|&(b, _)| b == id)
                || !self.state.object(id).is_some_and(|o| {
                    o.zone == crate::zone::Zone::Battlefield
                        && self.state.turn_member(o.controller, defending)
                        && !o.status.contains(crate::object::Status::TAPPED)
                })
            {
                return Err(EngineError::IllegalAction(
                    "chosen permanents no longer pay the block tap cost",
                ));
            }
        }
        let unpaid = taxes
            .payers()
            .find(|t| !t.covered(&self.state))
            .map(|t| t.player);
        if let Some(payer) = unpaid {
            if !window || !taxes.payers().all(|t| t.within_reach(&self.state)) {
                return Err(EngineError::IllegalAction(
                    "cannot pay mana required to declare those blockers",
                ));
            }
            self.open_combat_window(
                payer,
                super::PaymentContinuation::BlockTax {
                    defending,
                    blockers: blockers.to_vec(),
                    tapped: tapped.to_vec(),
                    taxes: Box::new(taxes),
                    opened: self.combat_window_start(defending),
                },
            );
            return Ok(());
        }
        self.pay_combat_taxes(&taxes);
        for &tap_id in tapped {
            self.state.set_tapped(tap_id, true);
            self.state.record_tap_event(tap_id, true, Cause::Cost);
        }
        self.make_blocks(defending, blockers);
        Ok(())
    }

    /// Settles a block declaration, or reverses the window without declaring.
    pub(in crate::engine) fn settle_block_tax(
        &mut self,
        defending: PlayerId,
        blockers: &[(ObjectId, ObjectId)],
        tapped: &[ObjectId],
        taxes: &CombatTaxes,
        opened: &super::WindowStart,
    ) -> bool {
        self.awaiting_answer = false;
        let ok = if tapped.is_empty() && !self.state.shared_turns() {
            self.declare_blockers_paying(defending, blockers, false)
                .is_ok()
        } else {
            let rules = combat::BlockRules::new(&self.state);
            let legal = if self.state.shared_turns() {
                self.validate_blocks(&rules, defending, blockers, false)
                    .is_ok()
            } else {
                blockers.iter().all(|&(b, a)| {
                    self.state.combat.is_attacking(a) && rules.can_declare(defending, b, a)
                })
            };
            let locked = if self.state.shared_turns() {
                taxes.clone()
            } else {
                self.block_taxes(&rules, defending, blockers, false)
            };
            drop(rules);
            legal
                && self
                    .finish_block_declaration(defending, blockers, tapped, locked, false)
                    .is_ok()
        };
        if ok {
            return true;
        }
        self.give_back_window(defending, opened);
        // The defending players before this one have declared, and their
        // blocks stand (CR 802.4): it is this one who is asked again.
        let after = match self.combat_declared {
            CombatDeclared::BlockersBy(seat) => Some(seat),
            CombatDeclared::TaxDeclined { after } => after,
            _ => None,
        };
        self.combat_declared = CombatDeclared::TaxDeclined { after };
        false
    }

    /// Makes `defending`'s blocks (CR 509.1h), spreads them through bands
    /// (CR 702.22h), and asks the next defending player or ends the
    /// declarations: the half of declaring blockers after the legality
    /// checks, which Camouflage's piles share (`answer_camouflage`).
    pub(crate) fn make_blocks(&mut self, defending: PlayerId, blockers: &[(ObjectId, ObjectId)]) {
        for &(blocker, attacker) in blockers {
            if let Some(version) = self.state.object(blocker).map(|o| o.version) {
                self.state.combat.participants.push((blocker, version));
            }
            self.state.declare_block(blocker, attacker);
        }
        self.spread_blocks_through_bands(blockers);
        // `Filter::Blocking` and `Filter::Unblocked` just changed for the
        // reason `declare_attackers` gives for `Filter::Attacking`.
        self.state.board_state_changed();
        self.passes = 0;
        self.priority_holder = None;
        // CR 802.4: the next defending player in APNAP order declares all
        // their blocks. Asked here and not by the machine, so no ability
        // that triggered on a block reaches the stack before the last
        // defending player has declared (CR 509.2a: they are put onto the
        // stack "before the active player gets priority").
        if let Some(next) = self.next_defending_player(Some(defending)) {
            self.combat_declared = CombatDeclared::BlockersBy(defending);
            // "A player knows the choices made by the previous players"
            // (CR 101.4b): what the next one may block with, and how many,
            // is read from the board with these blocks on it.
            self.sync_static_effects();
            self.state.refresh_characteristics();
            self.ask_blockers(next);
            return;
        }
        self.blockers_declared();
    }

    /// Every defending player has declared: the declaration is over, and
    /// each attacker nothing blocks is unblocked (CR 509.1h), which "attacks
    /// and isn't blocked" hears.
    pub(in crate::engine) fn blockers_declared(&mut self) {
        self.combat_declared = CombatDeclared::Blockers;
        let unblocked: Vec<ObjectId> = self
            .state
            .combat
            .attackers()
            .iter()
            .filter(|a| !a.blocked)
            .map(|a| a.creature)
            .collect();
        for object in unblocked {
            self.state
                .journal
                .record(GameEvent::AttackerUnblocked { object });
        }
    }
}
