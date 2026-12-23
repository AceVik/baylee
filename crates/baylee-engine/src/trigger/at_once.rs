//! Triggers about what several objects do at one time ([`Trigger::AtOnce`]),
//! about the first event of its kind in a turn, and about the few single
//! events that need more than one journal row to tell them apart.

use super::event_groups::{defender_matches, index_of_event};
use super::lane_triggers::names;
use super::matching;
use crate::event::{Cause, GameEvent, JournalEntry};
use crate::state::GameState;
use crate::text_changes::RuleContext;
use crate::zone::Zone;
use baylee_cards_dsl::{AbilityDef, AtOnce, Filter, KeywordAction, Trigger};
use baylee_core::ids::{AbilityRef, DamageSourceRef, Defender, ObjectId, PlayerId};

/// Whether `event` sets off one of this module's triggers. A group answers on
/// its first matching row.
pub(super) fn matches(
    trigger: &Trigger,
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> bool {
    let fits = |filter: &Filter, object: ObjectId| {
        state
            .object_or_departed(object)
            .is_some_and(|o| crate::eval::matches_with_context(filter, state, o, you, context))
    };
    match (trigger, event) {
        (Trigger::AtOnce { .. }, _) => group(trigger, event, batch, state, you, context).is_some(),
        (Trigger::FirstCountersPut(_), GameEvent::CounterChanged { .. }) => {
            first_counters(trigger, event, batch, state, you, context).is_some()
        }
        (Trigger::PlaysMatchingLand { who, filter }, GameEvent::LandPlayed { object, player }) => {
            names(*who, *player, state, you, context) && fits(filter, *object)
        }
        (Trigger::BecomesTappedNotAttacking(filter), GameEvent::ObjectTapped { object, .. }) => {
            !tapped_to_attack(event, batch, *object)
                && matching::becomes_tapped_matches(filter, event, batch, state, context, you)
        }
        (
            Trigger::ActivatesKind { kind, who, filter },
            GameEvent::AbilityActivated {
                ability: Some(ability),
                source,
                player,
                ..
            },
        ) => {
            names(*who, *player, state, you, context)
                && definition_on_stack(state, *ability).is_some_and(|def| kind.names(&def))
                && (matches!(filter, Filter::Any)
                    || state.source_object(*source).is_some_and(|o| {
                        super::activations::source_matches(filter, state, o, you, context)
                    }))
        }
        (
            Trigger::GainsControl { who, filter },
            GameEvent::ControllerChanged { object, old, new },
        ) => old != new && names(*who, *new, state, you, context) && fits(filter, *object),
        (Trigger::YouLoseControlOfThis, GameEvent::ControllerChanged { object, old, new }) => {
            old != new && *old == you && *object == context.source
        }
        (
            Trigger::YouLoseControlOfThis,
            GameEvent::ZoneChanged {
                object,
                from: Zone::Battlefield,
                ..
            },
        ) => *object == context.source,
        (Trigger::PaysLife(who), GameEvent::LifeChanged { player, .. }) => {
            life_paid(event).is_some() && names(*who, *player, state, you, context)
        }
        (
            Trigger::ManaAbilityResolves(filter),
            GameEvent::ManaProduced {
                source: Some(source),
                ..
            },
        ) => mana_of_ability(event, batch, state).is_some() && fits(filter, *source),
        (
            Trigger::ExiledToCraft(filter),
            GameEvent::ZoneChanged {
                object,
                from: Zone::Battlefield,
                to: Zone::Exile,
                cause: Cause::Cost,
                ..
            },
        ) => index_of_event(event, batch).is_some_and(|at| {
            crafting(&batch[..at], you)
                && matching::departed_matches(filter, state, batch.get(at), *object, you, context)
        }),
        _ => false,
    }
}

/// "That many" and "that much" of this module's triggers.
pub(super) fn amount(
    trigger: &Trigger,
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> Option<u32> {
    match trigger {
        Trigger::AtOnce { .. } => {
            group(trigger, event, batch, state, you, context).map(|found| found.count)
        }
        Trigger::FirstCountersPut(_) => first_counters(trigger, event, batch, state, you, context),
        Trigger::ManaAbilityResolves(_) => mana_of_ability(event, batch, state),
        Trigger::PaysLife(_) => life_paid(event),
        // "If you won": one for a clash won, none for a lost one.
        // COMPAT(rules_revision 6): below it a clash had no number.
        Trigger::Clashed { .. } if state.rules_revision >= 6 => match event {
            GameEvent::Clashed { won, .. } => Some(u32::from(*won)),
            _ => None,
        },
        _ => None,
    }
}

/// The time counters `event` took off the exiled card the ability is of, by a
/// player the relation names or by anyone.
pub(super) fn time_counters_removed(
    by: Option<baylee_cards_dsl::PlayerRel>,
    event: &GameEvent,
    state: &GameState,
    context: RuleContext,
    you: PlayerId,
) -> u32 {
    match *event {
        GameEvent::CounterChanged {
            object,
            by: remover,
            kind: baylee_cards_dsl::CounterKind::Time,
            old,
            new,
            ..
        } if new < old
            && object == context.source
            && by.is_none_or(|who| {
                remover.is_some_and(|player| names(who, player, state, you, context))
            }) =>
        {
            u32::from(old - new)
        }
        _ => 0,
    }
}

/// The life `event` paid, as a cost or at an effect's request (CR 119.4).
fn life_paid(event: &GameEvent) -> Option<u32> {
    match *event {
        GameEvent::LifeChanged {
            old,
            new,
            cause: Cause::Cost,
            ..
        } if new < old => Some(old.abs_diff(new)),
        _ => None,
    }
}

/// "Those creatures": the objects of the group.
pub(super) fn found(
    trigger: &Trigger,
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> Option<std::sync::Arc<Vec<DamageSourceRef>>> {
    group(trigger, event, batch, state, you, context)
        .filter(|group| !group.found.is_empty())
        .map(|group| std::sync::Arc::new(group.found))
}

/// The player the group's trigger is about: who sacrifices, creates, untaps
/// or attacks.
pub(super) fn player(what: AtOnce, entry: &JournalEntry, state: &GameState) -> Option<PlayerId> {
    match (what, &entry.event) {
        (AtOnce::Sacrificed(_), _) => entry
            .departure
            .as_ref()
            .filter(|departure| departure.sacrificed)
            .map(|departure| departure.controller),
        (AtOnce::TokensCreated(_), GameEvent::ZoneChanged { object, .. }) => {
            state.object_or_departed(*object).map(|token| token.owner)
        }
        (
            AtOnce::AttackUnblocked(_) | AtOnce::Attack(_) | AtOnce::AllAttack,
            GameEvent::AttackerUnblocked { object } | GameEvent::BecameAttacker { object, .. },
        ) => state
            .object_or_departed(*object)
            .map(|attacker| attacker.controller)
            .or(Some(state.turn.active)),
        (AtOnce::UntappedInUntapStep(_), GameEvent::ObjectUntapped { object, .. }) => state
            .object_or_departed(*object)
            .map(|permanent| permanent.controller),
        _ => None,
    }
}

/// How often `trigger` hears `event`, unless this turn's journal has an
/// earlier event it would have heard.
pub(super) fn first_this_turn(
    trigger: &Trigger,
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    context: RuleContext,
    you: PlayerId,
) -> u32 {
    let hears = |event: &GameEvent, batch: &[JournalEntry]| {
        matching::hits_with_context(trigger, event, batch, state, context, you) > 0
    };
    if !hears(event, batch) {
        return 0;
    }
    let earlier =
        index_of_event(event, batch).map_or(&[][..], |at| turn_before(state, batch[at].seq));
    u32::from(!earlier.iter().any(|entry| hears(&entry.event, earlier)))
}

/// This turn's journal before the row `seq`.
fn turn_before(state: &GameState, seq: u64) -> &[JournalEntry] {
    let entries = state.journal.entries();
    let before = &entries[..entries.partition_point(|entry| entry.seq < seq)];
    let start = before
        .iter()
        .rposition(|entry| matches!(entry.event, GameEvent::TurnStarted { .. }))
        .map_or(0, |turn| turn + 1);
    &before[start..]
}

/// What did something together.
struct Group {
    count: u32,
    found: Vec<DamageSourceRef>,
}

/// The group whose first matching row is `event`.
fn group(
    trigger: &Trigger,
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> Option<Group> {
    let Trigger::AtOnce { what, filter } = trigger else {
        return None;
    };
    let watch = Watch {
        what: *what,
        filter,
        batch,
        state,
        you,
        context,
    };
    if !may_begin(*what, event) {
        return None;
    }
    let at = index_of_event(event, batch)?;
    let here = watch.member(at)?;
    let about = player(*what, &batch[at], state);
    let mut found: Vec<DamageSourceRef> = Vec::new();
    let mut count = 0_u32;
    for index in run_around(*what, batch, at) {
        // One blocker may block several creatures, and each block has a row.
        let Some(member) = watch.member(index) else {
            continue;
        };
        if player(*what, &batch[index], state) != about {
            continue;
        }
        if index < at {
            return None;
        }
        if !found.contains(&member) {
            found.push(member);
            count = count.saturating_add(1);
        }
    }
    debug_assert!(found.contains(&here), "a group holds its first member");
    if *what == AtOnce::AllAttack && !watch.nobody_stays_home(&found) {
        return None;
    }
    Some(Group { count, found })
}

/// The kind of row each of these groups is made of, asked before anything
/// that costs more.
const fn may_begin(what: AtOnce, event: &GameEvent) -> bool {
    match what {
        AtOnce::Sacrificed(_) => matches!(
            event,
            GameEvent::ZoneChanged {
                from: Zone::Battlefield,
                ..
            }
        ),
        AtOnce::TokensCreated(_) => matches!(
            event,
            GameEvent::ZoneChanged {
                from: Zone::OutsideGame,
                to: Zone::Battlefield,
                ..
            }
        ),
        AtOnce::BecomeBlocked => matches!(event, GameEvent::AttackerBlocked { .. }),
        AtOnce::Block => matches!(event, GameEvent::BecameBlocker { .. }),
        AtOnce::PhaseOut => matches!(
            event,
            GameEvent::PhaseChanged {
                phased_out: true,
                ..
            }
        ),
        AtOnce::UntappedInUntapStep(_) => matches!(
            event,
            GameEvent::ObjectUntapped {
                cause: Cause::TurnBased,
                ..
            }
        ),
        AtOnce::AttackUnblocked(_) => matches!(event, GameEvent::AttackerUnblocked { .. }),
        AtOnce::Attack(_) | AtOnce::AllAttack => {
            matches!(event, GameEvent::BecameAttacker { .. })
        }
    }
}

/// The rows of one action around `at`. A declaration of attackers or of
/// blockers and the untapping of a step fill their batch alone; what an
/// effect or a cost does ends where something else is journalled.
///
/// Two instructions that do the same one after the other with nothing between
/// them read as one, the limit the zone moves of a batch have as well.
fn run_around(what: AtOnce, batch: &[JournalEntry], at: usize) -> std::ops::Range<usize> {
    let ends = |event: &GameEvent| match what {
        AtOnce::PhaseOut => !may_begin(what, event),
        AtOnce::Sacrificed(_) | AtOnce::TokensCreated(_) => {
            super::event_groups::breaks_zone_run(event)
                || matches!(event, GameEvent::StackObjectResolved { .. })
        }
        _ => matches!(
            event,
            GameEvent::StackObjectResolved { .. } | GameEvent::StepChanged { .. }
        ),
    };
    let start = batch[..at]
        .iter()
        .rposition(|entry| ends(&entry.event))
        .map_or(0, |before| before + 1);
    let end = batch[at + 1..]
        .iter()
        .position(|entry| ends(&entry.event))
        .map_or(batch.len(), |after| at + 1 + after);
    start..end
}

/// One [`Trigger::AtOnce`] over one batch.
struct Watch<'a> {
    what: AtOnce,
    filter: &'a Filter,
    batch: &'a [JournalEntry],
    state: &'a GameState,
    you: PlayerId,
    context: RuleContext,
}

impl Watch<'_> {
    /// The object of the row at `index`, if it counts.
    fn member(&self, index: usize) -> Option<DamageSourceRef> {
        let entry = &self.batch[index];
        if !may_begin(self.what, &entry.event) {
            return None;
        }
        let state = self.state;
        match (self.what, &entry.event) {
            (AtOnce::Sacrificed(who), GameEvent::ZoneChanged { object, .. }) => {
                let departure = entry.departure.as_ref().filter(|d| d.sacrificed)?;
                (self.names(who, departure.controller)
                    && matching::departed_matches(
                        self.filter,
                        state,
                        Some(entry),
                        *object,
                        self.you,
                        self.context,
                    ))
                .then_some(DamageSourceRef {
                    object: *object,
                    version: departure.version,
                })
            }
            (AtOnce::TokensCreated(who), GameEvent::ZoneChanged { object, .. }) => {
                let token = state.object_or_departed(*object).filter(|o| !o.is_card())?;
                // Whoever creates a token owns it (CR 111.2), whatever became
                // of it since.
                let made = super::event_groups::object_after_move(
                    state,
                    self.batch,
                    &entry.event,
                    *object,
                )
                .unwrap_or(token);
                (self.names(who, token.owner) && self.fits(made)).then_some(DamageSourceRef {
                    object: *object,
                    version: made.version,
                })
            }
            (AtOnce::PhaseOut, GameEvent::PhaseChanged { object, .. }) => {
                matching::phased_out_matches(self.filter, state, *object, self.you, self.context)
                    .then(|| state.source_identity(*object))
                    .flatten()
            }
            (AtOnce::UntappedInUntapStep(who), GameEvent::ObjectUntapped { object, .. }) => {
                let controller = self.current(*object)?.controller;
                (self.names(who, controller)
                    && state.is_active_player(controller)
                    && matching::becomes_tapped_matches(
                        self.filter,
                        &entry.event,
                        self.batch,
                        state,
                        self.context,
                        self.you,
                    ))
                .then(|| state.source_identity(*object))
                .flatten()
            }
            (AtOnce::AttackUnblocked(whom), GameEvent::AttackerUnblocked { object }) => {
                let defending = state
                    .combat
                    .attackers()
                    .iter()
                    .find(|attacker| attacker.creature == *object)?
                    .defending;
                self.attacker(*object, |watch| watch.defends(whom, defending))
            }
            (AtOnce::Attack(whom), GameEvent::BecameAttacker { object, defending }) => {
                self.attacker(*object, |watch| watch.defends(whom, *defending))
            }
            (AtOnce::AllAttack, GameEvent::BecameAttacker { object, .. })
            | (AtOnce::BecomeBlocked, GameEvent::AttackerBlocked { object })
            | (AtOnce::Block, GameEvent::BecameBlocker { object, .. }) => {
                self.attacker(*object, |_| true)
            }
            _ => None,
        }
    }

    fn attacker(
        &self,
        object: ObjectId,
        defends: impl Fn(&Self) -> bool,
    ) -> Option<DamageSourceRef> {
        let creature = self.current(object)?;
        (defends(self) && self.fits(creature)).then_some(DamageSourceRef {
            object,
            version: creature.version,
        })
    }

    fn current(&self, object: ObjectId) -> Option<&crate::object::GameObject> {
        self.state.object_or_departed(object)
    }

    fn fits(&self, object: &crate::object::GameObject) -> bool {
        crate::eval::matches_with_context(self.filter, self.state, object, self.you, self.context)
    }

    fn names(&self, who: baylee_cards_dsl::PlayerRel, player: PlayerId) -> bool {
        names(who, player, self.state, self.you, self.context)
    }

    fn defends(&self, whom: baylee_cards_dsl::AttackedTargetKind, defending: Defender) -> bool {
        defender_matches(whom, defending, self.state, self.you, self.context.source)
    }

    /// Whether every permanent that matches is among `attacking`.
    fn nobody_stays_home(&self, attacking: &[DamageSourceRef]) -> bool {
        self.state.battlefield_seen().all(|id| {
            attacking.iter().any(|attacker| attacker.object == id)
                || !self.state.object(id).is_some_and(|o| self.fits(o))
        })
    }
}

/// The counters `event` begins to put on a permanent of
/// [`Trigger::FirstCountersPut`] that got none earlier this turn.
fn first_counters(
    trigger: &Trigger,
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> Option<u32> {
    let Trigger::FirstCountersPut(filter) = trigger else {
        return None;
    };
    let GameEvent::CounterChanged {
        object, version, ..
    } = *event
    else {
        return None;
    };
    let put = super::lane_triggers::counters_put(event, batch)?;
    let permanent = DamageSourceRef { object, version };
    if !state
        .source_object(permanent)
        .is_some_and(|o| crate::eval::matches_with_context(filter, state, o, you, context))
    {
        return None;
    }
    let at = index_of_event(event, batch)?;
    let had_some = turn_before(state, batch[at].seq).iter().any(|entry| {
        matches!(
            entry.event,
            GameEvent::CounterChanged { object, version, old, new, .. }
                if (DamageSourceRef { object, version }) == permanent && new > old
        )
    });
    (!had_some).then_some(put)
}

/// Whether `object` became tapped as it was declared as an attacker
/// (CR 508.1f): the declaration journals the attacker right after the tap.
fn tapped_to_attack(event: &GameEvent, batch: &[JournalEntry], object: ObjectId) -> bool {
    index_of_event(event, batch)
        .and_then(|at| batch.get(at + 1))
        .is_some_and(|next| {
            matches!(next.event, GameEvent::BecameAttacker { object: attacker, .. } if attacker == object)
        })
}

/// The printed or granted ability on the stack, as it is written.
pub(super) fn definition_on_stack(
    state: &GameState,
    ability: DamageSourceRef,
) -> Option<AbilityDef> {
    let object = state.source_object(ability)?;
    let place = object.ability?;
    if let Some(granted) = crate::effects::granted_definition(state, place.index) {
        return Some(granted.definition);
    }
    if place.index == AbilityRef::SYNTHETIC {
        return None;
    }
    let index = usize::try_from(place.index).ok()?;
    object.own_abilities.as_ref().map_or_else(
        || {
            state
                .object_or_departed(place.source)
                .and_then(|source| source.printed_abilities(&*state.bases).get(index).copied())
        },
        |list| {
            crate::copiable_abilities::AbilityDefs::from(list)
                .get(index)
                .copied()
        },
    )
}

/// Whether `ability` is a triggered ability on the stack that does what
/// backup does (CR 702.165a).
pub(super) fn is_backup(state: &GameState, ability: ObjectId) -> bool {
    let Some(definition) = state
        .source_identity(ability)
        .and_then(|identity| definition_on_stack(state, identity))
    else {
        return false;
    };
    matches!(
        definition,
        AbilityDef::Triggered { effects, .. }
            if effects.iter().any(|effect| matches!(effect, baylee_cards_dsl::Effect::Backup { .. }))
    )
}

/// The mana one resolution of a mana ability made, where `event` is the first
/// of its rows. Mana a spell or an ability on the stack makes is none
/// (CR 605.1).
fn mana_of_ability(event: &GameEvent, batch: &[JournalEntry], state: &GameState) -> Option<u32> {
    let GameEvent::ManaProduced {
        source: Some(source),
        ..
    } = *event
    else {
        return None;
    };
    let made_by = |entry: &JournalEntry| match entry.event {
        GameEvent::ManaProduced {
            source: Some(other),
            amount,
            ..
        } if other == source => Some(u32::from(amount)),
        _ => None,
    };
    let at = index_of_event(event, batch)?;
    if at > 0 && made_by(&batch[at - 1]).is_some() {
        return None;
    }
    let entries = state.journal.entries();
    let before = &entries[..entries.partition_point(|entry| entry.seq < batch[at].seq)];
    let of_a_mana_ability = before.iter().rev().find_map(|entry| match entry.event {
        GameEvent::AbilityActivated {
            mana_ability: true, ..
        } => Some(true),
        GameEvent::StackObjectResolved { .. } | GameEvent::StepChanged { .. } => Some(false),
        _ => None,
    });
    (of_a_mana_ability == Some(true)).then(|| {
        batch[at..]
            .iter()
            .map_while(made_by)
            .fold(0, u32::saturating_add)
    })
}

/// Whether the rows before an exile as a cost are those of a craft cost
/// `you` pay.
fn crafting(before: &[JournalEntry], you: PlayerId) -> bool {
    before
        .iter()
        .rev()
        .take_while(|entry| !matches!(entry.event, GameEvent::AbilityActivated { .. }))
        .any(|entry| {
            matches!(
                entry.event,
                GameEvent::Performed { action: KeywordAction::Craft, player, .. } if player == you
            )
        })
}
