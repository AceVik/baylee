//! Triggers about single counters, cards milled, attachments that come on
//! and off, and creatures that crew: what is journaled for them, only while
//! something watches, and how often an event sets one off.

use super::lane_triggers::names;
use crate::event::{DamageTarget, GameEvent, JournalEntry};
use crate::state::GameState;
use crate::text_changes::RuleContext;
use crate::zone::Zone;
use baylee_cards_dsl::{CounterKind, Filter, KeywordAction, MilledOnce, Trigger};
use baylee_core::ids::{DamageSourceRef, ObjectId, PlayerId};

/// How often `event` sets off one of this module's triggers.
pub(super) fn hits(
    trigger: &Trigger,
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> u32 {
    let is = |filter: &Filter, object: DamageSourceRef| {
        state
            .source_object(object)
            .is_some_and(|o| crate::eval::matches_with_context(filter, state, o, you, context))
    };
    match (trigger, event) {
        (
            Trigger::CounterPut { by, kind, filter },
            GameEvent::CounterChanged {
                object,
                version,
                by: Some(placer),
                kind: put,
                old,
                new,
                ..
            },
        ) if kind.is_none_or(|kind| kind == *put)
            && names(*by, *placer, state, you, context)
            && is(filter, reference(*object, *version)) =>
        {
            u32::from(new.saturating_sub(*old))
        }
        (Trigger::CountersPutTogether { .. }, GameEvent::CounterChanged { .. }) => {
            u32::from(counters_put_together(trigger, event, batch, state, you, context).is_some())
        }
        (Trigger::CardsMilled { once, .. }, GameEvent::Milled { .. }) => {
            match (
                once,
                cards_milled(trigger, event, batch, state, you, context),
            ) {
                (MilledOnce::Card, Some(cards)) => cards,
                (_, cards) => u32::from(cards.is_some()),
            }
        }
        (
            Trigger::AttachmentChanges {
                attachment,
                to,
                apart,
            },
            GameEvent::AttachmentChanged {
                attachment: it,
                host,
                apart: left,
            },
        ) => u32::from(apart == left && is(attachment, *it) && is(to, *host)),
        (
            Trigger::Crews {
                crew,
                vehicles,
                mounts,
                in_your_main_phase,
            },
            GameEvent::Crewed {
                crew: by, saddle, ..
            },
        ) => {
            let now = !in_your_main_phase
                || state.turn.active == you
                    && matches!(
                        state.turn.phase,
                        crate::turn::Phase::FirstMain | crate::turn::Phase::SecondMain
                    );
            u32::from(now && if *saddle { *mounts } else { *vehicles } && is(crew, *by))
        }
        _ => 0,
    }
}

/// "That many" of this module's triggers.
pub(super) fn amount(
    trigger: &Trigger,
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> Option<u32> {
    match trigger {
        Trigger::CountersPutTogether { .. } => {
            counters_put_together(trigger, event, batch, state, you, context)
        }
        Trigger::CardsMilled { .. } => cards_milled(trigger, event, batch, state, you, context),
        Trigger::PlayerGetsCounters { .. } => match event {
            GameEvent::PlayerCountersChanged { old, new, .. } => {
                Some(u32::from(new.saturating_sub(*old)))
            }
            _ => None,
        },
        _ => None,
    }
}

const fn reference(object: ObjectId, version: u32) -> DamageSourceRef {
    DamageSourceRef { object, version }
}

/// How many counters the instruction `event` belongs to puts on permanents
/// the trigger is about, or nothing where `event` is not its first such row.
/// The rows of one instruction follow each other with nothing but counters
/// in between; the same kind on the same permanent again is the next one.
fn counters_put_together(
    trigger: &Trigger,
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> Option<u32> {
    let Trigger::CountersPutTogether { by, kind, filter } = trigger else {
        return None;
    };
    let at = super::event_groups::index_of_event(event, batch)?;
    let start = batch[..at]
        .iter()
        .rposition(|entry| !matches!(entry.event, GameEvent::CounterChanged { .. }))
        .map_or(0, |before| before + 1);
    let mut seen: smallvec::SmallVec<[(ObjectId, CounterKind); 8]> = smallvec::SmallVec::new();
    let mut first = None;
    let mut sum = 0_u32;
    for (index, entry) in batch.iter().enumerate().skip(start) {
        let GameEvent::CounterChanged {
            object,
            version,
            by: placer,
            kind: put,
            old,
            new,
            ..
        } = entry.event
        else {
            break;
        };
        let Some(placer) = placer.filter(|_| new > old) else {
            continue;
        };
        if seen.contains(&(object, put)) {
            if index > at {
                break;
            }
            seen.clear();
            first = None;
            sum = 0;
        }
        seen.push((object, put));
        if kind.is_none_or(|kind| kind == put)
            && names(*by, placer, state, you, context)
            && state
                .source_object(reference(object, version))
                .is_some_and(|o| crate::eval::matches_with_context(filter, state, o, you, context))
        {
            first.get_or_insert(index);
            sum = sum.saturating_add(u32::from(new - old));
        }
    }
    (first == Some(at)).then_some(sum)
}

/// How many cards the trigger is about were milled, or nothing where there
/// are none or `event` is not the first that has one. Players mill at the
/// same time where one instruction tells several to; the same player again
/// is the next one.
fn cards_milled(
    trigger: &Trigger,
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> Option<u32> {
    let Trigger::CardsMilled { who, filter, once } = trigger else {
        return None;
    };
    let counted = |event: &GameEvent| match event {
        GameEvent::Milled { player, cards } if names(*who, *player, state, you, context) => {
            let matching = cards.iter().filter(|card| {
                state.source_object(**card).is_some_and(|o| {
                    crate::eval::matches_with_context(filter, state, o, you, context)
                })
            });
            u32::try_from(matching.count()).unwrap_or(u32::MAX)
        }
        _ => 0,
    };
    if *once != MilledOnce::Time {
        return Some(counted(event)).filter(|cards| *cards > 0);
    }
    let at = super::event_groups::index_of_event(event, batch)?;
    let mut players: smallvec::SmallVec<[PlayerId; 4]> = smallvec::SmallVec::new();
    let mut first = None;
    let mut sum = 0_u32;
    for (index, entry) in batch.iter().enumerate() {
        let player = match entry.event {
            GameEvent::Milled { player, .. } => player,
            GameEvent::ZoneChanged {
                from: crate::zone::Zone::Library,
                ..
            } => continue,
            _ if index > at => break,
            _ => {
                players.clear();
                first = None;
                sum = 0;
                continue;
            }
        };
        if players.contains(&player) {
            if index > at {
                break;
            }
            players.clear();
            first = None;
            sum = 0;
        }
        players.push(player);
        let cards = counted(&entry.event);
        if cards > 0 {
            first.get_or_insert(index);
            sum = sum.saturating_add(cards);
        }
    }
    (first == Some(at)).then_some(sum)
}

impl GameState {
    /// Journals what `player` milled, the cards that came to a public zone
    /// (CR 701.17c).
    pub(crate) fn note_milled(&mut self, player: PlayerId, cards: &[ObjectId]) {
        if cards.is_empty()
            || !self.has_trigger_observer(|t| matches!(t, Trigger::CardsMilled { .. }))
        {
            return;
        }
        let cards = cards
            .iter()
            .filter_map(|&card| {
                let object = self.object(card)?;
                (!object.zone.is_hidden_by_default()
                    && !object.status.contains(crate::object::Status::FACE_DOWN))
                .then_some(reference(card, object.version))
            })
            .collect();
        self.journal.record(GameEvent::Milled { player, cards });
    }

    /// Journals that `attachment`, on the battlefield, is now attached to a
    /// permanent, or that it was to `host` and no longer is.
    pub(crate) fn note_attachment(&mut self, attachment: ObjectId, was_on: Option<ObjectId>) {
        let apart = was_on.is_some();
        if !self.has_trigger_observer(
            |t| matches!(t, Trigger::AttachmentChanges { apart: watched, .. } if *watched == apart),
        ) {
            return;
        }
        let here = |id: ObjectId| {
            self.object(id)
                .filter(|o| o.zone == crate::zone::Zone::Battlefield)
                .map(|o| reference(id, o.version))
        };
        let host = was_on.or_else(|| self.object(attachment)?.attached_to);
        if let Some(attachment) = here(attachment)
            && let Some(host) = host.and_then(here)
        {
            self.journal.record(GameEvent::AttachmentChanged {
                attachment,
                host,
                apart,
            });
        }
    }

    /// Journals what comes apart because `id` is about to leave the
    /// battlefield: `id` from what it is attached to, and what is attached
    /// to it.
    pub(crate) fn note_departing_attachments(&mut self, id: ObjectId) {
        if !self
            .has_trigger_observer(|t| matches!(t, Trigger::AttachmentChanges { apart: true, .. }))
        {
            return;
        }
        let host = self.object(id).and_then(|object| object.attached_to);
        if host.is_some() {
            self.note_attachment(id, host);
        }
        // phasing: a phased-out attachment comes apart as it phases in.
        let worn: Vec<ObjectId> = self
            .zones
            .list(crate::zone::ZoneLocation::Battlefield)
            .iter()
            .copied()
            .filter(|&worn| {
                self.object(worn).is_some_and(|attachment| {
                    attachment.attached_to == Some(id)
                        && !attachment
                            .status
                            .contains(crate::object::Status::PHASED_OUT)
                })
            })
            .collect();
        for attachment in worn {
            self.note_attachment(attachment, Some(id));
        }
    }

    /// Journals that `crew` is tapped for an ability of `vehicle`.
    pub(crate) fn note_crewed(
        &mut self,
        crew: ObjectId,
        vehicle: Option<DamageSourceRef>,
        saddle: bool,
    ) {
        if let Some(vehicle) = vehicle
            && let Some(crew) = self.source_identity(crew)
            && self.has_trigger_observer(|t| matches!(t, Trigger::Crews { .. }))
        {
            self.journal.record(GameEvent::Crewed {
                crew,
                vehicle,
                saddle,
            });
        }
    }

    /// Journals what the permanent `object` did, or what became of it.
    pub(crate) fn note_permanent(&mut self, action: KeywordAction, object: DamageSourceRef) {
        if let Some(controller) = self.source_object(object).map(|o| o.controller) {
            self.note_performed(action, controller, Some(object));
        }
    }

    /// Journals that something `by` controls counters the spell `target`,
    /// which is still on the stack.
    pub(crate) fn note_countered(&mut self, target: ObjectId, by: PlayerId) {
        let Some((spell, caster)) = self
            .object(target)
            .filter(|o| o.kind != crate::object::ObjectKind::AbilityOnStack)
            .map(|o| {
                (
                    reference(target, o.version),
                    o.is_card().then_some(o.controller),
                )
            })
        else {
            return;
        };
        self.note_performed(KeywordAction::CounterSpell, by, Some(spell));
        if let Some(caster) = caster {
            self.note_performed(KeywordAction::HaveSpellCountered, caster, Some(spell));
        }
    }
}

/// How the triggers about one event of a permanent or player match it.
pub(super) fn single(
    trigger: &Trigger,
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> bool {
    let is = |filter: &Filter, id: ObjectId| {
        state.object(id).is_some_and(|object| {
            crate::eval::matches_with_context(filter, state, object, you, context)
        })
    };
    match (trigger, event) {
        (
            Trigger::EntersFrom { from, filter },
            GameEvent::ZoneChanged {
                object,
                from: left,
                to: Zone::Battlefield,
                ..
            },
        ) => super::event_groups::zone_ref_matches(*from, *left) && is(filter, *object),
        (
            Trigger::DamagedBySource { source, recipient },
            GameEvent::DamageDealt {
                target: DamageTarget::Object(dealt),
                amount,
                ..
            },
        ) => {
            let after = super::event_groups::index_of_event(event, batch)
                .map_or(&[][..], |at| &batch[at + 1..]);
            *amount > 0
                && super::lane_triggers::damaged_matches(
                    recipient, state, after, *dealt, you, context,
                )
                && damage_dealer(event, batch, state).is_some_and(|dealer| {
                    crate::eval::matches_damage_source_with_context(
                        source, state, dealer, you, context,
                    )
                })
        }
        (
            Trigger::PlayerGetsCounters { who, kind },
            GameEvent::PlayerCountersChanged {
                player,
                kind: of,
                old,
                new,
            },
        ) => kind == of && new > old && names(*who, *player, state, you, context),
        (
            Trigger::BlockedByAtLeast {
                attacker,
                blockers,
                at_least,
            },
            GameEvent::BecameBlocker {
                attacker: blocked,
                object,
            },
        ) => {
            // The blockers this batch adds are counted at the first of them.
            let now = usize::from(*at_least);
            let added: Vec<ObjectId> = batch
                .iter()
                .filter_map(|entry| match entry.event {
                    GameEvent::BecameBlocker { object, attacker }
                        if attacker == *blocked && is(blockers, object) =>
                    {
                        Some(object)
                    }
                    _ => None,
                })
                .collect();
            let all = state
                .combat
                .blockers_of(*blocked)
                .iter()
                .filter(|&&blocker| is(blockers, blocker))
                .count();
            added.first() == Some(object)
                && all >= now
                && all.saturating_sub(added.len()) < now
                && is(attacker, *blocked)
        }
        _ => false,
    }
}

/// What dealt the damage of `event`, as it was then.
fn damage_dealer<'a>(
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &'a GameState,
) -> Option<&'a crate::object::GameObject> {
    let GameEvent::DamageDealt {
        source: Some(dealer),
        ..
    } = event
    else {
        return None;
    };
    let entry = super::event_groups::index_of_event(event, batch).and_then(|at| batch.get(at));
    super::matching::damage_source_at_event(state, entry, batch, *dealer)
}

/// "That source's controller" of [`Trigger::DamagedBySource`].
pub(super) fn dealers_controller(entry: &JournalEntry, state: &GameState) -> Option<PlayerId> {
    damage_dealer(&entry.event, std::slice::from_ref(entry), state).map(|dealer| dealer.controller)
}
