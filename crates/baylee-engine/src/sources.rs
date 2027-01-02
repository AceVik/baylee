//! Exact object references for source decisions (CR 609.7a).
//!
//! Arena handles survive zone changes; rules objects do not. References are
//! captured before a move, then retained only while a live rule refers to them.

use std::collections::{BTreeMap, BTreeSet};

mod event_readers;
mod subject_readers;

use baylee_cards_dsl::{Filter, Modifier};
use baylee_core::ids::{DamageSourceRef, EffectId, ObjectId, PlayerId, SourceChoiceId};

use crate::effects::EffectFilter;
use crate::object::{GameObject, ObjectKind, Rider};
use crate::prevention::{ShieldKind, Shielded};
use crate::state::{DelayedAction, DelayedWhen, GameState};
use crate::zone::{Zone, ZoneLocation};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Slot {
    Source,
    Event,
    Attachment,
    Target(u32),
    Second(u32),
    Tapped,
    Sacrificed,
    Discarded(u32),
    MovedSource,
    Linked(u32),
    DelayedObject(u32),
    GrantedSource,
    Extra(u32, u32),
    Returned,
}

/// Targets announced before any payment can change their incarnations.
#[derive(Clone, Debug, Default, Hash)]
pub(crate) struct TargetReferences {
    pub(crate) first: Vec<DamageSourceRef>,
    pub(crate) second: Vec<DamageSourceRef>,
    pub(crate) extra: Vec<Vec<DamageSourceRef>>,
}

impl TargetReferences {
    pub(crate) fn fingerprint(&self) -> u64 {
        let mut hash = 0_u64;
        for group in [&self.first, &self.second] {
            hash = hash.wrapping_mul(31).wrapping_add(group.len() as u64);
            for reference in group {
                hash = hash
                    .wrapping_mul(31)
                    .wrapping_add(u64::from(reference.object.slot()));
                hash = hash
                    .wrapping_mul(31)
                    .wrapping_add(u64::from(reference.object.generation()));
                hash = hash
                    .wrapping_mul(31)
                    .wrapping_add(u64::from(reference.version));
            }
        }
        if !self.extra.is_empty() {
            hash = hash.wrapping_mul(31).wrapping_add(self.extra.len() as u64);
            for group in &self.extra {
                hash = hash.wrapping_mul(31).wrapping_add(group.len() as u64);
                for reference in group {
                    hash = hash
                        .wrapping_mul(31)
                        .wrapping_add(u64::from(reference.object.slot()));
                    hash = hash
                        .wrapping_mul(31)
                        .wrapping_add(u64::from(reference.object.generation()));
                    hash = hash
                        .wrapping_mul(31)
                        .wrapping_add(u64::from(reference.version));
                }
            }
        }
        hash
    }
}

#[derive(Clone, Default)]
pub(crate) struct SourceCaptureCache {
    /// Indexed by `ObjectId::slot() as usize`. Stores `obj.version.wrapping_add(1)` when
    /// `capture_stack_references` has captured that exact incarnation on the stack, or `0` if dirty.
    pub(crate) stack_clean: Vec<u32>,
    /// Indexed by `ObjectId::slot() as usize`. Stores `obj.version.wrapping_add(1)` when
    /// `capture_rule_references` has captured that exact incarnation on the stack (and it has
    /// no dynamic linked-exile reader), or `0` if dirty.
    pub(crate) rules_clean: Vec<u32>,
    /// Index from `DamageSourceRef` to position in `GameState::damage_sources`.
    pub(crate) damage_source_index: BTreeMap<DamageSourceRef, usize>,
    pub(crate) damage_source_len: usize,
}

#[derive(Clone, Default)]
pub(crate) struct SourceMemory {
    pub(crate) next_choice: u64,
    pub(crate) stack: BTreeMap<DamageSourceRef, std::sync::Arc<BTreeMap<Slot, DamageSourceRef>>>,
    /// Announcement decisions survive with the exact spell/ability being copied.
    pub(crate) divisions: BTreeMap<DamageSourceRef, Vec<(baylee_core::ids::TargetRef, u32)>>,
    /// Bound player group per `(holder, group, slot)` for
    /// [`baylee_cards_dsl::TargetConstraint::OnePerPlayer`] spells and abilities.
    pub(crate) target_groups: BTreeMap<(DamageSourceRef, u8, u32), PlayerId>,
    effects: BTreeMap<EffectId, DamageSourceRef>,
    event_readers: BTreeSet<DamageSourceRef>,
    /// Written only by a successful permanent-spell resolution.
    resolved: BTreeMap<DamageSourceRef, DamageSourceRef>,
    resolving: BTreeSet<DamageSourceRef>,
    on_resolution: BTreeMap<DamageSourceRef, (PlayerId, &'static [baylee_cards_dsl::Effect])>,
    /// Spells whose permanent is sacrificed at the next cleanup step, each with
    /// the player who cast it.
    sacrificed_at_cleanup: BTreeMap<DamageSourceRef, PlayerId>,
    pub(crate) linked: BTreeMap<DamageSourceRef, DamageSourceRef>,
    pub(crate) cache: SourceCaptureCache,
}

#[allow(clippy::missing_fields_in_debug)]
impl std::fmt::Debug for SourceMemory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SourceMemory")
            .field("next_choice", &self.next_choice)
            .field("stack", &self.stack)
            .field("divisions", &self.divisions)
            .field("target_groups", &self.target_groups)
            .field("effects", &self.effects)
            .field("event_readers", &self.event_readers)
            .field("resolved", &self.resolved)
            .field("resolving", &self.resolving)
            .field("on_resolution", &self.on_resolution)
            .field("sacrificed_at_cleanup", &self.sacrificed_at_cleanup)
            .field("linked", &self.linked)
            .finish()
    }
}

impl std::hash::Hash for SourceMemory {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.next_choice.hash(state);
        self.stack.hash(state);
        self.divisions.hash(state);
        self.effects.hash(state);
        self.event_readers.hash(state);
        self.resolved.hash(state);
        self.resolving.hash(state);
        self.on_resolution.hash(state);
        self.linked.hash(state);
        if !self.target_groups.is_empty() {
            self.target_groups.hash(state);
        }
        if !self.sacrificed_at_cleanup.is_empty() {
            984_u16.hash(state);
            self.sacrificed_at_cleanup.hash(state);
        }
    }
}

impl SourceMemory {
    #[inline]
    pub(crate) fn invalidate_object(&mut self, id: ObjectId) {
        let slot = id.slot() as usize;
        if let Some(entry) = self.cache.stack_clean.get_mut(slot) {
            *entry = 0;
        }
        if let Some(entry) = self.cache.rules_clean.get_mut(slot) {
            *entry = 0;
        }
    }
}

fn identity(obj: &GameObject) -> DamageSourceRef {
    DamageSourceRef {
        object: obj.id,
        version: obj.version,
    }
}

fn delayed_object_slots(
    object: &GameObject,
) -> impl Iterator<Item = (Slot, ObjectId, Option<u32>)> + '_ {
    object
        .riders
        .iter()
        .filter_map(|rider| match rider {
            Rider::DelayedReturnObject(reference) => Some(reference),
            _ => None,
        })
        .enumerate()
        .map(|(index, reference)| {
            (
                Slot::DelayedObject(u32::try_from(index).expect("delayed object index")),
                reference.object,
                Some(reference.version),
            )
        })
}

impl GameState {
    /// Exact current or last-known incarnation, without consulting a newer one.
    #[must_use]
    pub fn source_object(&self, source: DamageSourceRef) -> Option<&GameObject> {
        self.damage_source(source.object, Some(source.version))
    }

    #[doc(hidden)]
    pub fn source_identity(&self, id: ObjectId) -> Option<DamageSourceRef> {
        self.object_or_departed(id).map(identity)
    }

    #[doc(hidden)]
    pub fn recorded_ability_source(&self, holder: ObjectId) -> Option<DamageSourceRef> {
        self.source_identity(holder)
            .and_then(|r| self.source_memory.stack.get(&r))
            .and_then(|refs| refs.get(&Slot::Source))
            .copied()
    }

    /// Stack objects publicly referring to this exact source incarnation.
    #[must_use]
    pub fn source_referenced_by(&self, source: DamageSourceRef) -> Vec<ObjectId> {
        self.source_memory
            .stack
            .iter()
            .filter_map(|(holder, refs)| {
                (self
                    .object(holder.object)
                    .is_some_and(|o| o.zone == Zone::Stack && o.version == holder.version)
                    && refs.iter().any(|(slot, r)| {
                        *r == source
                            && (*slot != Slot::Event
                                || self.source_memory.event_readers.contains(holder))
                    }))
                .then_some(holder.object)
            })
            .collect()
    }

    /// Whether any stack object publicly refers to this exact source incarnation.
    #[must_use]
    pub fn is_source_referenced(&self, source: DamageSourceRef) -> bool {
        self.source_memory.stack.iter().any(|(holder, refs)| {
            self.object(holder.object)
                .is_some_and(|o| o.zone == Zone::Stack && o.version == holder.version)
                && refs.iter().any(|(slot, r)| {
                    *r == source
                        && (*slot != Slot::Event
                            || self.source_memory.event_readers.contains(holder))
                })
        })
    }

    /// All public stack references, indexed once for a complete view.
    ///
    /// Equivalent to asking [`Self::source_referenced_by`] for every source,
    /// without scanning the whole stack again for each Ally target. Holder
    /// order and exact incarnations are preserved; repeated slots on one
    /// holder contribute it once, as the single-source query does.
    #[must_use]
    pub fn stack_source_references(&self) -> BTreeMap<DamageSourceRef, Vec<ObjectId>> {
        let mut result: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for (holder, refs) in &self.source_memory.stack {
            if !self
                .object(holder.object)
                .is_some_and(|o| o.zone == Zone::Stack && o.version == holder.version)
            {
                continue;
            }
            for (slot, source) in refs.iter() {
                if *slot == Slot::Event && !self.source_memory.event_readers.contains(holder) {
                    continue;
                }
                let holders = result.entry(*source).or_default();
                if holders.last() != Some(&holder.object) {
                    holders.push(holder.object);
                }
            }
        }
        result
    }

    pub(crate) fn next_source_choice(&mut self) -> SourceChoiceId {
        let id = self.source_memory.next_choice;
        self.source_memory.next_choice =
            id.checked_add(1).expect("source choice identity exhausted");
        SourceChoiceId::new(id)
    }

    /// Capture before removing a referenced object from its zone or arena.
    pub(crate) fn remember_damage_source(&mut self, id: ObjectId) {
        self.capture_references_leaving(Some(id));
        if let Some(obj) = self.object(id) {
            let id_ref = identity(obj);
            let already_present =
                if self.source_memory.cache.damage_source_len == self.damage_sources.len() {
                    self.source_memory
                        .cache
                        .damage_source_index
                        .contains_key(&id_ref)
                } else {
                    self.damage_sources
                        .iter()
                        .any(|old| identity(old) == id_ref)
                };
            if !already_present {
                let arc_obj = std::sync::Arc::new(obj.clone());
                let idx = self.damage_sources.len();
                self.damage_sources.push(arc_obj);
                if self.source_memory.cache.damage_source_len == idx {
                    self.source_memory
                        .cache
                        .damage_source_index
                        .insert(id_ref, idx);
                    self.source_memory.cache.damage_source_len = idx + 1;
                }
            }
        }
    }

    /// Whether the exile zones' lists hold exactly the arena's objects in
    /// exile, which is what lets [`Self::capture_source_references`] walk
    /// the lists instead of the arena.
    fn exiled_lists_hold_every_exiled_object(&self, leaving: Option<ObjectId>) -> bool {
        let mut listed: Vec<ObjectId> = (0..self.players.len())
            .flat_map(|seat| {
                let owner = baylee_core::ids::PlayerId::new(seat as u8);
                self.zones.list(ZoneLocation::Exile(owner)).iter().copied()
            })
            .chain(leaving.filter(|id| self.object(*id).is_some_and(|o| o.zone == Zone::Exile)))
            .filter(|id| self.arena.get(*id).is_some())
            .collect();
        let mut exiled: Vec<ObjectId> = self
            .arena
            .iter()
            .filter(|(_, o)| o.zone == Zone::Exile)
            .map(|(id, _)| id)
            .collect();
        listed.sort_unstable();
        listed.dedup();
        exiled.sort_unstable();
        listed == exiled
    }

    /// Bare target fields are recorded before their referenced object changes
    /// zones. Explicit source/event riders already carry their incarnation.
    pub(crate) fn capture_source_references(&mut self) {
        self.capture_references_leaving(None);
    }

    /// [`Self::capture_source_references`], as `leaving` is about to be
    /// remembered and removed: it may already be off its zone's list.
    fn capture_references_leaving(&mut self, leaving: Option<ObjectId>) {
        self.capture_exile_links(leaving);
        self.capture_stack_references();
    }

    /// The host each exiled card is linked to (CR 610.3), for the cards
    /// whose link is not remembered yet.
    fn capture_exile_links(&mut self, leaving: Option<ObjectId>) {
        // The exile zones' lists, not a walk of the whole arena: this runs
        // on every zone change, and on a board of thousands of permanents
        // the walk was most of a zone change. The lists hold exactly the
        // objects whose zone is exile, but for the one object a departure
        // takes off its list before remembering it (`sba::eliminate_player`,
        // a token ceasing in exile), which is why `leaving` is walked too.
        // Debug builds check that here, on every zone change of every test.
        debug_assert!(
            self.exiled_lists_hold_every_exiled_object(leaving),
            "an object in exile is missing from its exile zone's list, or one listed is not in exile"
        );
        for seat in 0..=self.players.len() {
            // The extra pass is `leaving`; visiting it twice is harmless,
            // the link is kept once.
            let ids: &[ObjectId] = if seat < self.players.len() {
                self.zones
                    .list(ZoneLocation::Exile(baylee_core::ids::PlayerId::new(
                        seat as u8,
                    )))
            } else {
                leaving.as_slice()
            };
            for &id in ids {
                let Some(card) = self.arena.get(id).filter(|o| o.zone == Zone::Exile) else {
                    continue;
                };
                let card_ref = identity(card);
                if let Some(host) = card.riders.iter().find_map(|r| match r {
                    Rider::Linked { host, .. } => Some(*host),
                    _ => None,
                }) && !self.source_memory.linked.contains_key(&card_ref)
                    && let Some(host_ref) = self.source_identity(host)
                {
                    self.source_memory.linked.insert(card_ref, host_ref);
                }
            }
        }
    }

    /// What every object on the stack refers to, by slot.
    #[allow(clippy::too_many_lines)]
    fn capture_stack_references(&mut self) {
        let stack_len = self.zones.list(ZoneLocation::Stack).len();
        let has_stack_mem = !self.source_memory.stack.is_empty();
        let mut slots = Vec::new();
        for idx in 0..stack_len {
            let id = self.zones.list(ZoneLocation::Stack)[idx];
            let slot_idx = id.slot() as usize;
            let Some(obj) = self.object(id) else { continue };
            let stamp = obj.version.wrapping_add(1);
            if has_stack_mem
                && self.source_memory.cache.stack_clean.get(slot_idx).copied() == Some(stamp)
            {
                continue;
            }
            let holder = identity(obj);
            let mut refs = self
                .source_memory
                .stack
                .get(&holder)
                .map_or_else(BTreeMap::new, |arc| (**arc).clone());
            slots.clear();
            slots.extend(delayed_object_slots(obj));
            if let Some(ability) = obj.ability {
                let version = obj.riders.iter().find_map(|r| match r {
                    Rider::AbilitySourceVersion(v) => Some(*v),
                    _ => None,
                });
                slots.push((Slot::Source, ability.source, version));
            }
            if let Some(grantor) = obj.riders.iter().find_map(|r| match r {
                Rider::GrantedSource(reference) => Some(*reference),
                _ => None,
            }) {
                slots.push((Slot::GrantedSource, grantor.object, Some(grantor.version)));
            }
            if let Some(event) = obj.event_object {
                let version = obj.riders.iter().find_map(|r| match r {
                    Rider::EventObjectIdentity(v, _) => Some(*v),
                    _ => None,
                });
                slots.push((Slot::Event, event, version));
            }
            if let Some(host) = obj.riders.iter().find_map(|r| match r {
                Rider::SourceAttachmentLki(id) => Some(*id),
                _ => None,
            }) {
                let version = obj.riders.iter().find_map(|r| match r {
                    Rider::SourceAttachmentVersion(v) => Some(*v),
                    _ => None,
                });
                slots.push((Slot::Attachment, host, version));
            }
            for (i, &target) in obj.targets.iter().enumerate() {
                slots.push((
                    Slot::Target(u32::try_from(i).expect("target index")),
                    target,
                    None,
                ));
            }
            {
                for (i, &target) in obj.second_targets().iter().enumerate() {
                    slots.push((
                        Slot::Second(u32::try_from(i).expect("target index")),
                        target,
                        None,
                    ));
                }
                for (g, inst) in obj.extra_target_instances().iter().enumerate() {
                    let group = u32::try_from(g).expect("extra target group");
                    for (i, &target) in inst.targets.iter().enumerate() {
                        slots.push((
                            Slot::Extra(group, u32::try_from(i).expect("target index")),
                            target,
                            None,
                        ));
                    }
                }
            }
            if let Some((id, version)) = obj.paid.as_ref().and_then(|p| p.tapped) {
                slots.push((Slot::Tapped, id, Some(version)));
            }
            if let Some((id, version)) = obj.paid.as_ref().and_then(|p| p.sacrificed) {
                slots.push((Slot::Sacrificed, id, Some(version)));
            }
            if let Some((id, version)) = obj.paid.as_ref().and_then(|p| p.returned) {
                slots.push((Slot::Returned, id, Some(version)));
            }
            if let Some(paid) = &obj.paid {
                for (i, reference) in paid.discarded.iter().enumerate() {
                    slots.push((
                        Slot::Discarded(u32::try_from(i).expect("discard index")),
                        reference.object,
                        Some(reference.version),
                    ));
                }
            }
            refs.retain(|slot, _| {
                matches!(slot, Slot::Linked(_) | Slot::MovedSource)
                    || slots.iter().any(|(s, _, _)| s == slot)
            });
            for &(slot, object, version) in &slots {
                let reference = version
                    .map(|version| DamageSourceRef { object, version })
                    .or_else(|| refs.get(&slot).copied().filter(|r| r.object == object))
                    .or_else(|| self.source_identity(object));
                if let Some(reference) = reference {
                    refs.insert(slot, reference);
                }
            }
            self.source_memory
                .stack
                .insert(holder, std::sync::Arc::new(refs));
            if self.source_memory.cache.stack_clean.len() <= slot_idx {
                self.source_memory.cache.stack_clean.resize(slot_idx + 1, 0);
            }
            self.source_memory.cache.stack_clean[slot_idx] = stamp;
        }
        for (id, shares) in &self.divided {
            if let Some(obj) = self.arena.get(*id).filter(|o| o.zone == Zone::Stack) {
                self.source_memory
                    .divisions
                    .insert(identity(obj), shares.clone());
            }
        }
        for effect in self.effects.iter().filter(|e| is_prevention(&e.modifier)) {
            if let Some(source) = effect.source
                && !self.source_memory.effects.contains_key(&effect.id)
                && let Some(reference) = self.source_identity(source)
            {
                self.source_memory.effects.insert(effect.id, reference);
            }
        }
    }

    pub(crate) fn remember_link(&mut self, card: ObjectId, source: DamageSourceRef) {
        if let Some(card) = self.source_identity(card) {
            self.source_memory.linked.insert(card, source);
        }
    }

    /// The destination actually recorded by this source's own departure trigger.
    /// CR 400.7e grants lookup of that version, never the current arena occupant.
    pub(crate) fn own_departure_successor(&self, holder: ObjectId) -> Option<DamageSourceRef> {
        let obj = self.object(holder)?;
        let source = obj.ability?.source;
        if obj.event_object != Some(source)
            || !obj
                .riders
                .iter()
                .any(|r| matches!(r, Rider::EventDeparture(..)))
        {
            return None;
        }
        let old = obj.riders.iter().find_map(|r| match r {
            Rider::AbilitySourceVersion(v) => Some(*v),
            _ => None,
        })?;
        let version = obj.riders.iter().find_map(|r| match r {
            Rider::EventObjectIdentity(v, _) => Some(*v),
            _ => None,
        })?;
        // Both identities came from the trigger's recorded departure. The
        // arithmetic checks that association; it never infers a current one.
        if old.checked_add(1) != Some(version) {
            return None;
        }
        let reference = DamageSourceRef {
            object: source,
            version,
        };
        self.source_object(reference)
            .filter(|object| !object.zone.is_hidden_by_default())
            .map(|_| reference)
    }

    pub(crate) fn capture_rule_references(&mut self, lookup: &impl crate::state::CardLookup) {
        use baylee_cards_dsl::AbilityDef as A;
        let stack_len = self.zones.list(ZoneLocation::Stack).len();
        let has_stack_mem = !self.source_memory.stack.is_empty();
        let mut work = Vec::new();
        for idx in 0..stack_len {
            let id = self.zones.list(ZoneLocation::Stack)[idx];
            let slot_idx = id.slot() as usize;
            let Some(obj) = self.object(id) else { continue };
            let stamp = obj.version.wrapping_add(1);
            if has_stack_mem
                && self.source_memory.cache.rules_clean.get(slot_idx).copied() == Some(stamp)
            {
                continue;
            }
            let start_work = work.len();
            for (index, ability) in obj.printed_abilities(lookup).iter().enumerate() {
                if obj
                    .ability
                    .is_some_and(|loc| usize::try_from(loc.index).ok() != Some(index))
                {
                    continue;
                }
                match ability {
                    A::Spell { effects, .. }
                    | A::Activated { effects, .. }
                    | A::ActivatedConditional { effects, .. }
                    | A::Triggered { effects, .. }
                    | A::Loyalty { effects, .. }
                    | A::SagaChapter { effects, .. } => {
                        work.push((id, slot_idx, stamp, *effects));
                    }
                    A::ModalSpell { modes, .. }
                    | A::Modal { modes, .. }
                    | A::ModalTriggered { modes, .. }
                    | A::ModalActivated { modes, .. } => {
                        let repeated = obj.repeated_modes_mask();
                        for (index, mode) in modes.iter().enumerate() {
                            if obj.mode_index == u8::try_from(index).ok()
                                || (index < 8 && (obj.modes | repeated) & (1 << index) != 0)
                            {
                                work.push((id, slot_idx, stamp, mode.effects));
                            }
                        }
                    }
                    _ => {}
                }
            }
            if work.len() == start_work {
                if self.source_memory.cache.rules_clean.len() <= slot_idx {
                    self.source_memory.cache.rules_clean.resize(slot_idx + 1, 0);
                }
                self.source_memory.cache.rules_clean[slot_idx] = stamp;
            }
        }
        let mut dynamic_blocked_slot = usize::MAX;
        for (id, slot_idx, stamp, effects) in work {
            if self.capture_linked_references(id, effects) {
                dynamic_blocked_slot = slot_idx;
                if let Some(entry) = self.source_memory.cache.rules_clean.get_mut(slot_idx) {
                    *entry = 0;
                }
            } else if dynamic_blocked_slot != slot_idx {
                if self.source_memory.cache.rules_clean.len() <= slot_idx {
                    self.source_memory.cache.rules_clean.resize(slot_idx + 1, 0);
                }
                self.source_memory.cache.rules_clean[slot_idx] = stamp;
            }
        }
        self.capture_source_references();
    }

    pub(crate) fn capture_linked_references(
        &mut self,
        holder: ObjectId,
        effects: &'static [baylee_cards_dsl::Effect],
    ) -> bool {
        use baylee_cards_dsl::Effect;
        if (event_readers::refers_to_event(effects)
            || (subject_readers::moves_subject(effects)
                && self.own_departure_successor(holder).is_some()))
            && let Some(holder) = self.source_identity(holder)
        {
            self.source_memory.event_readers.insert(holder);
        }
        if let Some(obj) = self.object(holder)
            && subject_readers::refers_to_subject(effects, obj.target_req().is_none())
            && let Some(subject) = obj.paid.as_ref().and_then(|p| p.source_after_cost)
            && let Some(holder) = self.source_identity(holder)
        {
            std::sync::Arc::make_mut(self.source_memory.stack.entry(holder).or_default())
                .insert(Slot::MovedSource, subject);
        }
        let mut refers = false;
        Effect::walk(effects, &mut 0, &mut |effect| {
            refers |= matches!(
                effect,
                Effect::ReturnLinkedToBattlefield
                    | Effect::ReturnChosenLinkedToBattlefield { .. }
                    | Effect::CreateTokenFromLinked { .. }
            );
        });
        if !refers {
            return false;
        }
        self.capture_source_references();
        let Some(holder) = self.source_identity(holder) else {
            return true;
        };
        let Some(source) = self
            .source_memory
            .stack
            .get(&holder)
            .and_then(|refs| refs.get(&Slot::Source))
            .copied()
        else {
            return true;
        };
        let linked: Vec<_> =
            self.arena
                .iter()
                .filter_map(|(_, obj)| {
                    (obj.zone == Zone::Exile
                        && self.source_memory.linked.get(&identity(obj)) == Some(&source)
                        && obj.riders.iter().any(
                            |r| matches!(r, Rider::Linked { host, .. } if *host == source.object),
                        ))
                    .then_some(identity(obj))
                })
                .collect();
        let refs = std::sync::Arc::make_mut(self.source_memory.stack.entry(holder).or_default());
        for (index, reference) in linked.into_iter().enumerate() {
            refs.entry(Slot::Linked(u32::try_from(index).expect("linked index")))
                .or_insert(reference);
        }
        true
    }

    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn recorded_stack_target(
        &self,
        holder: ObjectId,
        index: u32,
    ) -> Option<DamageSourceRef> {
        self.recorded_target_reference(holder, false, index)
    }

    /// Exact object announced for one slot of a stack object's target group.
    #[must_use]
    pub fn recorded_target_reference(
        &self,
        holder: ObjectId,
        second: bool,
        index: u32,
    ) -> Option<DamageSourceRef> {
        let slot = if second {
            Slot::Second(index)
        } else {
            Slot::Target(index)
        };
        self.source_identity(holder)
            .and_then(|r| self.source_memory.stack.get(&r))
            .and_then(|refs| refs.get(&slot))
            .copied()
    }

    /// Exact object announced for one slot of an extra target group (`2 + group`).
    #[must_use]
    pub fn recorded_extra_target_reference(
        &self,
        holder: ObjectId,
        group: u32,
        index: u32,
    ) -> Option<DamageSourceRef> {
        self.source_identity(holder)
            .and_then(|r| self.source_memory.stack.get(&r))
            .and_then(|refs| refs.get(&Slot::Extra(group, index)))
            .copied()
    }

    /// Read the chosen target identities of this exact spell, including retained LKI.
    pub(crate) fn spell_targets_affected(&self, spell: &GameObject, affected: ObjectId) -> bool {
        if spell.kind != crate::object::ObjectKind::Spell {
            return false;
        }
        let Some(affected_ref) = self.source_identity(affected) else {
            return false;
        };
        if let Some(refs) = self.source_memory.stack.get(&identity(spell)) {
            return refs.iter().any(|(slot, target)| {
                matches!(slot, Slot::Target(_) | Slot::Second(_) | Slot::Extra(..))
                    && *target == affected_ref
            });
        }
        // Projected spell during cast_wizard before stack reference binding (CR 601.2c/f).
        self.object(spell.id)
            .is_some_and(|live| live.zone != crate::zone::Zone::Stack)
            && (spell.targets.contains(&affected)
                || spell.second_targets().contains(&affected)
                || spell
                    .extra_target_instances()
                    .iter()
                    .any(|inst| inst.targets.contains(&affected)))
    }

    pub(crate) fn targets_current_object(&self, holder: ObjectId, target: ObjectId) -> bool {
        let Some(current) = self.source_identity(target) else {
            return false;
        };
        self.source_identity(holder)
            .and_then(|holder| self.source_memory.stack.get(&holder))
            .is_some_and(|refs| {
                refs.iter().any(|(slot, reference)| {
                    matches!(slot, Slot::Target(_) | Slot::Second(_) | Slot::Extra(..))
                        && *reference == current
                })
            })
    }

    #[allow(clippy::too_many_lines)] // exhaustive over every Rider variant
    pub(crate) fn copy_source_references(&mut self, original: DamageSourceRef, copy: ObjectId) {
        if self
            .source_object(original)
            .is_some_and(|object| object.kind == crate::object::ObjectKind::AbilityOnStack)
            && let Some(reference) = self.source_identity(copy)
        {
            self.text_changes
                .set(reference, self.text_changes.get(original));
        }

        self.capture_source_references();
        let Some(to) = self.source_identity(copy) else {
            return;
        };
        self.source_memory.invalidate_object(copy);
        if let Some(refs) = self.source_memory.stack.get(&original).cloned() {
            self.source_memory.stack.insert(to, refs);
        }
        if self.source_memory.event_readers.contains(&original) {
            self.source_memory.event_readers.insert(to);
        }

        let (
            was_bargained,
            was_prototyped,
            squad_paid,
            offspring_paid,
            casualty_paid,
            impending_paid,
            gift_recipient,
            was_fused,
            optional_cost_paid,
        ) = self
            .source_object(original)
            .filter(|object| object.kind == crate::object::ObjectKind::Spell)
            .map_or(
                (false, false, None, false, false, false, None, false, false),
                |object| {
                    (
                        object.riders.contains(&crate::object::Rider::Bargained),
                        object.prototyped,
                        object.riders.iter().find_map(|r| match r {
                            crate::object::Rider::SquadPaid(n) => Some(*n),
                            _ => None,
                        }),
                        object.riders.contains(&crate::object::Rider::OffspringPaid),
                        object.riders.contains(&crate::object::Rider::CasualtyPaid),
                        object.riders.contains(&crate::object::Rider::ImpendingPaid),
                        object.riders.iter().find_map(|r| match r {
                            crate::object::Rider::GiftPromisedTo(p) => Some(*p),
                            _ => None,
                        }),
                        object.riders.contains(&crate::object::Rider::Fused),
                        object
                            .riders
                            .contains(&crate::object::Rider::OptionalCostPaid),
                    )
                },
            );
        if (was_bargained
            || was_prototyped
            || squad_paid.is_some()
            || offspring_paid
            || casualty_paid
            || impending_paid
            || gift_recipient.is_some()
            || was_fused
            || optional_cost_paid)
            && let Some(copied) = self.object_mut(copy)
        {
            if was_bargained && !copied.riders.contains(&crate::object::Rider::Bargained) {
                copied.riders.push(crate::object::Rider::Bargained);
            }
            if let Some(n) = squad_paid
                && !copied
                    .riders
                    .iter()
                    .any(|r| matches!(r, crate::object::Rider::SquadPaid(_)))
            {
                copied.riders.push(crate::object::Rider::SquadPaid(n));
            }
            if offspring_paid && !copied.riders.contains(&crate::object::Rider::OffspringPaid) {
                copied.riders.push(crate::object::Rider::OffspringPaid);
            }
            if casualty_paid && !copied.riders.contains(&crate::object::Rider::CasualtyPaid) {
                copied.riders.push(crate::object::Rider::CasualtyPaid);
            }
            if impending_paid && !copied.riders.contains(&crate::object::Rider::ImpendingPaid) {
                copied.riders.push(crate::object::Rider::ImpendingPaid);
            }
            if let Some(p) = gift_recipient
                && !copied
                    .riders
                    .iter()
                    .any(|r| matches!(r, crate::object::Rider::GiftPromisedTo(_)))
            {
                copied.riders.push(crate::object::Rider::GiftPromisedTo(p));
            }
            if was_fused && !copied.riders.contains(&crate::object::Rider::Fused) {
                copied.riders.push(crate::object::Rider::Fused);
            }
            if optional_cost_paid
                && !copied
                    .riders
                    .contains(&crate::object::Rider::OptionalCostPaid)
            {
                copied.riders.push(crate::object::Rider::OptionalCostPaid);
            }
            if was_prototyped {
                copied.prototyped = true;
            }
        }
        let extra_cast_riders: Vec<crate::object::Rider> = self
            .source_object(original)
            .map_or_else(Vec::new, |object| {
                object
                    .riders
                    .iter()
                    .copied()
                    .filter(|r| {
                        matches!(
                            r,
                            crate::object::Rider::ControlledSubtypeOnCast(_)
                                | crate::object::Rider::BeheldCostPower(_, _, _)
                        )
                    })
                    .collect()
            });
        if !extra_cast_riders.is_empty()
            && let Some(copied) = self.object_mut(copy)
        {
            for r in extra_cast_riders {
                if !copied.riders.contains(&r) {
                    copied.riders.push(r);
                }
            }
        }
    }

    pub(crate) fn capture_target_group(&self, objects: &[ObjectId]) -> Vec<DamageSourceRef> {
        objects
            .iter()
            .map(|&id| self.source_identity(id).expect("offered target exists"))
            .collect()
    }

    pub(crate) fn bind_target_references(&mut self, holder: ObjectId, targets: &TargetReferences) {
        let Some(holder_ref) = self.source_identity(holder) else {
            return;
        };
        self.source_memory.invalidate_object(holder);
        let refs =
            std::sync::Arc::make_mut(self.source_memory.stack.entry(holder_ref).or_default());
        refs.retain(|slot, _| !matches!(slot, Slot::Target(_) | Slot::Second(_) | Slot::Extra(..)));
        for (group, objects) in [(false, &targets.first), (true, &targets.second)] {
            for (index, &reference) in objects.iter().enumerate() {
                let index = u32::try_from(index).expect("target slot");
                refs.insert(
                    if group {
                        Slot::Second(index)
                    } else {
                        Slot::Target(index)
                    },
                    reference,
                );
            }
        }
        for (group, objects) in targets.extra.iter().enumerate() {
            let group = u32::try_from(group).expect("extra target group");
            for (index, &reference) in objects.iter().enumerate() {
                let index = u32::try_from(index).expect("target slot");
                refs.insert(Slot::Extra(group, index), reference);
            }
        }
    }

    /// Records the player group each target slot in `group` (`0` = first,
    /// `1` = second, `2 + i` = extra) was chosen for under
    /// [`baylee_cards_dsl::TargetConstraint::OnePerPlayer`].
    pub(crate) fn bind_one_per_player_groups(
        &mut self,
        holder: ObjectId,
        group: u8,
        groups: &[PlayerId],
    ) {
        let Some(holder_ref) = self.source_identity(holder) else {
            return;
        };
        self.source_memory
            .target_groups
            .retain(|&(h, g, _), _| !(h == holder_ref && g == group));
        for (index, &player) in groups.iter().enumerate() {
            let slot = u32::try_from(index).expect("target slot");
            self.source_memory
                .target_groups
                .insert((holder_ref, group, slot), player);
        }
    }

    /// Reads the player group recorded for `(holder, group, slot)` under
    /// [`baylee_cards_dsl::TargetConstraint::OnePerPlayer`].
    #[must_use]
    pub(crate) fn recorded_one_per_player_group(
        &self,
        holder: ObjectId,
        group: u8,
        slot: u32,
    ) -> Option<PlayerId> {
        let holder_ref = self.source_identity(holder)?;
        self.source_memory
            .target_groups
            .get(&(holder_ref, group, slot))
            .copied()
    }

    pub(crate) fn begin_permanent_resolution(&mut self, id: ObjectId) {
        self.remember_damage_source(id);
        if let Some(source) = self.source_identity(id) {
            self.source_memory.resolving.insert(source);
        }
    }

    pub(crate) fn delay_for_resolved_permanent(
        &mut self,
        spell: ObjectId,
        controller: PlayerId,
        effects: &'static [baylee_cards_dsl::Effect],
    ) {
        if let Some(spell) = self.source_identity(spell) {
            self.source_memory
                .on_resolution
                .insert(spell, (controller, effects));
        }
    }

    /// `spell` was cast while no sorcery could have been: what it becomes is
    /// sacrificed at the beginning of the next cleanup step.
    pub(crate) fn sacrifice_after_flash(&mut self, spell: ObjectId, caster: PlayerId) {
        if let Some(spell) = self.source_identity(spell) {
            self.source_memory
                .sacrificed_at_cleanup
                .insert(spell, caster);
        }
    }

    pub(crate) fn source_moved(&mut self, previous: DamageSourceRef) {
        if self
            .source_object(previous)
            .is_some_and(|o| o.zone == Zone::Stack)
        {
            // The active table is for current stack objects; the captured
            // division remains in SourceMemory for a later spell copy.
            self.divided.retain(|(id, _)| *id != previous.object);
        }
        if self.source_memory.resolving.remove(&previous) {
            self.resolved_source(previous);
        }
        if let Some((controller, effects)) = self.source_memory.on_resolution.remove(&previous)
            && let Some(permanent) = self.source_memory.resolved.get(&previous).copied()
        {
            self.delayed.push(crate::state::DelayedTrigger {
                controller,
                when: DelayedWhen::NextEndStep,
                action: DelayedAction::TriggerAbout {
                    source: previous.object,
                    source_version: previous.version,
                    effects,
                    // Dash defines this return instruction; its keyword
                    // rules contain no replaceable color or land words.
                    text: crate::text_changes::TextChangeMap::IDENTITY,
                    object: permanent.object,
                    version: permanent.version,
                    subject: None,
                },
            });
        }
        if let Some(controller) = self.source_memory.sacrificed_at_cleanup.remove(&previous)
            && let Some(permanent) = self.source_memory.resolved.get(&previous).copied()
        {
            static SACRIFICE: [baylee_cards_dsl::Effect; 1] =
                [baylee_cards_dsl::Effect::SacrificeObject {
                    target: baylee_cards_dsl::TargetSpec::EventObject,
                }];
            self.delayed.push(crate::state::DelayedTrigger {
                controller,
                when: DelayedWhen::NextCleanup,
                action: DelayedAction::TriggerAbout {
                    source: previous.object,
                    source_version: previous.version,
                    effects: &SACRIFICE,
                    text: crate::text_changes::TextChangeMap::IDENTITY,
                    object: permanent.object,
                    version: permanent.version,
                    subject: None,
                },
            });
        }
    }

    pub(crate) fn resolved_source(&mut self, spell: DamageSourceRef) {
        if let Some(permanent) = self.source_identity(spell.object)
            && self
                .object(spell.object)
                .is_some_and(|o| o.zone == Zone::Battlefield)
        {
            self.source_memory.resolved.insert(spell, permanent);
            self.text_changes.carry(spell, permanent);
        }
    }

    pub(crate) fn is_resolved_source(
        &self,
        spell: DamageSourceRef,
        permanent: DamageSourceRef,
    ) -> bool {
        self.source_memory.resolved.get(&spell) == Some(&permanent)
    }

    /// All eligibility is structural: retained snapshots alone never grant it.
    #[allow(
        clippy::too_many_lines,
        reason = "enumerate every live source-reference owner in one audit point"
    )]
    pub(crate) fn eligible_damage_sources(&mut self) -> BTreeSet<DamageSourceRef> {
        self.capture_source_references();
        let mut out = BTreeSet::new();
        for (_, obj) in self.arena.iter() {
            if is_public_damage_source(obj) {
                out.insert(identity(obj));
            }
        }
        for (holder, refs) in &self.source_memory.stack {
            if self
                .object(holder.object)
                .is_some_and(|o| o.zone == Zone::Stack && o.version == holder.version)
            {
                out.extend(refs.iter().filter_map(|(slot, reference)| {
                    (*slot != Slot::Event || self.source_memory.event_readers.contains(holder))
                        .then_some(*reference)
                }));
            }
        }
        for (_, shield, _) in self.shields.identified() {
            if let Shielded::Object(object, version) = shield.protects {
                out.insert(DamageSourceRef { object, version });
            }
            if let ShieldKind::AllFrom { source }
            | ShieldKind::AllFromWithLifeCondition { source, .. }
            | ShieldKind::NextFrom { source, .. }
            | ShieldKind::RedirectNextFrom { source, .. }
            | ShieldKind::RedirectSource { source, .. }
            | ShieldKind::ReflectNextSource { source, .. } = shield.kind
            {
                out.insert(DamageSourceRef {
                    object: source.id,
                    version: source.version,
                });
                if let Some(permanent) = self.source_memory.resolved.get(&DamageSourceRef {
                    object: source.id,
                    version: source.version,
                }) {
                    out.insert(*permanent);
                }
            }
            match shield.kind {
                ShieldKind::ReflectNextSource { reflection, .. } => {
                    out.insert(reflection);
                }
                ShieldKind::RedirectSource {
                    to: crate::prevention::RedirectDestination::Object(reference),
                    ..
                }
                | ShieldKind::RedirectCombat {
                    to: crate::prevention::RedirectDestination::Object(reference),
                    ..
                } => {
                    out.insert(reference);
                }
                _ => {}
            }
        }
        for effect in self.effects.iter().filter(|e| is_prevention(&e.modifier)) {
            if let EffectFilter::ObjectIs(object, version) = effect.filter {
                out.insert(DamageSourceRef { object, version });
            }
            if let Some(source) = self.source_memory.effects.get(&effect.id) {
                out.insert(*source);
            }
        }
        for player in &self.players {
            for mana in player
                .mana_pool
                .restricted()
                .iter()
                .chain(player.mana_pool.ridden())
            {
                if let Some(provenance) = self.restriction_info.get(&mana.restriction.0)
                    && let Some(version) = provenance.source_version
                {
                    out.insert(DamageSourceRef {
                        object: provenance.context.source,
                        version,
                    });
                }
            }
        }
        for replacement in &self.replacement_rules {
            if let Some(source) = self.source_identity(replacement.source) {
                out.insert(source);
            }
        }
        for delayed in &self.delayed {
            if let DelayedWhen::Observed { watch, .. }
            | DelayedWhen::ObservedGeneral { watch, .. }
            | DelayedWhen::OnEvent {
                watch: Some(watch), ..
            } = delayed.when
            {
                out.insert(watch);
            }
            if let DelayedWhen::DiesOrIsExiled { card, version, .. }
            | DelayedWhen::DiesThisTurn { card, version, .. }
            | DelayedWhen::DealtDamageThisTurn { card, version, .. }
            | DelayedWhen::LeavesBattlefield { card, version, .. }
            | DelayedWhen::LeavesBattlefieldThisTurn { card, version, .. }
            | DelayedWhen::LeavesBattlefieldOrUntaps { card, version, .. } = delayed.when
            {
                out.insert(DamageSourceRef {
                    object: card,
                    version,
                });
            }
            if let (DelayedWhen::PlayerLoses { .. }, DelayedAction::GeneralTrigger(spec)) =
                (delayed.when, &delayed.action)
            {
                out.extend(spec.related_objects.iter().copied());
            }
            delayed_references(&delayed.action, &mut out);
        }
        out
    }

    pub(crate) fn prune_damage_sources(&mut self) {
        let mut retained = self.eligible_damage_sources();
        // Presentation of a permission does not make its source eligible.
        for grant in &self.granted_actions {
            retained.insert(grant.offer.source);
            match grant.offer.effect {
                crate::choice::GrantedActionKind::PreventNextDamage {
                    target: baylee_core::ids::TargetRef::Object(reference),
                    ..
                }
                | crate::choice::GrantedActionKind::EndContinuousEffects { target: reference } => {
                    retained.insert(reference);
                }
                _ => {}
            }
        }
        // A referenced departed spell may itself refer to targets which are
        // copied by its surviving trigger. Retain this transitive closure.
        loop {
            let before = retained.len();
            for (holder, refs) in &self.source_memory.stack {
                if retained.contains(holder) {
                    retained.extend(refs.values().copied());
                }
            }
            if retained.len() == before {
                break;
            }
        }
        self.damage_sources
            .retain(|o| retained.contains(&identity(o)));
        self.source_memory.cache.damage_source_index.clear();
        for (idx, o) in self.damage_sources.iter().enumerate() {
            self.source_memory
                .cache
                .damage_source_index
                .insert(identity(o), idx);
        }
        self.source_memory.cache.damage_source_len = self.damage_sources.len();
        self.source_memory.stack.retain(|holder, _| {
            retained.contains(holder)
                || self
                    .arena
                    .get(holder.object)
                    .is_some_and(|o| o.zone == Zone::Stack && o.version == holder.version)
        });
        self.source_memory
            .event_readers
            .retain(|holder| self.source_memory.stack.contains_key(holder));
        self.source_memory
            .divisions
            .retain(|holder, _| self.source_memory.stack.contains_key(holder));
        self.source_memory
            .effects
            .retain(|id, _| self.effects.contains(*id));
        self.source_memory
            .resolved
            .retain(|spell, _| retained.contains(spell));
        self.source_memory.linked.retain(|card, _| {
            self.arena
                .get(card.object)
                .is_some_and(|o| o.zone == Zone::Exile && o.version == card.version)
        });
        self.effect_text_overrides.retain(|(id, _)| {
            self.effects.contains(*id) || self.ltb_trigger_grants.iter().any(|kept| kept.id == *id)
        });
        self.copy_snapshots
            .retain(|(id, _)| self.effects.contains(*id));
        // Wording provenance is a reader, not damage-source eligibility.
        // Keep departures until trigger collection has frozen their text.
        for (_, origin) in &self.effect_text_overrides {
            match origin {
                crate::text_changes::TextOrigin::Live(source)
                | crate::text_changes::TextOrigin::Ability { source, .. } => {
                    retained.insert(*source);
                }
                crate::text_changes::TextOrigin::Frozen(_) => {}
            }
        }
        retained.extend(
            self.ltb_versions
                .iter()
                .map(|&(object, version)| DamageSourceRef { object, version }),
        );
        retained.extend(self.ceased.iter().map(identity));
        self.text_changes.retain(|reference| {
            retained.contains(&reference)
                || self
                    .arena
                    .get(reference.object)
                    .is_some_and(|object| object.version == reference.version)
        });
    }
}

/// Public objects that can be chosen without a retained source reference.
fn is_public_damage_source(object: &GameObject) -> bool {
    if object.is_merged_component() {
        return false;
    }
    (object.zone == Zone::Battlefield && !object.status.contains(crate::object::Status::PHASED_OUT))
        || (object.zone == Zone::Stack && object.kind == ObjectKind::Spell)
        || (object.zone == Zone::Command
            && !object.status.contains(crate::object::Status::FACE_DOWN))
}

fn is_prevention(modifier: &Modifier) -> bool {
    matches!(
        modifier,
        Modifier::PreventDamageToIt
            | Modifier::PreventDamageFromIt
            | Modifier::PreventAllDamageFromIt
            | Modifier::PreventDamageToYouFrom(_)
            | Modifier::PreventCombatDamageFrom(_)
            | Modifier::PreventNoncombatDamageFrom(_)
            | Modifier::PreventNoncombatDamageToPlayers { .. }
            | Modifier::MultiplyDamageFrom { .. }
            | Modifier::AddDamageFrom { .. }
            | Modifier::PreventDamageFrom(_)
            | Modifier::PreventDamagePerSource { .. }
            | Modifier::PreventDamageToAffectedPerSource { .. }
            | Modifier::RedirectDamageToYou(_)
            | Modifier::CountersPreventDamage(_)
    )
}

fn general_trigger_references(
    spec: &crate::state::DelayedTriggerSpec,
    out: &mut BTreeSet<DamageSourceRef>,
) {
    out.insert(DamageSourceRef {
        object: spec.source,
        version: spec.source_version,
    });
    if let Some(rem) = spec.remembered {
        if let (Some(object), Some((version, _))) = (rem.object, rem.identity) {
            out.insert(DamageSourceRef { object, version });
        }
        if let Some(subject) = rem.subject {
            out.insert(subject);
        }
    }
}

/// Every incarnation a delayed action names; also what a forked simulation
/// checks for hidden cards (`GameState::audit_fork`).
#[allow(clippy::too_many_lines)]
pub(crate) fn delayed_references(action: &DelayedAction, out: &mut BTreeSet<DamageSourceRef>) {
    match *action {
        DelayedAction::RestrictAttacksForTurn { source, affected } => {
            out.insert(source);
            out.insert(affected);
        }
        DelayedAction::DrawStepLifeLoss { source, .. }
        | DelayedAction::PrintedTrigger { source, .. }
        | DelayedAction::RulesForTurn { source, .. } => {
            out.insert(source);
        }
        DelayedAction::ReturnExiledGroup {
            source,
            ref objects,
            ..
        } => {
            out.insert(source);
            out.extend(objects.iter().copied());
        }
        DelayedAction::FlickerformReturn {
            source,
            host,
            ref auras,
        } => {
            out.insert(source);
            out.insert(host);
            out.extend(auras.iter().copied());
        }
        DelayedAction::Trigger {
            source,
            source_version,
            ..
        } => {
            out.insert(DamageSourceRef {
                object: source,
                version: source_version,
            });
        }
        DelayedAction::TriggerAbout {
            source,
            source_version,
            object,
            version,
            ..
        } => {
            out.insert(DamageSourceRef {
                object: source,
                version: source_version,
            });
            out.insert(DamageSourceRef { object, version });
        }
        DelayedAction::GeneralTrigger(ref spec) => general_trigger_references(spec, out),
        DelayedAction::LinkedCounterCleanup {
            source: object,
            version,
            ..
        }
        | DelayedAction::CastFromExileWithoutPaying {
            card: object,
            version,
        }
        | DelayedAction::CastFreeOrBottom {
            card: object,
            version,
        }
        | DelayedAction::CastPaying {
            card: object,
            version,
            ..
        }
        | DelayedAction::CastWithMadness {
            card: object,
            version,
        }
        | DelayedAction::Transform {
            card: object,
            version,
            ..
        }
        | DelayedAction::Sacrifice {
            card: object,
            version,
        }
        | DelayedAction::ReturnToHandDuringUntap {
            card: object,
            version,
        }
        | DelayedAction::ReturnToBattlefield {
            card: object,
            version,
        }
        | DelayedAction::CastDiscovered {
            card: object,
            version,
        } => {
            out.insert(DamageSourceRef { object, version });
        }
        DelayedAction::AddMana {
            source,
            source_version,
            ..
        }
        | DelayedAction::AddManaAnyColor {
            source,
            source_version,
            ..
        } => {
            if source != ObjectId::NO_SOURCE {
                out.insert(DamageSourceRef {
                    object: source,
                    version: source_version,
                });
            }
        }
    }
}

pub(crate) fn options(
    state: &mut GameState,
    filter: &'static Filter,
    you: PlayerId,
    this: ObjectId,
) -> Vec<DamageSourceRef> {
    options_with_context(state, filter, you, crate::eval::live_context(state, this))
}

pub(crate) fn options_with_context(
    state: &mut GameState,
    filter: &'static Filter,
    you: PlayerId,
    context: crate::text_changes::RuleContext,
) -> Vec<DamageSourceRef> {
    options_with_choices(state, filter, you, context, None, None)
}

pub(crate) fn options_with_choices(
    state: &mut GameState,
    filter: &'static Filter,
    you: PlayerId,
    context: crate::text_changes::RuleContext,
    chosen_color: Option<baylee_core::mana::ManaColor>,
    chosen_subtype: Option<baylee_core::ids::SubtypeId>,
) -> Vec<DamageSourceRef> {
    state
        .eligible_damage_sources()
        .into_iter()
        .filter(|&source| {
            state.source_object(source).is_some_and(|obj| {
                crate::eval::matches_projected_with_choices(
                    filter,
                    state,
                    obj,
                    obj.characteristics(),
                    you,
                    context,
                    chosen_color,
                    chosen_subtype,
                )
            })
        })
        .collect()
}

#[cfg(test)]
mod tests;
