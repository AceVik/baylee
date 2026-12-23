//! What lane "effects2" adds to a resolution: which Army was amassed and
//! which attachments became attached, for the
//! [`Effect::CaptureAffected`](baylee_cards_dsl::Effect::CaptureAffected)
//! around the step, and a restriction for a player's next turn.

use baylee_cards_dsl::{Duration, Filter, Modifier, PlayerRel, TargetSpec};
use baylee_core::ids::{DamageSourceRef, EffectId, ObjectId, SeatSet, TargetRef};
use smallvec::SmallVec;

use super::remembered::{CaptureFrame, CapturePhase};
use super::{Resolution, attachments, players_of, subjects};
use crate::effects::{ContinuousEffect, EffectFilter, EffectOrigin};
use crate::state::GameState;

/// Whether the first half of a capture is running.
fn capturing(res: &Resolution) -> bool {
    matches!(
        res.subject.capture_frames.last(),
        Some(CaptureFrame {
            phase: CapturePhase::RunningFirst { .. },
            ..
        })
    )
}

/// Makes `ids` all that the capture around this step remembers, as they are
/// once its first half is done. Without it the capture would take whatever
/// the step moved or put counters on: every Army a doubled token made, or
/// nothing for an attachment.
pub(super) fn remember_only(res: &mut Resolution, ids: &[ObjectId]) {
    if let Some(CaptureFrame {
        phase:
            CapturePhase::RunningFirst {
                explicit_ids,
                explicit_empty,
                pre_lki,
                ..
            },
        ..
    }) = res.subject.capture_frames.last_mut()
    {
        explicit_ids.clear();
        explicit_ids.extend_from_slice(ids);
        *explicit_empty = ids.is_empty();
        // "The amassed Army's power" counts the counters it has just got.
        pre_lki.retain(|(id, _)| !ids.contains(id));
    }
}

/// What `attachment` is attached to.
fn host_of(state: &GameState, attachment: ObjectId) -> Option<TargetRef> {
    let object = state.object(attachment)?;
    match object.attached_to {
        Some(host) => state.source_identity(host).map(TargetRef::Object),
        None => object.attached_player().map(TargetRef::Player),
    }
}

/// Runs `attach` and tells the capture around it which of `objects` became
/// attached: one that was already attached to that host did not (CR 701.3b).
fn noting(
    state: &mut GameState,
    res: &mut Resolution,
    objects: &[ObjectId],
    attach: impl FnOnce(&mut GameState, &mut Resolution),
) {
    if !capturing(res) {
        attach(state, res);
        return;
    }
    let before: SmallVec<[Option<TargetRef>; 4]> =
        objects.iter().map(|&id| host_of(state, id)).collect();
    attach(state, res);
    let became: SmallVec<[ObjectId; 4]> = objects
        .iter()
        .zip(before)
        .filter(|&(&id, before)| {
            let now = host_of(state, id);
            now.is_some() && now != before
        })
        .map(|(&id, _)| id)
        .collect();
    remember_only(res, &became);
}

/// [`attachments::attach_selected`], noted for a capture around it.
pub(super) fn attach_selected(
    state: &mut GameState,
    res: &mut Resolution,
    objects: &[DamageSourceRef],
    host: TargetRef,
) {
    let ids: SmallVec<[ObjectId; 4]> = objects.iter().map(|o| o.object).collect();
    noting(state, res, &ids, |state, _| {
        attachments::attach_selected(state, objects, host);
    });
}

/// "Attach this to …", noted for a capture around it.
pub(super) fn attach_self(state: &mut GameState, res: &mut Resolution, target: TargetSpec) {
    let source: SmallVec<[ObjectId; 1]> = subjects::source(state, res)
        .map(|source| source.object)
        .into_iter()
        .collect();
    noting(state, res, &source, |state, res| {
        attachments::attach(state, res, target, false);
    });
}

/// "… can't attack you during their next turn": one effect for each of
/// `players`, so that each ends with the turn of the player it is about.
pub(super) fn cant_attack_you_next_turn(
    state: &mut GameState,
    res: &Resolution,
    players: PlayerRel,
) {
    let you = res.controller;
    for player in players_of(players, state, you, res) {
        if player == you || state.has_left(player) {
            continue;
        }
        let mut seats = SeatSet::new();
        seats.insert(player);
        let modifier = Modifier::CantAttackYou;
        let timestamp = state.next_timestamp();
        state.effects.register(ContinuousEffect {
            id: EffectId::new(0),
            source: Some(res.source),
            controller: you,
            origin: EffectOrigin::Resolution,
            layer: modifier.layer(),
            timestamp,
            duration: Duration::DuringAffectedPlayersNextTurn,
            filter: EffectFilter::DslControlledBy(&Filter::CREATURE, seats),
            modifier,
        });
    }
}
