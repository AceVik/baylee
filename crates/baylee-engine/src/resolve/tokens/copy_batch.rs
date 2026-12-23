//! The token copies of one instruction are made together: "for each creature
//! you control, create a token that's a copy of it", "create two tokens that
//! are copies of it".
//!
//! One instruction is one event (CR 608.2c), so what is copied is read before
//! any of the tokens exists, a rule about created tokens sees all of them at
//! once (CR 614.1a), and none of them is on the battlefield as another one's
//! entry is decided (CR 614.12).

use super::copy_tokens::{TokenCopySpec, effects_track_created_by_source, resolve_originals};
use super::{
    ProspectiveToken, apply_copy_mod_with_names, apply_token_replacements, arrive,
    attacking_tokens, copy_outside, remember_created_tokens, token_outside,
};
use crate::choice::Pending;
use crate::effects::{ContinuousEffect, EffectFilter, EffectOrigin};
use crate::resolve::after_entry::AfterEntry;
use crate::resolve::wave3_ops::{RepeatStep, bind_remembered_object};
use crate::resolve::{AwaitingOp, Resolution, amount2, players_of, subjects};
use crate::state::GameState;
use baylee_cards_dsl::{
    Amount, CopyMod, Duration, Effect, KeywordSet, Layer, Modifier, PlayerRel, TargetSpec,
};
use baylee_core::ids::{DamageSourceRef, EffectId, ObjectId, PlayerId};
use baylee_core::types::TypeSet;

/// What one player is to create of one original.
#[derive(Clone, Copy, Debug)]
pub(super) struct Planned {
    /// Who creates the tokens.
    pub(super) player: PlayerId,
    /// What they are copies of.
    pub(super) original: DamageSourceRef,
    /// How many of them.
    pub(super) count: u32,
}

/// Runs a loop over `steps` whose only instruction makes copies of the object
/// it stands at, all of them at once. `None` is a loop of another kind, which
/// goes through its steps one by one; `Some` is what the loop's last
/// instruction would have returned.
///
/// `COMPAT(rules_revision 6)`: below it every loop took its steps one by one,
/// so a later copy met the earlier ones.
pub(in crate::resolve) fn of_each(
    state: &mut GameState,
    res: &mut Resolution,
    steps: &[RepeatStep],
    then: &'static [Effect],
) -> Option<Option<Pending>> {
    let [
        Effect::CreateTokenCopy {
            target: target @ TargetSpec::EventObject,
            controller,
            amount,
            mods,
            tapped,
            attacking,
            haste_until_eot,
            cleanup,
        },
    ] = then
    else {
        return None;
    };
    if state.rules_revision < 6 || steps.len() < 2 {
        return None;
    }
    let outside = (
        res.event_object,
        res.subject.event_identity(),
        res.subject.event_player(),
    );
    let mut planned = Vec::with_capacity(steps.len());
    // The steps stand in reverse, for a stack to pop.
    for step in steps.iter().rev() {
        if bind(state, res, step) {
            planned.extend(plan(state, res, *target, *controller, *amount));
        }
    }
    let spec = TokenCopySpec {
        mods,
        tapped: *tapped,
        attacking: *attacking,
        haste_until_eot: *haste_until_eot,
        cleanup: *cleanup,
    };
    let asked = create(state, res, &planned, spec);
    res.event_object = outside.0;
    res.subject.set_event_identity(outside.1);
    res.subject.set_event_player(outside.2);
    Some(asked)
}

/// Points the resolution at the object of one step, as the loop does.
fn bind(state: &GameState, res: &mut Resolution, step: &RepeatStep) -> bool {
    match step {
        RepeatStep::ObjectInZone {
            identity,
            zone,
            event_player,
        } => {
            let there = state
                .object(identity.object)
                .is_some_and(|o| o.zone == *zone && o.version == identity.version);
            if there {
                bind_remembered_object(state, res, identity.object);
                res.subject.set_event_player(Some(*event_player));
            }
            there
        }
        RepeatStep::Remembered(kept) => {
            let power = kept.lki.power.unwrap_or(0);
            res.event_object = Some(kept.reference.object);
            res.subject
                .set_event_identity(Some((kept.reference, power)));
            res.subject.set_event_player(Some(kept.lki.controller));
            true
        }
        RepeatStep::Player(_) | RepeatStep::Permanent { .. } | RepeatStep::PlayerBranch { .. } => {
            false
        }
    }
}

/// Who creates how many copies of what, as the instruction stands now.
pub(super) fn plan(
    state: &GameState,
    res: &Resolution,
    target: TargetSpec,
    controller: PlayerRel,
    amount: Amount,
) -> Vec<Planned> {
    let you = res.controller;
    let count = amount2(&amount, state, you, res);
    let originals = resolve_originals(state, res, target);
    players_of(controller, state, you, res)
        .into_iter()
        .flat_map(|player| {
            originals.iter().map(move |&original| Planned {
                player,
                original,
                count,
            })
        })
        .collect()
}

/// Makes what is planned. Each player's tokens are one creation.
pub(super) fn create(
    state: &mut GameState,
    res: &mut Resolution,
    planned: &[Planned],
    spec: TokenCopySpec,
) -> Option<Pending> {
    let batches: Vec<(PlayerId, Vec<ProspectiveToken>)> = players_in(planned)
        .into_iter()
        // As `create_tokens` (CR 800.4b, 800.4d).
        .filter(|&player| !state.has_left(player))
        .collect::<Vec<_>>()
        .into_iter()
        .map(|player| {
            let batch = planned
                .iter()
                .filter(|one| one.player == player && one.count > 0)
                .filter_map(|one| prospective(state, res, one, spec.mods))
                .collect();
            (player, batch)
        })
        .collect();
    let mut made: Vec<Made> = Vec::new();
    for (player, batch) in batches {
        if batch.is_empty() {
            continue;
        }
        let Some((controller, batch)) = apply_token_replacements(state, player, batch) else {
            state.numeric_failure = Some("token creation exceeds u32 objects");
            return None;
        };
        put_together(state, player, controller, batch, &mut made);
    }
    enter_together(state, res, &made, spec);
    let ids: Vec<ObjectId> = made.iter().map(|token| token.id).collect();
    remember_created_tokens(state, res, &ids);
    if !spec.attacking {
        return None;
    }
    if ids.iter().any(|&id| state.entries.contains(id)) || state.entries.has_after() {
        res.awaiting = Some(AwaitingOp::Entry {
            next: None,
            after: Some(AfterEntry::FinishAttackingFound),
        });
        return None;
    }
    attacking_tokens::start(state, res, ids)
}

/// The players of a plan, each once, in the order it names them.
fn players_in(planned: &[Planned]) -> Vec<PlayerId> {
    let mut players = Vec::new();
    for one in planned {
        if !players.contains(&one.player) {
            players.push(one.player);
        }
    }
    players
}

/// A token that exists and is about to enter.
#[derive(Clone, Copy)]
struct Made {
    id: ObjectId,
    /// Whose instruction made it, for what the instruction says about it.
    player: PlayerId,
    /// Whether it is one of the copies, and not what a rule added to them.
    copy: bool,
}

/// One item of the creation: the copied values with the exceptions, and the
/// abilities they leave (CR 707.9d).
fn prospective(
    state: &mut GameState,
    res: &Resolution,
    one: &Planned,
    mods: &'static [CopyMod],
) -> Option<ProspectiveToken> {
    let (mut base, copied) = crate::copiable_abilities::copy_snapshot(state, one.original)?;
    if !mods.is_empty() {
        let mut modified = (*base).clone();
        for modifier in mods {
            apply_copy_mod_with_names(&mut modified, modifier, res.text, Some(&mut state.names));
        }
        base = std::sync::Arc::new(modified);
    }
    let object = state.source_object(one.original)?;
    let token = object.token;
    let two_faced = object.card.is_none() && token.is_some_and(|t| t.back_face.is_some());
    let token_face = if two_faced { object.face_index } else { 0 };
    let face = object.card.map(|card| (card.index, object.face_index));
    let own = if mods.is_empty() {
        (!two_faced || object.own_abilities.is_some())
            .then(|| object.printed_ability_list(state.bases.as_ref()))
    } else {
        let source = state
            .printed_ability_list(res.source)
            .unwrap_or_else(|| copied.clone());
        let index = state
            .object(res.on_stack)
            .and_then(|o| o.ability)
            .map_or(0, |a| a.index);
        Some(crate::copiable_abilities::compose(
            copied, &source, index, mods, None,
        ))
    };
    Some(ProspectiveToken::Copy {
        base,
        own,
        token,
        token_face,
        face,
        count: one.count,
    })
}

/// Creates the tokens of one player, none of them on the battlefield yet.
fn put_together(
    state: &mut GameState,
    player: PlayerId,
    controller: PlayerId,
    batch: Vec<ProspectiveToken>,
    made: &mut Vec<Made>,
) {
    for item in batch {
        match item {
            ProspectiveToken::Def {
                token,
                size,
                text,
                entry,
                count,
            } => made.extend((0..count).map(|_| Made {
                id: token_outside(state, controller, token, size, text, entry),
                player,
                copy: false,
            })),
            ProspectiveToken::Copy {
                base,
                own,
                token,
                token_face,
                face,
                count,
            } => made.extend((0..count).map(|_| Made {
                id: copy_outside(
                    state,
                    controller,
                    &base,
                    own.as_ref(),
                    (token, token_face),
                    face,
                ),
                player,
                copy: true,
            })),
        }
    }
}

/// Puts the tokens onto the battlefield, with all the instruction says of them.
fn enter_together(state: &mut GameState, res: &Resolution, made: &[Made], spec: TokenCopySpec) {
    let created_by = effects_track_created_by_source(&res.effects)
        .then(|| subjects::source(state, res))
        .flatten();
    let enter_tapped = spec.mods.contains(&CopyMod::EnterTapped);
    for token in made {
        if let Some(source) = created_by
            && let Some(object) = state.object_mut(token.id)
        {
            object.riders.push(crate::object::Rider::CreatedBy(source));
        }
        if spec.tapped || (enter_tapped && token.copy) {
            state.set_tapped(token.id, true);
        }
    }
    // Tokens without a rule of their own have no say in how another one
    // enters, so a board of thousands of them needs no cohort.
    if made.len() > 1 && made.iter().any(|token| has_rules(state, token.id)) {
        let ids: Vec<ObjectId> = made.iter().map(|token| token.id).collect();
        state.entries.stage_simultaneous(&ids);
    }
    for token in made {
        arrive(state, token.id);
    }
    for token in made {
        said_of(state, res, *token, spec);
    }
}

/// Whether `id` has a rule another entrant could meet, or that asks for a
/// decision before it enters.
fn has_rules(state: &GameState, id: ObjectId) -> bool {
    state.object(id).is_some_and(|object| {
        object.base.types.contains(TypeSet::ENCHANTMENT)
            || !object
                .printed_ability_list(state.bases.as_ref())
                .abilities
                .is_empty()
    })
}

/// Counters, haste and the end of a token, for the permanent it becomes even
/// where it still waits to enter.
fn said_of(state: &mut GameState, res: &Resolution, token: Made, spec: TokenCopySpec) {
    if token.copy {
        let types = state
            .object(token.id)
            .map_or(TypeSet::EMPTY, |o| o.base.types);
        for modifier in spec.mods {
            if let Some((kind, amount)) =
                crate::copiable_abilities::copy_entry_counter(modifier, types, res.x.unwrap_or(0))
                && amount > 0
            {
                crate::entry::put_counters(state, token.player, token.id, kind, amount);
            }
        }
    }
    if spec.haste_until_eot
        && let Some(entered) = crate::entry::battlefield_reference(state, token.id)
    {
        let timestamp = state.next_timestamp();
        state.effects.register(ContinuousEffect {
            id: EffectId::new(0),
            source: Some(res.source),
            controller: token.player,
            origin: EffectOrigin::Resolution,
            layer: Layer::Ability,
            timestamp,
            duration: Duration::UntilEndOfTurn,
            filter: EffectFilter::ObjectIs(entered.object, entered.version),
            modifier: Modifier::AddKeyword(KeywordSet::HASTE),
        });
    }
    super::copy_tokens::schedule_cleanup(state, res, token.player, &[token.id], spec.cleanup);
}
