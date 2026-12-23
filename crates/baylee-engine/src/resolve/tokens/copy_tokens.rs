//! Generalized token-copy creation (`Effect::CreateTokenCopy` and
//! `Effect::ChooseAndCreateTokenCopy`, CR 707.2, CR 707.9, CR 111.10).

use crate::choice::{ChoicePrompt, Pending};
use crate::effects::{ContinuousEffect, EffectFilter, EffectOrigin};
use crate::eval;
use crate::resolve::{
    AwaitingOp, Resolution, amount2, attacking_tokens, players_of, source_version, subjects,
};
use crate::state::{DelayedAction, DelayedTrigger, DelayedWhen, GameState};
use baylee_cards_dsl::{
    Amount, CopyCleanup, CopyMod, Duration, Effect, Filter, KeywordSet, Layer, Modifier, PlayerRel,
    TargetSpec,
};
use baylee_core::ids::{DamageSourceRef, EffectId, ObjectId, PlayerId};

static EXILE_EVENT_OBJECT: &[Effect] = &[Effect::Exile {
    target: TargetSpec::EventObject,
}];

/// Parameters shared by targeted and untargeted token-copy instructions.
#[derive(Clone, Copy, Debug, Hash)]
pub struct TokenCopySpec {
    /// Characteristic exceptions applied in Layer 1.
    pub mods: &'static [CopyMod],
    /// Whether created tokens enter tapped.
    pub tapped: bool,
    /// Whether created tokens enter attacking (CR 508.4).
    pub attacking: bool,
    /// Whether created tokens gain haste until end of turn.
    pub haste_until_eot: bool,
    /// Delayed sacrifice or exile cleanup scheduled per token.
    pub cleanup: CopyCleanup,
}

pub(super) fn create_for_target(
    state: &mut GameState,
    res: &mut Resolution,
    target: TargetSpec,
    controller: PlayerRel,
    amount: Amount,
    spec: TokenCopySpec,
) -> Option<Pending> {
    let you = res.controller;
    let count = amount2(&amount, state, you, res);
    if count == 0 {
        res.subject.found.clear();
        return None;
    }
    let originals = resolve_originals(state, res, target);
    if originals.is_empty() {
        res.subject.found.clear();
        return None;
    }
    // COMPAT(rules_revision 6): below it the copies of one instruction were
    // made and put onto the battlefield one after another.
    if state.rules_revision >= 6 {
        let planned = super::copy_batch::plan(state, res, target, controller, amount);
        return super::copy_batch::create(state, res, &planned, spec);
    }
    let recipients = players_of(controller, state, you, res);
    let mut all_made = Vec::new();
    for recipient in recipients {
        for &original in &originals {
            let made = super::create_modified_token_copies_for(
                state, res, recipient, original, spec.mods, count,
            );
            apply_token_riders(state, res, recipient, &made, spec);
            all_made.extend(made);
        }
    }
    super::remember_created_tokens(state, res, &all_made);
    if spec.attacking {
        attacking_tokens::start(state, res, all_made)
    } else {
        None
    }
}

/// The permanents `Effect::ChooseAndCreateTokenCopy` offers to copy.
fn choices(
    state: &GameState,
    res: &Resolution,
    filter: &'static Filter,
) -> impl Iterator<Item = ObjectId> {
    let context = res.rule_context();
    let you = res.controller;
    state.battlefield_seen().filter(move |&id| {
        state
            .object(id)
            .is_some_and(|obj| eval::matches_with_context(filter, state, obj, you, context))
    })
}

/// Whether there is a permanent to copy at all.
pub(in crate::resolve) fn any_choice(
    state: &GameState,
    res: &Resolution,
    filter: &'static Filter,
) -> bool {
    choices(state, res, filter).next().is_some()
}

/// Copies the event's object as it left the battlefield. It is found by the
/// event alone: what this resolution did with the card does not matter.
pub(super) fn create_of_departed(
    state: &mut GameState,
    res: &mut Resolution,
    amount: Amount,
    mods: &'static [CopyMod],
) -> Option<Pending> {
    let you = res.controller;
    let count = amount2(&amount, state, you, res);
    let event = res
        .subject
        .event_identity()
        .map(|(event, _)| event.object)
        .or(res.event_object);
    let seen = super::super::event_object_identity(state, res).map(|(version, _)| version);
    let departed = event.zip(seen).and_then(|(event, seen)| {
        state
            .ltb_versions
            .iter()
            .find(|&&(object, version)| {
                // The event names what died, its card in the graveyard, or
                // that card where this resolution has exiled it.
                object == event && (0..=2).any(|moves| version.wrapping_add(moves) == seen)
            })
            .map(|&(object, version)| DamageSourceRef { object, version })
    });
    let Some(original) = departed.filter(|_| count > 0) else {
        res.subject.found.clear();
        return None;
    };
    let made = super::create_modified_token_copies_for(state, res, you, original, mods, count);
    super::remember_created_tokens(state, res, &made);
    None
}

pub(super) fn choose_and_create(
    state: &mut GameState,
    res: &mut Resolution,
    filter: &'static Filter,
    amount: Amount,
    spec: TokenCopySpec,
) -> Option<Pending> {
    let you = res.controller;
    let count = amount2(&amount, state, you, res);
    if count == 0 {
        res.subject.found.clear();
        return None;
    }
    let options: Vec<ObjectId> = choices(state, res, filter).collect();
    match options.as_slice() {
        [] => {
            res.subject.found.clear();
            None
        }
        [only] => finish_chosen(state, res, &[*only], count, spec),
        _ => {
            res.awaiting = Some(AwaitingOp::ChooseTokenCopy { count, spec });
            Some(Pending::ChooseCards {
                player: you,
                options,
                min: 1,
                max: 1,
                prompt: ChoicePrompt::Generic,
                total: None,
            })
        }
    }
}

pub(in crate::resolve) fn finish_chosen(
    state: &mut GameState,
    res: &mut Resolution,
    chosen: &[ObjectId],
    count: u32,
    spec: TokenCopySpec,
) -> Option<Pending> {
    let original = state.source_identity(*chosen.first()?)?;
    let you = res.controller;
    // COMPAT(rules_revision 6): as in [`create_for_target`].
    if state.rules_revision >= 6 {
        let planned = super::copy_batch::Planned {
            player: you,
            original,
            count,
        };
        return super::copy_batch::create(state, res, &[planned], spec);
    }
    let made = super::create_modified_token_copies_for(state, res, you, original, spec.mods, count);
    apply_token_riders(state, res, you, &made, spec);
    super::remember_created_tokens(state, res, &made);
    if spec.attacking {
        attacking_tokens::start(state, res, made)
    } else {
        None
    }
}

pub(super) fn resolve_originals(
    state: &GameState,
    res: &Resolution,
    target: TargetSpec,
) -> Vec<DamageSourceRef> {
    let targets = match target {
        TargetSpec::ThisObject => return subjects::source(state, res).into_iter().collect(),
        TargetSpec::EventObject => return subjects::event(state, res).into_iter().collect(),
        TargetSpec::Object(filter) if !res.targeted && *filter == Filter::AttachedToBySource => {
            let attachment = super::super::source_attachment_lki(state, res.on_stack);
            let host = crate::eval::attached_for_ability(
                state,
                res.source,
                super::super::source_version(state, res),
                attachment,
            )
            .map(|host| DamageSourceRef {
                object: host.id,
                version: host.version,
            })
            .or_else(|| attachment.map(|(object, version)| DamageSourceRef { object, version }));
            return host.into_iter().collect();
        }
        TargetSpec::CardInFirstTargetsGraveyard(_) => res.second_targets.as_slice(),
        _ => res.targets.as_slice(),
    };
    targets
        .iter()
        .filter_map(|&id| {
            let lki = res
                .target_lki
                .as_ref()
                .and_then(|all| all.iter().find(|entry| entry.id == id))
                .map(|entry| DamageSourceRef {
                    object: id,
                    version: entry.version,
                });
            let current_on_bf = state
                .object(id)
                .filter(|obj| obj.zone == crate::zone::Zone::Battlefield)
                .map(|obj| DamageSourceRef {
                    object: obj.id,
                    version: obj.version,
                });
            current_on_bf.or(lki).or_else(|| state.source_identity(id))
        })
        .collect()
}

fn filter_uses_created_by_source(filter: &Filter) -> bool {
    match filter {
        Filter::CreatedBySource => true,
        Filter::And(parts) | Filter::Or(parts) => parts.iter().any(filter_uses_created_by_source),
        Filter::Not(inner)
        | Filter::AttachedTo(inner)
        | Filter::HasAttached(inner)
        | Filter::LowestManaValueOnBattlefield(inner) => filter_uses_created_by_source(inner),
        _ => false,
    }
}

pub(super) fn effects_track_created_by_source(effects: &[Effect]) -> bool {
    effects.iter().any(|effect| {
        if let Effect::ExileAll { filter, .. }
        | Effect::DestroyAll { filter, .. }
        | Effect::GainControlAll { filter, .. } = effect
            && filter_uses_created_by_source(filter)
        {
            return true;
        }
        let (then, otherwise) = effect.branches();
        effects_track_created_by_source(then) || effects_track_created_by_source(otherwise)
    })
}

fn apply_token_riders(
    state: &mut GameState,
    res: &Resolution,
    controller: PlayerId,
    made: &[ObjectId],
    spec: TokenCopySpec,
) {
    let created_by = effects_track_created_by_source(&res.effects)
        .then(|| subjects::source(state, res))
        .flatten();
    for &id in made {
        if let Some(source) = created_by
            && let Some(tok) = state.object_mut(id)
        {
            tok.riders.push(crate::object::Rider::CreatedBy(source));
        }
        if spec.tapped {
            state.set_tapped(id, true);
        }
        if spec.haste_until_eot {
            let timestamp = state.next_timestamp();
            state.effects.register(ContinuousEffect {
                id: EffectId::new(0),
                source: Some(res.source),
                controller,
                origin: EffectOrigin::Resolution,
                layer: Layer::Ability,
                timestamp,
                duration: Duration::UntilEndOfTurn,
                filter: EffectFilter::object(state, id),
                modifier: Modifier::AddKeyword(KeywordSet::HASTE),
            });
        }
    }
    schedule_cleanup(state, res, controller, made, spec.cleanup);
}

pub(in crate::resolve) fn schedule_cleanup(
    state: &mut GameState,
    res: &Resolution,
    controller: PlayerId,
    made: &[ObjectId],
    cleanup: CopyCleanup,
) {
    if cleanup == CopyCleanup::None {
        return;
    }
    let src_version = source_version(state, res)
        .or_else(|| state.object(res.source).map(|o| o.version))
        .unwrap_or(0);
    for &id in made {
        // A copy that waits to enter becomes another object as it does.
        // COMPAT(rules_revision 6): below it the token was kept, because the
        // object it was before is gone.
        let version = crate::entry::battlefield_reference(state, id)
            .filter(|_| state.rules_revision >= 6)
            .map_or_else(
                || state.object(id).map_or(0, |o| o.version),
                |entered| entered.version,
            );
        let delayed = match cleanup {
            CopyCleanup::None => None,
            CopyCleanup::SacrificeAtNextEndStep => Some((
                DelayedWhen::NextEndStep,
                DelayedAction::Sacrifice { card: id, version },
            )),
            CopyCleanup::SacrificeAtEndOfCombat => Some((
                DelayedWhen::EndOfCombatThisTurn,
                DelayedAction::Sacrifice { card: id, version },
            )),
            CopyCleanup::ExileAtNextEndStep => Some((
                DelayedWhen::NextEndStep,
                DelayedAction::TriggerAbout {
                    source: res.source,
                    source_version: src_version,
                    effects: EXILE_EVENT_OBJECT,
                    text: res.text,
                    object: id,
                    version,
                    subject: None,
                },
            )),
            CopyCleanup::ExileAtEndOfCombat => Some((
                DelayedWhen::EndOfCombatThisTurn,
                DelayedAction::TriggerAbout {
                    source: res.source,
                    source_version: src_version,
                    effects: EXILE_EVENT_OBJECT,
                    text: res.text,
                    object: id,
                    version,
                    subject: None,
                },
            )),
        };
        if let Some((when, action)) = delayed {
            state.delayed.push(DelayedTrigger {
                controller,
                when,
                action,
            });
        }
    }
}
