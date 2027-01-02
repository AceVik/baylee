//! Resolution-scoped remembered objects (`CR 400.7`, `CR 608.2c`, `CR 608.2h`)
//! for [`baylee_cards_dsl::Effect::CaptureAffected`] and
//! [`baylee_cards_dsl::Effect::ForEachRemembered`].

use std::sync::Arc;

use baylee_cards_dsl::{Amount, Effect, Filter};
use baylee_core::{
    ids::{DamageSourceRef, NameRef, ObjectId, PlayerId},
    types::TypeSet,
};

use super::{
    Pending, Resolution, matches_in_resolution, matches_in_resolution_with_chars, program, subjects,
};
use crate::{
    event::{Cause, DamageTarget, Departure, GameEvent},
    object::{Characteristics, GameObject},
    state::GameState,
    zone::Zone,
};

/// The nine traditional card types (`CR 205.2a`) compared by
/// [`Filter::SharesCardTypeWithRemembered`].
pub const PAPER_CARD_TYPES: TypeSet = TypeSet::ARTIFACT
    .union(TypeSet::CREATURE)
    .union(TypeSet::ENCHANTMENT)
    .union(TypeSet::INSTANT)
    .union(TypeSet::KINDRED)
    .union(TypeSet::LAND)
    .union(TypeSet::PLANESWALKER)
    .union(TypeSet::SORCERY)
    .union(TypeSet::BATTLE);

/// Frozen `CR 608.2h` characteristics of an object immediately before the
/// capturing instruction moved it, or as created/revealed/chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RememberedLki {
    /// Controller immediately before departure (or owner in non-battlefield zones).
    pub controller: PlayerId,
    /// Card or token owner (`CR 108.3`, `CR 111.2`).
    pub owner: PlayerId,
    /// Mana value (`CR 202.3`).
    pub mana_value: u32,
    /// Power when the object had one (`CR 208.3`).
    pub power: Option<i16>,
    /// Toughness when the object had one (`CR 208.3`).
    pub toughness: Option<i16>,
    /// Types on the object (`CR 205.2a`).
    pub card_types: TypeSet,
    /// Interned name (`CR 201.2`).
    pub name: NameRef,
}

impl RememberedLki {
    /// Capture live or off-battlefield CDA characteristics of `obj`.
    #[must_use]
    pub fn from_object(state: &GameState, obj: &GameObject) -> Self {
        let chars = obj.characteristics();
        let (power, toughness) = if let Some(baylee_cards_dsl::Modifier::SetPT(p, t)) =
            state.off_battlefield_pt_cda(obj)
        {
            (Some(p), Some(t))
        } else {
            (chars.power, chars.toughness)
        };
        let controller = if matches!(obj.zone, Zone::Battlefield | Zone::Stack) {
            obj.controller
        } else {
            obj.owner
        };
        Self {
            controller,
            owner: obj.owner,
            mana_value: chars.mana_value(),
            power,
            toughness,
            card_types: chars.types,
            name: chars.name,
        }
    }

    fn from_ltb(owner: PlayerId, controller: PlayerId, chars: &Characteristics) -> Self {
        Self {
            controller,
            owner,
            mana_value: chars.mana_value(),
            power: chars.power,
            toughness: chars.toughness,
            card_types: chars.types,
            name: chars.name,
        }
    }
}

/// One object remembered by [`Effect::CaptureAffected`]: its resulting/current
/// incarnation (`reference`, `CR 400.7`) plus its frozen pre-transition LKI
/// (`lki`, `CR 608.2h`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RememberedObject {
    /// Incarnation after `first` finished (or departed handle for a ceased token).
    pub reference: DamageSourceRef,
    /// Frozen pre-transition or live characteristics.
    pub lki: RememberedLki,
}

/// Execution phase of an active [`CaptureFrame`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(in crate::resolve) enum CapturePhase {
    /// `first` is running; reaching the sentinel harvests affected objects and
    /// transitions into `RunningThen`.
    RunningFirst {
        since_seq: u64,
        pre_lki: Vec<(ObjectId, RememberedLki)>,
        explicit_ids: Vec<ObjectId>,
        explicit_players: smallvec::SmallVec<[PlayerId; 4]>,
        initial_remembered_players_len: usize,
        explicit_empty: bool,
        saved_found: Vec<DamageSourceRef>,
    },
    /// `then` is running with `SubjectContext::remembered_objects` bound;
    /// reaching the sentinel restores `saved_remembered`.
    RunningThen,
}

/// Suspension- and nesting-safe scope frame for [`Effect::CaptureAffected`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(in crate::resolve) struct CaptureFrame {
    pub(crate) tail_from_end: usize,
    pub(crate) saved_remembered: Option<Arc<[RememberedObject]>>,
    pub(crate) saved_remembered_players: smallvec::SmallVec<[PlayerId; 4]>,
    pub(crate) phase: CapturePhase,
}

fn snapshot_pre_lki(state: &mut GameState, res: &Resolution) -> Vec<(ObjectId, RememberedLki)> {
    state.refresh_characteristics();
    let mut snap: Vec<(ObjectId, RememberedLki)> = Vec::new();
    let mut record = |id: ObjectId| {
        if let Some(obj) = state.object(id) {
            snap.push((id, RememberedLki::from_object(state, obj)));
        }
    };
    for id in state.battlefield_seen().collect::<Vec<_>>() {
        record(id);
    }
    for &id in state.zones.list(crate::zone::ZoneLocation::Stack) {
        record(id);
    }
    for &id in res
        .targets
        .iter()
        .chain(res.second_targets.iter())
        .chain(res.subject.third_targets().iter())
    {
        record(id);
    }
    snap.sort_by_key(|&(id, _)| id);
    snap.dedup_by_key(|&mut (id, _)| id);
    snap
}

fn push_unique(out: &mut Vec<ObjectId>, id: ObjectId) {
    if !out.contains(&id) {
        out.push(id);
    }
}

/// Record that a filtered selection effect (such as `Effect::PeekAndReveal` with
/// `max_pick > 0`) matched zero cards inside an enclosing `CaptureAffected::first`,
/// preventing journal `Revealed` fallback from capturing unpicked cards.
pub(super) fn note_captured_empty(res: &mut Resolution) {
    if let Some(CaptureFrame {
        phase: CapturePhase::RunningFirst { explicit_empty, .. },
        ..
    }) = res.subject.capture_frames.last_mut()
    {
        *explicit_empty = true;
    }
}

/// What an [`Effect::CaptureAffected`] around a lone [`Effect::Play`] has
/// written down: the cards played, and that nothing else counts.
///
/// "If you cast a spell this way" asks about the play alone, and between the
/// offer and the answer lie the costs: a creature sacrificed to pay for the
/// spell has changed zones too. An offer inside a longer instruction keeps
/// the journal's answer, as recorded games have it.
fn play_receipt(res: &mut Resolution) -> Option<(&mut Vec<ObjectId>, &mut bool)> {
    let frame = res.subject.capture_frames.last_mut()?;
    let at = res.effects.len().checked_sub(frame.tail_from_end + 1)?;
    let CapturePhase::RunningFirst {
        explicit_ids,
        explicit_empty,
        ..
    } = &mut frame.phase
    else {
        return None;
    };
    matches!(
        res.effects.get(at),
        Some(Effect::CaptureAffected {
            first: [Effect::Play { .. }],
            ..
        })
    )
    .then_some((explicit_ids, explicit_empty))
}

/// An offer to play begins: nothing has been played this way yet.
pub(super) fn open_play_receipt(res: &mut Resolution) {
    if let Some((_, empty)) = play_receipt(res) {
        *empty = true;
    }
}

/// `card` was played because of the offer that `res` made.
pub(super) fn note_played(res: &mut Resolution, card: ObjectId) {
    if let Some((played, _)) = play_receipt(res) {
        push_unique(played, card);
    }
}

pub(super) fn sync_state_remembered(state: &mut GameState, res: &Resolution) {
    state.resolution_remembered = res
        .subject
        .remembered_objects
        .as_ref()
        .map(|r| (res.source, Arc::clone(r)));
    state.resolution_remembered_players = if res.subject.remembered_players.is_empty() {
        None
    } else {
        Some((res.source, res.subject.remembered_players.clone()))
    };
}

fn exiled_and_found(
    state: &GameState,
    res: &Resolution,
    since: u64,
    found: &[ObjectId],
) -> Vec<ObjectId> {
    let mut cards = Vec::new();
    for entry in state
        .journal
        .entries()
        .iter()
        .filter(|e| e.seq > since && !e.aside)
    {
        if let GameEvent::ZoneChanged {
            object,
            from: Zone::Battlefield,
            to: Zone::Exile,
            cause: Cause::Effect,
            ..
        } = entry.event
            && res.targets.contains(&object)
            && state
                .object(object)
                .is_some_and(|o| o.zone == Zone::Exile && o.is_card())
        {
            push_unique(&mut cards, object);
        }
    }
    cards.extend_from_slice(found);
    cards
}

/// What every one of some instructions does, where they do one thing only.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Deed {
    Destruction,
    Damage,
}

/// "Destroyed this way" and "dealt damage this way" name what the
/// instruction did, not what came of it: a creature whose damage a shield
/// turned into counters was not dealt damage.
fn deed(effects: &[Effect]) -> Option<Deed> {
    let mut all = effects.iter().map(|effect| match effect {
        Effect::Destroy { .. }
        | Effect::DestroyTargetSlots { .. }
        | Effect::DestroyAll { .. }
        | Effect::DestroyAllOf { .. }
        | Effect::DestroyAllWithManaValue { .. }
        | Effect::DestroyRandom { .. }
        | Effect::DestroyTargetAndSameName { .. }
        | Effect::DestroyAllAttachedToTarget { .. } => Some(Deed::Destruction),
        Effect::DealDamage { .. }
        | Effect::DealDamageEach { .. }
        | Effect::DealDamageDivided { .. }
        | Effect::EventObjectDealsDamage { .. }
        | Effect::EventObjectDealsDamageEach { .. }
        | Effect::EventObjectDealsDamageEqualToPower { .. } => Some(Deed::Damage),
        Effect::WithSecondTarget(inner)
        | Effect::WithThirdTarget(inner)
        | Effect::WithAllTargets(inner)
        | Effect::Sequence(inner)
        | Effect::ForEachTarget { effects: inner }
        | Effect::ForEachMatching { effects: inner, .. } => deed(inner),
        _ => None,
    });
    let first = all.next()??;
    all.all(|other| other == Some(first)).then_some(first)
}

/// What the captured instructions did, read from the journal: the first kind
/// of change that happened at all, or the one kind they can make.
fn captured_ids(
    state: &GameState,
    res: &Resolution,
    since_seq: u64,
    first: &[Effect],
) -> Vec<ObjectId> {
    // COMPAT(rules_revision 6): below it what a rule moved beside the
    // instruction counted ([`crate::event::JournalEntry::aside`] is never
    // set there), and so did whatever changed where nothing was destroyed or
    // dealt damage.
    let only = (state.rules_revision >= 6).then(|| deed(first)).flatten();
    let entries = || {
        state.journal.entries().iter().filter(|entry| {
            entry.seq > since_seq && !entry.aside && !state.linked_returns.contains(&entry.seq)
        })
    };
    let mut ids: Vec<ObjectId> = Vec::new();
    if only != Some(Deed::Damage) {
        for entry in entries() {
            let GameEvent::ZoneChanged {
                object,
                from,
                cause,
                ..
            } = entry.event
            else {
                continue;
            };
            let counts = match only {
                Some(_) => from == Zone::Battlefield && matches!(cause, Cause::Destroy),
                None => matches!(
                    cause,
                    Cause::Effect | Cause::Destroy | Cause::Spell | Cause::Ability
                ),
            };
            if counts {
                push_unique(&mut ids, object);
            }
        }
        if only.is_some() {
            return ids;
        }
    }
    if only.is_none() {
        if ids.is_empty() {
            for entry in entries() {
                if let GameEvent::Revealed { cards, .. } = &entry.event {
                    for &card in cards {
                        push_unique(&mut ids, card);
                    }
                }
            }
        }
        if ids.is_empty() {
            for entry in entries() {
                if let GameEvent::ControllerChanged { object, .. } = entry.event {
                    push_unique(&mut ids, object);
                }
            }
        }
    }
    if ids.is_empty() {
        for entry in entries() {
            if let GameEvent::DamageDealt {
                target: DamageTarget::Object(object),
                amount,
                ..
            } = entry.event
                && amount > 0
            {
                push_unique(&mut ids, object);
            }
        }
    }
    if only.is_some() {
        return ids;
    }
    if ids.is_empty() {
        for entry in entries() {
            if let GameEvent::ObjectTapped { object, cause } = entry.event
                && matches!(cause, Cause::Effect | Cause::Spell | Cause::Ability)
            {
                push_unique(&mut ids, object);
            }
        }
    }
    if ids.is_empty() {
        for entry in entries() {
            if let GameEvent::CounterChanged {
                object, old, new, ..
            } = entry.event
                && new > old
            {
                push_unique(&mut ids, object);
            }
        }
    }
    if ids.is_empty() {
        for &r in &res.subject.found {
            push_unique(&mut ids, r.object);
        }
    }
    ids
}

fn departures_since(state: &GameState, since_seq: u64) -> Vec<(ObjectId, Departure)> {
    let mut departures = Vec::new();
    for entry in state.journal.entries().iter().filter(|e| e.seq > since_seq) {
        if let GameEvent::ZoneChanged { object, .. } = entry.event
            && let Some(dep) = entry.departure.as_deref()
        {
            departures.push((object, dep.clone()));
        }
    }
    departures
}

#[allow(clippy::too_many_arguments)]
fn harvest_captured(
    state: &mut GameState,
    res: &mut Resolution,
    since_seq: u64,
    pre_lki: &[(ObjectId, RememberedLki)],
    explicit_ids: &[ObjectId],
    explicit_players: &[PlayerId],
    initial_remembered_players_len: usize,
    explicit_empty: bool,
    saved_found: Vec<DamageSourceRef>,
    first: &[Effect],
) -> (Arc<[RememberedObject]>, smallvec::SmallVec<[PlayerId; 4]>) {
    state.refresh_characteristics();
    let mut ids: Vec<ObjectId> = Vec::new();
    let departures = departures_since(state, since_seq);

    // COMPAT(rules_revision 9): a private find that took nothing used
    // to count the cards put back on the bottom (Adventure Awaits).
    // Only the chosen card can count. A longer list may have other moves.
    let explicit_empty = explicit_empty
        || (state.rules_revision >= 9
            && explicit_ids.is_empty()
            && matches!(first, [Effect::LookAtTopFind { .. }]));
    // COMPAT(rules_revision 9): Sword of Hearth and Home used to blink
    // immediately. "Both cards" now includes the permanent exiled from
    // play and the library find. A card an Opposition Agent took from
    // the library was never one of those two.
    if state.rules_revision >= 9
        && matches!(
            first,
            [Effect::Exile { .. }, Effect::SearchAndReveal { .. }]
        )
    {
        ids = exiled_and_found(state, res, since_seq, explicit_ids);
    } else if explicit_ids.is_empty() && !explicit_empty {
        ids = captured_ids(state, res, since_seq, first);
    } else {
        let awaited: Vec<ObjectId> = res
            .subject
            .awaited_entries
            .extract_if(.., |id| explicit_ids.contains(id))
            .collect();
        for &id in explicit_ids {
            let entered = || {
                state.journal.entries().iter().any(|e| {
                    e.seq > since_seq
                        && matches!(
                            e.event,
                            GameEvent::ZoneChanged { object, to: Zone::Battlefield, .. }
                                if object == id
                        )
                })
            };
            if !awaited.contains(&id) || entered() {
                push_unique(&mut ids, id);
            }
        }
    }

    if res.subject.found.is_empty() && !saved_found.is_empty() {
        res.subject.found = saved_found;
    }

    let mut out: Vec<RememberedObject> = Vec::with_capacity(ids.len());
    for id in ids {
        let reference = state.source_identity(id).unwrap_or(DamageSourceRef {
            object: id,
            version: 0,
        });
        let lki = if let Ok(idx) = pre_lki.binary_search_by_key(&id, |&(oid, _)| oid) {
            pre_lki[idx].1
        } else if let Some((_, dep)) = departures.iter().rfind(|(oid, _)| *oid == id)
            && let Some(ltb_chars) = state.last_known_characteristics(id)
            && let Some(obj) = state.object_or_departed(id)
        {
            RememberedLki::from_ltb(obj.owner, dep.controller, ltb_chars)
        } else if let Some(obj) = state.object_or_departed(id) {
            let mut base = RememberedLki::from_object(state, obj);
            if let Some((_, dep)) = departures.iter().rfind(|(oid, _)| *oid == id) {
                base.controller = dep.controller;
                if base.card_types.contains(TypeSet::CREATURE) {
                    base.power = Some(dep.power);
                    base.toughness = Some(dep.toughness);
                }
            }
            base
        } else {
            continue;
        };
        out.push(RememberedObject { reference, lki });
    }
    let mut players: smallvec::SmallVec<[PlayerId; 4]> = smallvec::SmallVec::new();
    let added = res
        .subject
        .remembered_players
        .iter()
        .skip(initial_remembered_players_len);
    for &p in explicit_players.iter().chain(added) {
        if !players.contains(&p) {
            players.push(p);
        }
    }
    if players.is_empty() && !explicit_empty {
        for entry in state.journal.entries().iter().filter(|e| e.seq > since_seq) {
            if let GameEvent::DamageDealt {
                target: DamageTarget::Player(p),
                amount,
                ..
            } = entry.event
                && amount > 0
                && !players.contains(&p)
            {
                players.push(p);
            }
        }
    }
    (Arc::from(out), players)
}

/// Entry, transition, and exit handler for [`Effect::CaptureAffected`].
#[allow(clippy::too_many_lines)]
pub(super) fn exec_capture_affected(
    state: &mut GameState,
    res: &mut Resolution,
    first: &'static [Effect],
    then: &'static [Effect],
    op: Effect,
) -> Option<Pending> {
    let after_len = res.instructions_left();
    let top_matches = res
        .subject
        .capture_frames
        .last()
        .is_some_and(|frame| frame.tail_from_end == after_len);

    if top_matches {
        let is_running_first = matches!(
            res.subject.capture_frames.last().map(|f| &f.phase),
            Some(CapturePhase::RunningFirst { .. })
        );
        if is_running_first {
            let Some(CaptureFrame {
                tail_from_end,
                saved_remembered,
                saved_remembered_players,
                phase:
                    CapturePhase::RunningFirst {
                        since_seq,
                        pre_lki,
                        explicit_ids,
                        explicit_players,
                        initial_remembered_players_len,
                        explicit_empty,
                        saved_found,
                    },
            }) = res.subject.capture_frames.pop()
            else {
                unreachable!()
            };
            let (captured, captured_players) = harvest_captured(
                state,
                res,
                since_seq,
                &pre_lki,
                &explicit_ids,
                &explicit_players,
                initial_remembered_players_len,
                explicit_empty,
                saved_found,
                first,
            );
            res.subject.remembered_objects = Some(captured);
            res.subject.remembered_players = captured_players;
            sync_state_remembered(state, res);
            res.subject.capture_frames.push(CaptureFrame {
                tail_from_end,
                saved_remembered,
                saved_remembered_players,
                phase: CapturePhase::RunningThen,
            });
            let mut body = program(state, then);
            body.push(op);
            let next = res.pc + 1;
            res.effects.splice(next..next, body);
            return None;
        }
        let frame = res.subject.capture_frames.pop().expect("matched above");
        res.subject.remembered_objects = frame.saved_remembered;
        res.subject.remembered_players = frame.saved_remembered_players;
        sync_state_remembered(state, res);
        return None;
    }

    if then.is_empty() {
        if !first.is_empty() {
            let next = res.pc + 1;
            res.effects.splice(next..next, program(state, first));
        }
        return None;
    }

    if first.is_empty() {
        let empty: Arc<[RememberedObject]> = Arc::from(&[][..]);
        let saved_remembered = res.subject.remembered_objects.replace(empty);
        let saved_remembered_players = std::mem::take(&mut res.subject.remembered_players);
        sync_state_remembered(state, res);
        res.subject.capture_frames.push(CaptureFrame {
            tail_from_end: after_len,
            saved_remembered,
            saved_remembered_players,
            phase: CapturePhase::RunningThen,
        });
        let mut body = program(state, then);
        body.push(op);
        let next = res.pc + 1;
        res.effects.splice(next..next, body);
        return None;
    }

    let pre_lki = snapshot_pre_lki(state, res);
    let saved_found = std::mem::take(&mut res.subject.found);
    let since_seq = state.journal.last_seq();
    let initial_remembered_players_len = res.subject.remembered_players.len();
    res.subject.capture_frames.push(CaptureFrame {
        tail_from_end: after_len,
        saved_remembered: res.subject.remembered_objects.clone(),
        saved_remembered_players: res.subject.remembered_players.clone(),
        phase: CapturePhase::RunningFirst {
            since_seq,
            pre_lki,
            explicit_ids: Vec::new(),
            explicit_players: smallvec::SmallVec::new(),
            initial_remembered_players_len,
            explicit_empty: false,
            saved_found,
        },
    });
    let mut body = program(state, first);
    body.push(op);
    let next = res.pc + 1;
    res.effects.splice(next..next, body);
    None
}

/// Entry and exit handler for [`Effect::CaptureMatching`].
pub(super) fn exec_capture_matching(
    state: &mut GameState,
    res: &mut Resolution,
    filter: &'static Filter,
    then: &'static [Effect],
    op: Effect,
) -> Option<Pending> {
    let after_len = res.instructions_left();
    let top_matches = res
        .subject
        .capture_frames
        .last()
        .is_some_and(|frame| frame.tail_from_end == after_len);
    if top_matches {
        let frame = res.subject.capture_frames.pop().expect("matched above");
        res.subject.remembered_objects = frame.saved_remembered;
        res.subject.remembered_players = frame.saved_remembered_players;
        sync_state_remembered(state, res);
        return None;
    }
    if then.is_empty() {
        return None;
    }
    let you = res.controller;
    state.refresh_characteristics();
    let captured_vec: Vec<RememberedObject> = state
        .battlefield_seen()
        .filter_map(|id| {
            let obj = state.object(id)?;
            matches_in_resolution(filter, state, obj, you, res, None).then(|| RememberedObject {
                reference: DamageSourceRef {
                    object: id,
                    version: obj.version,
                },
                lki: RememberedLki::from_object(state, obj),
            })
        })
        .collect();
    let captured: Arc<[RememberedObject]> = Arc::from(captured_vec);
    let saved_remembered = res.subject.remembered_objects.replace(captured);
    let saved_remembered_players = res.subject.remembered_players.clone();
    sync_state_remembered(state, res);
    res.subject.capture_frames.push(CaptureFrame {
        tail_from_end: after_len,
        saved_remembered,
        saved_remembered_players,
        phase: CapturePhase::RunningThen,
    });
    let mut body = program(state, then);
    body.push(op);
    let next = res.pc + 1;
    res.effects.splice(next..next, body);
    None
}

/// Entry and exit handler for [`Effect::RememberTargetsThen`].
pub(super) fn exec_remember_targets_then(
    state: &mut GameState,
    res: &mut Resolution,
    then: &'static [Effect],
    op: Effect,
) -> Option<Pending> {
    let after_len = res.instructions_left();
    let top_matches = res
        .subject
        .capture_frames
        .last()
        .is_some_and(|frame| frame.tail_from_end == after_len);
    if top_matches {
        let frame = res.subject.capture_frames.pop().expect("matched above");
        res.subject.remembered_objects = frame.saved_remembered;
        res.subject.remembered_players = frame.saved_remembered_players;
        sync_state_remembered(state, res);
        return None;
    }
    if then.is_empty() {
        return None;
    }
    state.refresh_characteristics();
    let captured_vec: Vec<RememberedObject> = res
        .targets
        .iter()
        .filter_map(|&id| {
            let obj = state.object_or_departed(id)?;
            Some(RememberedObject {
                reference: DamageSourceRef {
                    object: id,
                    version: obj.version,
                },
                lki: RememberedLki::from_object(state, obj),
            })
        })
        .collect();
    let captured: Arc<[RememberedObject]> = Arc::from(captured_vec);
    let saved_remembered = res.subject.remembered_objects.replace(captured);
    let saved_remembered_players = res.subject.remembered_players.clone();
    if !res.target_players.is_empty() {
        res.subject.remembered_players = res.target_players.iter().collect();
    }
    sync_state_remembered(state, res);
    res.subject.capture_frames.push(CaptureFrame {
        tail_from_end: after_len,
        saved_remembered,
        saved_remembered_players,
        phase: CapturePhase::RunningThen,
    });
    let mut body = program(state, then);
    body.push(op);
    let next = res.pc + 1;
    res.effects.splice(next..next, body);
    None
}

pub(super) fn remembered_item_matches_filter(
    filter: &'static Filter,
    state: &GameState,
    res: &Resolution,
    rem: &RememberedObject,
) -> bool {
    if matches!(filter, Filter::Any) {
        return true;
    }
    let you = res.controller;
    if subjects::is_current(state, rem.reference)
        && let Some(obj) = state.object(rem.reference.object)
    {
        return matches_in_resolution(filter, state, obj, you, res, None);
    }
    let Some(obj) = state.object_or_departed(rem.reference.object) else {
        return false;
    };
    let mut chars = obj.characteristics().clone();
    chars.name = rem.lki.name;
    chars.types = rem.lki.card_types;
    chars.power = rem.lki.power;
    chars.toughness = rem.lki.toughness;
    match filter {
        Filter::ControlledByYou => rem.lki.controller == you,
        Filter::ControlledByOpponent => state.is_opponent(rem.lki.controller, you),
        Filter::ControlledBy(rel) => {
            super::players_of(*rel, state, you, res).contains(&rem.lki.controller)
        }
        _ => matches_in_resolution_with_chars(filter, state, obj, &chars, you, res, None),
    }
}

/// Entry and step-advance handler for [`Effect::ForEachRemembered`].
pub(super) fn exec_for_each_remembered(
    state: &mut GameState,
    res: &mut Resolution,
    filter: &'static Filter,
    effects: &'static [Effect],
    op: Effect,
) -> Option<Pending> {
    let after_len = res.instructions_left();
    let resuming = res
        .subject
        .repeat_frames
        .last()
        .is_some_and(|frame| frame.tail_from_end == after_len);
    if !resuming {
        if effects.is_empty() {
            return None;
        }
        let list = res.subject.remembered_objects.clone()?;
        let cap = super::immediate::REPEAT_CAP as usize;
        let mut steps: Vec<super::wave3_ops::RepeatStep> = list
            .iter()
            .copied()
            .filter(|rem| remembered_item_matches_filter(filter, state, res, rem))
            .take(cap)
            .map(super::wave3_ops::RepeatStep::Remembered)
            .collect();
        if steps.is_empty() {
            return None;
        }
        // COMPAT(rules_revision 9): owners answered one yes/no question
        // per attacker and each answer moved that permanent immediately.
        if state.rules_revision >= 9
            && matches!(
                effects,
                [Effect::OwnerPutsOnTopOrBottom {
                    target: baylee_cards_dsl::TargetSpec::EventObject
                }]
            )
        {
            return super::library_ends::begin(state, res, &steps);
        }
        // COMPAT(rules_revision 9): earlier returns entered one at a time,
        // so a Clone could copy a creature returning alongside it.
        if state.rules_revision >= 9
            && steps.len() > 1
            && super::reanimation::return_remembered(state, res, effects, &steps)
        {
            return None;
        }
        // COMPAT(rules_revision 9): a separate creation for each exiled card.
        if state.rules_revision >= 9
            && steps.len() > 1
            && let Some(copies) = super::tokens::copy_iteration(effects)
        {
            let originals = steps.iter().filter_map(|step| match step {
                super::wave3_ops::RepeatStep::Remembered(rem) => {
                    Some((rem.reference, rem.lki.controller))
                }
                _ => None,
            });
            return copies.create(state, res, originals);
        }
        // COMPAT(rules_revision 10): a separate creation for each permanent.
        if state.rules_revision >= 10 && steps.len() > 1 {
            let controllers = steps.iter().filter_map(|step| match step {
                super::wave3_ops::RepeatStep::Remembered(permanent) => {
                    Some(permanent.lki.controller)
                }
                _ => None,
            });
            if super::tokens::create_for_each(state, res, effects, controllers) {
                return None;
            }
        }
        steps.reverse();
        res.subject
            .repeat_frames
            .push(super::wave3_ops::RepeatFrame {
                tail_from_end: after_len,
                steps: super::wave3_ops::RepeatSteps::Items(steps),
                saved_event_object: res.event_object,
                saved_event_identity: res.subject.event_identity(),
                saved_event_player: res.subject.event_player(),
            });
    }
    super::wave3_ops::advance_repeat_frame(state, res, effects, op)
}

/// Evaluate one of the four `Remembered` [`Filter`] variants against `obj` / `chars`.
#[must_use]
pub(crate) fn matches_remembered_filter(
    filter: &Filter,
    state: &GameState,
    obj: &GameObject,
    chars: &Characteristics,
    remembered: Option<&[RememberedObject]>,
) -> bool {
    let is_rem = !obj.status.contains(crate::object::Status::PHASED_OUT)
        && remembered.is_some_and(|list| {
            list.iter()
                .any(|r| r.reference.object == obj.id && r.reference.version == obj.version)
        });
    match filter {
        Filter::IsRemembered => is_rem,
        Filter::NotRemembered => !is_rem,
        Filter::SharesCardTypeWithRemembered => {
            let my_types = chars.types.intersection(PAPER_CARD_TYPES);
            !my_types.is_empty()
                && remembered.is_some_and(|list| {
                    list.iter()
                        .any(|r| r.lki.card_types.intersection(my_types) != TypeSet::EMPTY)
                })
        }
        Filter::SharesNameWithRemembered => {
            !state.names.get(chars.name).is_empty()
                && remembered.is_some_and(|list| {
                    list.iter().any(|r| {
                        r.lki.name == chars.name && !state.names.get(r.lki.name).is_empty()
                    })
                })
        }
        _ => unreachable!("non-remembered filter routed to matches_remembered_filter"),
    }
}

/// Evaluate one of the four `Remembered*` [`Amount`] variants (`CR 107.1b`, `CR 608.2h`).
#[must_use]
pub(crate) fn remembered_amount(amount: &Amount, remembered: Option<&[RememberedObject]>) -> u32 {
    let Some(list) = remembered else {
        return 0;
    };
    match amount {
        Amount::RememberedCount => u32::try_from(list.len()).unwrap_or(u32::MAX),
        Amount::RememberedManaValue => list
            .iter()
            .fold(0_u32, |acc, r| acc.saturating_add(r.lki.mana_value)),
        Amount::RememberedPower => {
            let sum: i64 = list
                .iter()
                .map(|r| i64::from(r.lki.power.unwrap_or(0)))
                .sum();
            u32::try_from(sum.max(0)).unwrap_or(u32::MAX)
        }
        Amount::RememberedToughness => {
            let sum: i64 = list
                .iter()
                .map(|r| i64::from(r.lki.toughness.unwrap_or(0)))
                .sum();
            u32::try_from(sum.max(0)).unwrap_or(u32::MAX)
        }
        _ => 0,
    }
}

/// Deduplicated seats of [`baylee_cards_dsl::PlayerRel::RememberedController`]
/// still in the game (`CR 608.2h`, `CR 800.4a`).
#[must_use]
pub(crate) fn remembered_controllers(
    state: &GameState,
    remembered: Option<&[RememberedObject]>,
) -> Vec<PlayerId> {
    let Some(list) = remembered else {
        return Vec::new();
    };
    let mut out: Vec<PlayerId> = Vec::new();
    for r in list {
        let p = r.lki.controller;
        if !state.has_left(p) && !out.contains(&p) {
            out.push(p);
        }
    }
    out
}

/// Deduplicated seats of [`baylee_cards_dsl::PlayerRel::RememberedOwner`]
/// still in the game (`CR 108.3`, `CR 608.2h`, `CR 800.4a`).
#[must_use]
pub(crate) fn remembered_owners(
    state: &GameState,
    remembered: Option<&[RememberedObject]>,
) -> Vec<PlayerId> {
    let Some(list) = remembered else {
        return Vec::new();
    };
    let mut out: Vec<PlayerId> = Vec::new();
    for r in list {
        let p = r.lki.owner;
        if !state.has_left(p) && !out.contains(&p) {
            out.push(p);
        }
    }
    out
}

/// The remembered players who are opponents of `you`.
pub(crate) fn remembered_opponents(
    state: &GameState,
    players: &[PlayerId],
    you: PlayerId,
) -> Vec<PlayerId> {
    let mut out = remembered_players_live(state, players);
    out.retain(|&p| state.is_opponent(p, you));
    out
}

/// The players still in the game whom the memory does not name.
pub(crate) fn unremembered_players(state: &GameState, players: &[PlayerId]) -> Vec<PlayerId> {
    state
        .players
        .iter()
        .map(|p| p.id)
        .filter(|&p| !state.has_left(p) && !players.contains(&p))
        .collect()
}

/// Deduplicated living seats of [`baylee_cards_dsl::PlayerRel::RememberedPlayer`]
/// (`CR 800.4a`).
#[must_use]
pub(crate) fn remembered_players_live(state: &GameState, players: &[PlayerId]) -> Vec<PlayerId> {
    let mut out: Vec<PlayerId> = Vec::new();
    for &p in players {
        if !state.has_left(p) && !out.contains(&p) {
            out.push(p);
        }
    }
    out
}
