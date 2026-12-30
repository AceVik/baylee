//! Commit all results only after every replacement decision has finished.

use super::life_result::LifeLossBudgets;
use super::{CounterKind, DamageTarget, DamageWork, GameState, KeywordSet, Part};
use crate::event::Cause;
use crate::replacement::counter_order;
use baylee_core::ids::ObjectId;
use baylee_core::types::TypeSet;
use rustc_hash::FxHashMap;
use smallvec::SmallVec;

/// Initial lethal/loyalty/defense threshold before this damage batch commits (`CR 120.10`).
/// A hybrid uses the lowest of its applicable thresholds, giving the greatest excess.
pub(crate) fn initial_excess_threshold(
    state: &GameState,
    target: ObjectId,
    deathtouch_in_batch: bool,
) -> Option<u32> {
    let obj = state.object(target)?;
    let chars = obj.characteristics();
    let mut best: Option<u32> = None;
    let mut consider = |v: u32| {
        best = Some(best.map_or(v, |prev| prev.min(v)));
    };
    if chars.types.contains(TypeSet::CREATURE)
        && let Some(raw_toughness) = chars.toughness
    {
        let toughness = i32::from(raw_toughness);
        let marked = i32::from(obj.damage);
        let lethal = if obj.deathtouched || toughness <= 0 || marked >= toughness {
            0
        } else if deathtouch_in_batch {
            1
        } else {
            u32::try_from(toughness - marked).unwrap_or(0)
        };
        consider(lethal);
    }
    if chars.types.contains(TypeSet::PLANESWALKER) {
        consider(u32::from(obj.counters.get(CounterKind::Loyalty)));
    }
    if chars.types.contains(TypeSet::BATTLE) {
        consider(u32::from(obj.counters.get(CounterKind::Defense)));
    }
    best
}

#[derive(Default)]
struct ExcessDamage {
    total: u64,
    deathtouch: bool,
}

impl DamageWork {
    /// Computes one excess amount per recipient, aligned with the first damage
    /// part that will journal that recipient. Snapshot thresholds before any results.
    fn excess_damage(&self, state: &GameState) -> SmallVec<[u32; 4]> {
        let mut damage_by_recipient: FxHashMap<ObjectId, ExcessDamage> = FxHashMap::default();
        for part in &self.parts {
            if part.view.amount > 0
                && let DamageTarget::Object(id) = part.view.recipient
            {
                let damage = damage_by_recipient.entry(id).or_default();
                damage.total += u64::from(part.view.amount);
                damage.deathtouch |= part.keywords.contains(KeywordSet::DEATHTOUCH);
            }
        }
        self.parts
            .iter()
            .map(|part| {
                if part.view.amount == 0 {
                    return 0;
                }
                let DamageTarget::Object(id) = part.view.recipient else {
                    return 0;
                };
                damage_by_recipient.remove(&id).map_or(0, |damage| {
                    initial_excess_threshold(state, id, damage.deathtouch).map_or(0, |threshold| {
                        u32::try_from(damage.total.saturating_sub(u64::from(threshold)))
                            .unwrap_or(u32::MAX)
                    })
                })
            })
            .collect()
    }

    pub(super) fn commit(&mut self, state: &mut GameState) {
        // Sources were fixed before result replacements were chosen. Only
        // a concession can have removed a recipient while that choice waited.
        for part in &mut self.parts {
            if !part.recipient_exists(state) {
                part.view.amount = 0;
            }
        }
        self.combine_damage_to_same_recipient();
        // All damage results are simultaneous (CR 120.4d).
        let plans = self.result_plans.take().expect("damage results planned");
        let recipients: SmallVec<[_; 4]> = plans
            .iter()
            .map(|plan| counter_order::counter_recipient(state, plan.recipient.object))
            .collect();
        let mut healed = SmallVec::<[ObjectId; 4]>::new();
        for part in &self.parts {
            if part.view.amount > 0
                && let DamageTarget::Object(id) = part.view.recipient
                && !healed.contains(&id)
                && state.object(id).is_some_and(|obj| {
                    obj.damage > 0
                        && state.effects.iter().any(|fx| {
                            fx.modifier
                                == baylee_cards_dsl::Modifier::HealOtherDamageWhenDealtDamage
                                && crate::effects::applies_to(state, fx, obj)
                        })
                })
            {
                healed.push(id);
            }
        }
        for id in healed {
            if let Some(obj) = state.object_mut(id) {
                obj.damage = 0;
                obj.deathtouched = false;
            }
        }
        let excess_damage = self.excess_damage(state);
        let mut life_loss = LifeLossBudgets::new(self, state);
        // COMPAT(rules_revision 6): below it each recipient's noncombat damage
        // was an event of its own to whatever triggers on damage.
        let one_event = state.rules_revision >= 6;
        let mut dealt = false;
        for (part, excess) in self.parts.iter().zip(excess_damage) {
            if part.view.amount > 0 {
                let from = state.journal.len();
                part.commit_to_recipient(state, excess, &mut life_loss);
                if dealt && one_event && !part.view.is_combat {
                    state.journal.join_damage(from);
                }
                dealt = true;
            }
        }
        for (plan, recipient) in plans.into_iter().zip(recipients) {
            counter_order::commit_plan(state, plan, recipient);
        }
        self.commit_lifelink(state);
        self.commit_additional(state);
    }

    /// Replacement effects can redirect two parts of this event to the
    /// same recipient. Keep the parts separate through prevention choices,
    /// then deal the combined amount from that source once (CR 120.4b).
    fn combine_damage_to_same_recipient(&mut self) {
        if self.parts.len() < 2 {
            return;
        }
        let mut first_by_recipient = FxHashMap::default();
        for index in 0..self.parts.len() {
            let (prior, rest) = self.parts.split_at_mut(index);
            let part = &mut rest[0];
            if part.view.amount == 0 {
                continue;
            }
            let key = (
                part.view.source,
                part.source_version,
                part.view.recipient,
                part.recipient_version,
                part.view.is_combat,
            );
            let first = *first_by_recipient.entry(key).or_insert(index);
            if first != index {
                let amount = &mut prior[first].view.amount;
                *amount = amount.saturating_add(part.view.amount);
                part.view.amount = 0;
            }
        }
    }

    /// Each lifelink source causes one gain, even if it damaged multiple
    /// recipients. Distinct sources cause distinct gains (CR 119.9).
    fn commit_lifelink(&self, state: &mut GameState) {
        let mut gains = smallvec::SmallVec::<[(_, u32); 4]>::new();
        let mut by_source = FxHashMap::default();
        for part in &self.parts {
            if part.view.amount == 0 || !part.keywords.contains(KeywordSet::LIFELINK) {
                continue;
            }
            let key = (part.view.source, part.source_version);
            let index = *by_source.entry(key).or_insert_with(|| {
                gains.push((part.controller, 0));
                gains.len() - 1
            });
            gains[index].1 = gains[index].1.saturating_add(part.view.amount);
        }
        for (player, amount) in gains {
            state.change_life(
                player,
                i32::try_from(amount).unwrap_or(i32::MAX),
                Cause::Effect,
            );
        }
    }

    pub(super) fn commit_additional(&mut self, state: &mut GameState) {
        for id in self.consumed_shields.drain(..) {
            if let Some(i) = state.shields.position(id) {
                state.shields.remove(i);
            }
        }
        for (player, amount) in self.life_gains.drain(..) {
            state.change_life(
                player,
                i32::try_from(amount).unwrap_or(i32::MAX),
                Cause::Effect,
            );
        }
        for (id, version, kind, n) in self.counter_removals.drain(..) {
            if state.object(id).is_some_and(|o| o.version == version) {
                crate::replacement::remove_counters(
                    state,
                    id,
                    kind,
                    u16::try_from(n).unwrap_or(u16::MAX),
                );
            }
        }
        for rider in self.then_riders.drain(..) {
            run_prevent_then(state, &rider);
        }
    }
}

fn run_prevent_then(state: &mut GameState, rider: &super::PreventThenRider) {
    // CR 603.12. Prevention has committed. The source can leave the
    // stack before the follow-up resolves, so keep its incarnation.
    if let [baylee_cards_dsl::Effect::ReflexiveTrigger { effects, .. }] = rider.then.instruction() {
        if rider.prevented > 0 && !state.has_left(rider.controller) {
            let mut trigger = crate::trigger::PendingTrigger::reflexive(
                rider.source,
                rider.controller,
                state.timestamp,
                rider.text,
                effects,
                None,
            );
            trigger.source_version = rider.source_version;
            trigger.event_amount = Some(rider.prevented);
            trigger.event_object = rider.event_object;
            trigger.event_object_identity = rider.event_object.and_then(|id| {
                state
                    .damage_source(id, rider.event_source_version)
                    .map(|obj| (obj.version, obj.characteristics().power.unwrap_or_default()))
            });
            state.reflexive.push(trigger);
        }
        return;
    }
    let mut subject = crate::resolve::SubjectContext::default()
        .with_source_version(rider.source_version)
        .with_event_player(rider.damaged_player);
    subject.damage_prevented = rider.prevented;
    subject.damaged_object = rider.damaged_object;
    subject.event_source_version = rider.event_source_version;
    if let Some(subtype) = rider.chosen_subtype {
        subject.set_chosen_subtype(subtype);
    }
    if let Some(color) = rider.chosen_color {
        subject.set_chosen_color(color);
    }
    let mut res = crate::resolve::Resolution {
        source: rider.source,
        on_stack: ObjectId::NO_SOURCE,
        controller: rider.controller,
        effects: Vec::new(),
        pc: 0,
        targets: smallvec::SmallVec::new(),
        second_targets: smallvec::SmallVec::new(),
        x: None,
        chosen_player: None,
        target_lki: None,
        subject,
        text: rider.text,
        event_mana: None,
        retarget_left: None,
        loot: None,
        draw_watch: None,
        target_players: baylee_core::ids::SeatSet::new(),
        event_object: rider.event_object,
        awaiting: None,
        targeted: false,
        mana_ability: false,
        countered_source: None,
        this_way_from: None,
        coin_stake: None,
    };
    crate::resolve::commit_damage_rider(state, &mut res, rider.then);
}

impl Part {
    /// Applies one committed non-zero damage part to its player or permanent recipient.
    fn commit_to_recipient(
        &self,
        state: &mut GameState,
        excess: u32,
        life_loss: &mut LifeLossBudgets,
    ) {
        if state
            .object(self.view.source)
            .is_some_and(|obj| obj.zone == crate::zone::Zone::Stack)
        {
            state.remember_damage_source(self.view.source);
        }
        match self.view.recipient {
            DamageTarget::Player(player) => {
                state.record_player_damage(self.view.source, self.source_version, player);
                if self.keywords.contains(KeywordSet::INFECT) {
                    if let Some(by) = state
                        .damage_source(self.view.source, self.source_version)
                        .map(|s| s.controller)
                    {
                        state.put_player_counters_by(
                            by,
                            player,
                            CounterKind::Poison,
                            self.view.amount,
                        );
                    } else {
                        state.change_player_counters(
                            player,
                            CounterKind::Poison,
                            i32::try_from(self.view.amount).unwrap_or(i32::MAX),
                        );
                    }
                } else {
                    let loss = life_loss.loss(state, player, self.view.amount);
                    if loss > 0 {
                        state.change_life_by_exactly(player, -loss, Cause::Effect);
                    }
                }
                state.record_player_damage_result(
                    self.view.source,
                    self.source_version,
                    player,
                    self.view.amount,
                    self.view.is_combat,
                );
                if self.view.is_combat {
                    let commanders = state
                        .damage_source(self.view.source, self.source_version)
                        .map_or_default(|source| state.merged_commanders(source));
                    let n = u16::try_from(self.view.amount).unwrap_or(u16::MAX);
                    for commander in commanders {
                        // Two-Headed Giant Commander counts damage to either
                        // head toward the same commander's 21-point limit.
                        for head in state.heads(player) {
                            let tally =
                                &mut state.players[usize::from(head.get())].commander_damage;
                            if let Some((_, total)) =
                                tally.iter_mut().find(|(id, _)| *id == commander)
                            {
                                *total = total.saturating_add(n);
                            } else {
                                tally.push((commander, n));
                            }
                        }
                    }
                }
            }
            DamageTarget::Object(id) => {
                self.commit_object(state, id);
                state.journal.set_last_excess_damage(id, excess);
            }
        }
    }

    fn commit_object(&self, state: &mut GameState, target: baylee_core::ids::ObjectId) {
        let n = self.view.amount;
        let counters = u16::try_from(n).unwrap_or(u16::MAX);
        let types = state
            .object(target)
            .map_or(TypeSet::EMPTY, |object| object.characteristics().types);
        // CR 120.3h / 310.6: defense removal is a damage result, not a
        // limit on the damage dealt. Hybrids receive every applicable result.
        if types.contains(TypeSet::BATTLE) {
            crate::replacement::remove_counters(state, target, CounterKind::Defense, counters);
        }
        if types.contains(TypeSet::PLANESWALKER) {
            crate::replacement::remove_counters(state, target, CounterKind::Loyalty, counters);
        }
        if types.contains(TypeSet::CREATURE) {
            if let Some(obj) = state.object_mut(target) {
                // CR 120.3e / CR 702.80a: neither infect nor wither marks
                // damage on a creature; -1/-1 counters are placed instead.
                if !self
                    .keywords
                    .contains(KeywordSet::INFECT.union(KeywordSet::WITHER))
                {
                    obj.damage = obj.damage.saturating_add(counters);
                }
                // Infect counter amounts were replaced before any damage result
                // committed, and are placed together after this damage pass.
                obj.deathtouched |= self.keywords.contains(KeywordSet::DEATHTOUCH);
            }
            if let Some(src_ver) = self.source_version
                && let Some(target_ver) = state.object(target).map(|o| o.version)
            {
                if state
                    .per_turn
                    .damage_exile_if_dies_sources
                    .contains(&(self.view.source, src_ver))
                    && !state.per_turn.exile_if_dies.contains(&(target, target_ver))
                {
                    state.per_turn.exile_if_dies.push((target, target_ver));
                }
                if state
                    .per_turn
                    .damage_cant_regenerate_sources
                    .contains(&(self.view.source, src_ver))
                    && !state
                        .per_turn
                        .cant_regenerate
                        .contains(&(target, target_ver))
                {
                    state.per_turn.cant_regenerate.push((target, target_ver));
                }
            }
        }
        state.record_permanent_damage(
            self.view.source,
            self.source_version,
            target,
            n,
            self.view.is_combat,
        );
    }
}
