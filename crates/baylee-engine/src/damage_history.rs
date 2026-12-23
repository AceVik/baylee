//! Actual damage history and death-time lookback, independent of marked damage.

use baylee_cards_dsl::{AbilityDef, Modifier, Trigger};
use baylee_core::ids::{DamageSourceRef, ObjectId};

use crate::event::{DamageTarget, GameEvent};
use crate::object::GameObject;
use crate::state::{CardLookup, GameState};
use crate::text_changes::{RuleContext, TextChangeMap};
use crate::trigger::PendingTrigger;
use crate::zone::Zone;

mod death_returns;
pub(crate) use death_returns::DamagedCreatureDeath;

/// A positive damage event's two object identities (CR 400.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct DamageRecord {
    source: ObjectId,
    source_version: u32,
    recipient: ObjectId,
    recipient_version: u32,
}

/// A granted death trigger and the granting object as both existed at death.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[doc(hidden)]
pub struct DamageGrant {
    pub effect_id: baylee_core::ids::EffectId,
    pub modifier: Modifier,
    pub text: TextChangeMap,
    pub grantor: Option<DamageSourceRef>,
}

/// One source as it existed immediately before a damaged object's death.
#[derive(Clone, Debug)]
#[doc(hidden)]
pub struct DamageObserver {
    pub object: GameObject,
    pub grants: Vec<DamageGrant>,
    pub text: TextChangeMap,
    pub times: u32,
}

/// Immutable lookback even if either card moves again before collection.
#[derive(Clone, Debug)]
#[doc(hidden)]
pub struct DamageDeath {
    pub seq: u64,
    pub victim: GameObject,
    pub sources: Vec<DamageObserver>,
    /// The Auras and Equipment on those sources that ask about it
    /// (`Trigger::DiesAfterDamageByAttached`); empty in every other game.
    pub attached: Vec<DamageObserver>,
}

/// A simultaneous move retains both public event data and rules lookback.
#[derive(Clone, Debug)]
#[doc(hidden)]
pub struct BattlefieldDeparture {
    pub subtypes: baylee_core::types::SubtypeSet,
    pub event: crate::event::Departure,
    pub damage: Option<DamageDeath>,
}

impl GameState {
    /// Damage facts follow the actual source incarnation, including departed sources.
    pub(crate) fn record_player_damage(
        &mut self,
        source: ObjectId,
        version: Option<u32>,
        player: baylee_core::ids::PlayerId,
    ) {
        if let Some(version) = version.or_else(|| self.object(source).map(|object| object.version))
        {
            let record = (
                baylee_core::ids::DamageSourceRef {
                    object: source,
                    version,
                },
                player,
            );
            self.per_turn.player_damage.insert(record);
        }
    }

    /// Recover the identity at an event even if its object moved again in
    /// the same resolution before the trigger scan.
    pub(crate) fn event_object_identity(&self, id: ObjectId, seq: u64) -> Option<(u32, i16)> {
        if let Some(entry) = seq
            .checked_sub(1)
            .and_then(|index| self.journal.entries().get(index as usize))
        {
            match entry.event {
                GameEvent::ObjectTapped { object, .. }
                | GameEvent::ObjectUntapped { object, .. }
                    if object == id =>
                {
                    if let Some(observation) = entry.tap_observation {
                        return Some((observation.version, observation.power));
                    }
                }
                GameEvent::AbilityActivated { source, .. } if source.object == id => {
                    return Some((
                        source.version,
                        self.source_object(source)
                            .and_then(|o| o.characteristics().power)
                            .unwrap_or(0),
                    ));
                }
                GameEvent::Discarded {
                    object, version, ..
                } if object == id => {
                    // CR 400.7: the discard trigger follows only the immediate successor.
                    return Some((
                        version.wrapping_add(1),
                        self.source_object(baylee_core::ids::DamageSourceRef { object, version })
                            .and_then(|card| card.characteristics().power)
                            .unwrap_or(0),
                    ));
                }
                _ => {}
            }
        }
        for entry in self.journal.entries().iter().skip(seq as usize) {
            if matches!(entry.event, GameEvent::ZoneChanged { object, from: Zone::Battlefield, .. } if object == id)
                && let Some(departure) = &entry.departure
            {
                return Some((departure.version, departure.power));
            }
        }
        self.object_or_departed(id)
            .map(|o| (o.version, o.characteristics().power.unwrap_or(0)))
    }

    pub(crate) fn has_damage_history(&self, recipient: ObjectId) -> bool {
        self.per_turn
            .permanent_damage
            .iter()
            .any(|d| d.recipient == recipient)
    }

    /// Whether `recipient` (at `recipient_version`) was dealt positive damage
    /// this turn by exact source incarnation `(source, source_version)`
    /// (`CR 614.6`, *Incendiary Oracle*).
    pub(crate) fn was_damaged_by_source_this_turn(
        &self,
        recipient: ObjectId,
        recipient_version: u32,
        source: ObjectId,
        source_version: u32,
    ) -> bool {
        self.per_turn.permanent_damage.iter().any(|d| {
            d.source == source
                && d.source_version == source_version
                && d.recipient == recipient
                && d.recipient_version == recipient_version
        }) || self.per_turn.damage_log.iter().any(|log| {
            log.amount > 0
                && log.source.object == source
                && log.source.version == source_version
                && log.to == DamageTarget::Object(recipient)
                && log.to_version == Some(recipient_version)
        })
    }

    /// Whether `recipient` (at `recipient_version`) was dealt positive damage
    /// this turn by any source controlled by `controller` at the time the
    /// damage was dealt (`CR 614.6`, *Etching of Kumano*).
    pub(crate) fn was_damaged_by_controller_this_turn(
        &self,
        recipient: ObjectId,
        recipient_version: u32,
        controller: baylee_core::ids::PlayerId,
    ) -> bool {
        self.per_turn.damage_log.iter().any(|log| {
            log.amount > 0
                && log.to == DamageTarget::Object(recipient)
                && log.to_version == Some(recipient_version)
                && log.snapshot.controller == controller
        })
    }

    pub(crate) fn live_damage_pairs(&self, position: &impl Fn(ObjectId) -> u32) -> Vec<(u32, u32)> {
        let mut pairs: Vec<_> = self
            .per_turn
            .permanent_damage
            .iter()
            .filter(|d| {
                [
                    (d.source, d.source_version),
                    (d.recipient, d.recipient_version),
                ]
                .into_iter()
                .all(|(id, version)| {
                    self.object(id)
                        .is_some_and(|o| o.zone == Zone::Battlefield && o.version == version)
                })
            })
            .map(|d| (position(d.source), position(d.recipient)))
            .collect();
        pairs.sort_unstable();
        pairs
    }

    /// Journal actual positive permanent damage after prevention/redirection,
    /// remembering both incarnations. Combat and resolving effects share it.
    pub(crate) fn record_permanent_damage(
        &mut self,
        source: ObjectId,
        source_version: Option<u32>,
        recipient: ObjectId,
        amount: u32,
        is_combat: bool,
    ) {
        if amount == 0 {
            return;
        }
        if let Some(target) = self
            .object(recipient)
            .filter(|o| o.zone == Zone::Battlefield)
            && let Some(source_version) =
                source_version.or_else(|| self.object(source).map(|o| o.version))
        {
            let damage = DamageRecord {
                source,
                source_version,
                recipient,
                recipient_version: target.version,
            };
            if !self.per_turn.permanent_damage.contains(&damage) {
                self.per_turn.permanent_damage.push(damage);
            }
        }
        let resolved_source_version =
            source_version.or_else(|| self.object(source).map(|o| o.version));
        let to_version = self.object(recipient).map(|o| o.version);
        self.log_damage(
            source,
            resolved_source_version,
            DamageTarget::Object(recipient),
            to_version,
            amount,
            is_combat,
        );
        self.journal.record_damage(
            GameEvent::DamageDealt {
                source: Some(source),
                target: DamageTarget::Object(recipient),
                amount,
                is_combat,
            },
            resolved_source_version,
        );
    }

    /// Keeps one positive amount of damage in [`PerTurn::damage_log`] with its
    /// source as it is now, as it deals it.
    ///
    /// [`PerTurn::damage_log`]: crate::state::PerTurn::damage_log
    pub(crate) fn log_damage(
        &mut self,
        source: ObjectId,
        source_version: Option<u32>,
        to: DamageTarget,
        to_version: Option<u32>,
        amount: u32,
        combat: bool,
    ) {
        if amount == 0 {
            return;
        }
        let Some(snapshot) = self.damage_source(source, source_version).cloned() else {
            return;
        };
        self.per_turn.damage_log.push(crate::state::DamageLogEntry {
            source: baylee_core::ids::DamageSourceRef {
                object: source,
                version: snapshot.version,
            },
            snapshot: std::sync::Arc::new(snapshot),
            to,
            to_version,
            amount,
            combat,
        });
    }

    /// CR 603.10a: read the source's ability, controller and identity before
    /// any member of a simultaneous departure leaves. No ability had to
    /// exist when the damage was dealt, and removing marked damage (including
    /// CR 514.2 cleanup) does not erase the historical fact for this turn.
    pub(crate) fn damage_death_snapshot(&self, recipient: ObjectId) -> Option<DamageDeath> {
        let victim = self.object(recipient)?;
        let sources: Vec<_> = self
            .per_turn
            .permanent_damage
            .iter()
            .filter(|damage| {
                damage.recipient == recipient && damage.recipient_version == victim.version
            })
            .filter_map(|damage| {
                let object = self.object(damage.source).filter(|o| {
                    o.zone == Zone::Battlefield
                        && o.version == damage.source_version
                        && !o.status.contains(crate::object::Status::PHASED_OUT)
                })?;
                let grants = self
                    .effects
                    .iter()
                    .filter(|fx| {
                        matches!(
                            fx.modifier,
                            Modifier::GrantTriggered {
                                trigger: Trigger::DiesAfterDamageByThis(_),
                                ..
                            } | Modifier::GrantTriggeredDefinition(
                                AbilityDef::Triggered {
                                    trigger: Trigger::DiesAfterDamageByThis(_),
                                    ..
                                } | AbilityDef::ModalTriggered {
                                    trigger: Trigger::DiesAfterDamageByThis(_),
                                    ..
                                },
                            )
                        ) && crate::effects::applies_to(self, fx, object)
                    })
                    .map(|fx| DamageGrant {
                        effect_id: fx.id,
                        modifier: fx.modifier,
                        text: self.effect_text(fx),
                        grantor: fx.source.and_then(|id| self.source_identity(id)),
                    })
                    .collect();
                Some(DamageObserver {
                    object: object.clone(),
                    grants,
                    text: self.text_changes.get(baylee_core::ids::DamageSourceRef {
                        object: object.id,
                        version: object.version,
                    }),
                    times: crate::trigger::times_triggered_for_dying_victim(self, object, victim),
                })
            })
            .collect();
        (!sources.is_empty()).then(|| DamageDeath {
            seq: 0,
            victim: victim.clone(),
            attached: self.attached_death_observers(&sources, victim),
            sources,
        })
    }

    /// What is attached to one of `sources` and triggers as `victim` dies.
    fn attached_death_observers(
        &self,
        sources: &[DamageObserver],
        victim: &GameObject,
    ) -> Vec<DamageObserver> {
        self.battlefield_seen()
            .filter_map(|id| self.object(id))
            .filter(|it| {
                it.attached_to
                    .is_some_and(|host| sources.iter().any(|source| source.object.id == host))
            })
            .filter(|it| {
                self.printed_ability_list(it.id).is_some_and(|list| {
                    list.abilities.iter().any(|ability| {
                        matches!(
                            ability,
                            AbilityDef::Triggered {
                                trigger: Trigger::DiesAfterDamageByAttached(_),
                                ..
                            } | AbilityDef::ModalTriggered {
                                trigger: Trigger::DiesAfterDamageByAttached(_),
                                ..
                            }
                        )
                    })
                })
            })
            .map(|it| DamageObserver {
                object: it.clone(),
                grants: Vec::new(),
                text: self.text_changes.get(DamageSourceRef {
                    object: it.id,
                    version: it.version,
                }),
                times: crate::trigger::times_triggered_for_dying_victim(self, it, victim),
            })
            .collect()
    }
}

/// This trigger consumes captured deaths, never a later object's abilities.
pub(crate) fn collect(
    state: &GameState,
    lookup: &impl CardLookup,
    from_seq: u64,
    out: &mut Vec<PendingTrigger>,
) {
    for death in state.damage_deaths.iter().filter(|d| d.seq > from_seq) {
        for observer in death.sources.iter().chain(&death.attached) {
            let source = &observer.object;
            let list = source.ability_list(lookup).with_base_text(observer.text);
            for (index, ability) in list.abilities.iter().enumerate() {
                let (AbilityDef::Triggered {
                    trigger,
                    zone,
                    condition,
                    once_per_turn,
                    ..
                }
                | AbilityDef::ModalTriggered {
                    trigger,
                    zone,
                    condition,
                    once_per_turn,
                    ..
                }) = ability
                else {
                    continue;
                };
                let context = RuleContext {
                    source: source.id,
                    text: list.base_text(index),
                    resolved_name: None,
                    resolved_subtype: None,
                    reference: None,
                    event_mana_value: None,
                };
                if !zone.functions_on_battlefield()
                    || condition.is_some_and(|condition| {
                        !crate::eval::condition_holds_with_context(
                            state,
                            source.controller,
                            context,
                            condition,
                        )
                    })
                    || !matches_death(trigger, state, death, source, context)
                    || matches!(trigger, Trigger::DiesAfterDamageByAttached(_))
                        != death.attached.iter().any(|it| std::ptr::eq(it, observer))
                {
                    continue;
                }
                let mut pending = pending(death, source);
                pending.ability_index = index as u32;
                pending.abilities = Some(list.clone());
                pending.text = context.text;
                pending.once_per_turn = *once_per_turn;
                out.extend(std::iter::repeat_n(pending, observer.times as usize));
            }
            collect_granted_death_triggers(state, death, observer, out);
        }
    }
}

fn collect_granted_death_triggers(
    state: &GameState,
    death: &DamageDeath,
    observer: &DamageObserver,
    out: &mut Vec<PendingTrigger>,
) {
    let source = &observer.object;
    for grant in &observer.grants {
        let context = RuleContext {
            source: source.id,
            text: grant.text,
            resolved_name: None,
            resolved_subtype: None,
            reference: None,
            event_mana_value: None,
        };
        match grant.modifier {
            Modifier::GrantTriggered {
                trigger,
                effects,
                target,
            } => {
                if matches_death(&trigger, state, death, source, context) {
                    let mut pending = pending(death, source);
                    pending.synthetic_effects = Some(effects);
                    pending.text = grant.text;
                    pending.grantor = grant.grantor;
                    pending.synthetic_target =
                        target.map(|spec| baylee_cards_dsl::TargetReq::exactly(spec, 1));
                    out.extend(std::iter::repeat_n(pending, observer.times as usize));
                }
            }
            Modifier::GrantTriggeredDefinition(
                ability_def @ (AbilityDef::Triggered {
                    trigger,
                    zone,
                    condition,
                    once_per_turn,
                    ..
                }
                | AbilityDef::ModalTriggered {
                    trigger,
                    zone,
                    condition,
                    once_per_turn,
                    ..
                }),
            ) => {
                if !zone.functions_on_battlefield()
                    || condition.is_some_and(|cond| {
                        !crate::eval::condition_holds_with_context(
                            state,
                            source.controller,
                            context,
                            cond,
                        )
                    })
                    || !matches_death(trigger, state, death, source, context)
                {
                    continue;
                }
                let mut pending = pending(death, source);
                pending.ability_index = 0;
                pending.abilities = Some(crate::object::AbilityList::from_granted(
                    ability_def,
                    crate::copiable_abilities::AbilityProvenance {
                        origin: None,
                        index: baylee_core::ids::AbilityRef::SYNTHETIC,
                        copy_modifier: None,
                    },
                    grant.text,
                    u64::from(grant.effect_id.get()).max(1),
                ));
                pending.text = grant.text;
                pending.grantor = grant.grantor;
                pending.once_per_turn = *once_per_turn;
                out.extend(std::iter::repeat_n(pending, observer.times as usize));
            }
            _ => {}
        }
    }
}

fn matches_death(
    trigger: &Trigger,
    state: &GameState,
    death: &DamageDeath,
    source: &GameObject,
    context: RuleContext,
) -> bool {
    let (Trigger::DiesAfterDamageByThis(filter) | Trigger::DiesAfterDamageByAttached(filter)) =
        trigger
    else {
        return false;
    };
    crate::eval::matches_with_context(filter, state, &death.victim, source.controller, context)
}

fn pending(death: &DamageDeath, source: &GameObject) -> PendingTrigger {
    PendingTrigger {
        event_counters: None,
        source: source.id,
        source_version: Some(source.version),
        text: crate::text_changes::TextChangeMap::IDENTITY,
        related_objects: None,
        found_objects: None,
        grantor: None,
        event_subject: Some(baylee_core::ids::DamageSourceRef {
            object: death.victim.id,
            version: death.victim.version.wrapping_add(1),
        }),
        event_ability: None,
        event_object_identity: Some((
            death.victim.version,
            death.victim.characteristics().power.unwrap_or(0),
        )),
        counter_source_version: None,
        ability_index: baylee_core::ids::AbilityRef::SYNTHETIC,
        abilities: None,
        controller: source.controller,
        timestamp: source.timestamp,
        event_object: Some(death.victim.id),
        event_mana_value: Some(death.victim.characteristics().mana_value()),
        event_tap_snapshot: None,
        event_departure: Some((
            death.victim.controller,
            death.victim.characteristics().toughness.unwrap_or(0),
        )),
        event_mana: None,
        event_amount: None,
        event_player: None,
        implicit_target: None,
        synthetic_effects: None,
        synthetic_target: None,
        once_per_turn: false,
        chosen_mode: None,
        synthetic_condition: None,
        in_chosen_order: false,
    }
}
