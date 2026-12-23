//! What lane "effects2" adds to a resolution: which Army was amassed and
//! which attachments became attached, for the
//! [`Effect::CaptureAffected`](baylee_cards_dsl::Effect::CaptureAffected)
//! around the step, and a restriction for a player's next turn.

use baylee_cards_dsl::{Amount, Duration, Effect, Filter, Modifier, PlayerRel, TargetSpec};
use baylee_core::ids::{DamageSourceRef, EffectId, ObjectId, PlayerId, SeatSet, TargetRef};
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

/// `Effect::HarnessSource` (CR 701.64a): the permanent the ability came from,
/// and not one that has left and come back since (CR 400.7).
pub(super) fn harness_source(state: &mut GameState, res: &Resolution) {
    let harnessed = crate::object::Rider::Harnessed;
    let version = super::source_version(state, res);
    if let Some(source) = state.object_mut(res.source)
        && source.zone == crate::zone::Zone::Battlefield
        && !source.status.contains(crate::object::Status::PHASED_OUT)
        && version.is_none_or(|version| source.version == version)
        && !source.riders.contains(&harnessed)
    {
        source.riders.push(harnessed);
    }
}

/// `Effect::PrepareAll`: every permanent that matches as this happens becomes
/// prepared, if it can.
pub(super) fn prepare_all(state: &mut GameState, res: &Resolution, filter: &Filter) {
    let named: SmallVec<[ObjectId; 8]> = state
        .battlefield_seen()
        .filter(|&id| {
            state.object(id).is_some_and(|permanent| {
                crate::eval::matches(filter, state, permanent, res.controller, res.source)
            })
        })
        .collect();
    for permanent in named {
        state.prepare(permanent);
    }
}

/// `Effect::GrantFoundExilePermission`: on each card the trigger found that is
/// still the object it was in exile (CR 400.7).
pub(super) fn grant_found_permission(
    state: &mut GameState,
    res: &Resolution,
    permission: baylee_cards_dsl::ExilePermission,
) {
    for card in res.subject.found.clone() {
        if state.object(card.object).is_some_and(|object| {
            object.zone == crate::zone::Zone::Exile && object.version == card.version
        }) {
            super::permissions::grant_exile_permission(state, res, card.object, permission);
        }
    }
}

/// How many more cards `player` may draw this turn; `None` without a limit.
fn draws_left(state: &GameState, player: PlayerId) -> Option<u32> {
    let limit = state.draw_limit(player)?;
    let drawn = state.per_turn.draws.get(usize::from(player.get()));
    Some(limit.saturating_sub(drawn.copied().unwrap_or(0)))
}

/// Whether `player` may choose to draw `number` cards now: an instruction to
/// draw is carried out as far as a limit lets it, but nobody chooses to draw
/// more than that (CR 121.2b, 121.3).
pub(super) fn may_choose_to_draw(state: &GameState, player: PlayerId, number: u32) -> bool {
    draws_left(state, player).is_none_or(|left| number <= left)
}

/// The number in `draw`, if that is `player` drawing cards and nobody else.
fn own_draw(
    state: &GameState,
    res: &Resolution,
    player: PlayerId,
    draw: &Effect,
) -> Option<Amount> {
    match *draw {
        Effect::DrawCards { amount } if player == res.controller => Some(amount),
        Effect::DrawCardsFor { amount, who }
            if players_of(who, state, res.controller, res) == [player] =>
        {
            Some(amount)
        }
        _ => None,
    }
}

/// Whether "`player` may …" can be offered as far as drawing goes: it begins
/// with a draw of theirs that they may choose, or with something else.
pub(super) fn draw_can_be_offered(
    state: &GameState,
    res: &Resolution,
    player: PlayerId,
    offer: &[Effect],
) -> bool {
    // COMPAT(rules_revision 6): below it a player under a limit was asked all
    // the same, and a yes drew what the limit left.
    if state.rules_revision < 6 {
        return true;
    }
    match offer.first() {
        Some(Effect::CaptureAffected { first, .. } | Effect::Sequence(first)) => {
            draw_can_be_offered(state, res, player, first)
        }
        Some(draw) => own_draw(state, res, player, draw).is_none_or(|amount| {
            let number = super::amount_for_player(&amount, state, res.controller, res, player);
            may_choose_to_draw(state, player, number)
        }),
        None => true,
    }
}

/// The most `player` may choose of `max` where the number chosen is how many
/// cards they draw ("may draw up to three cards").
pub(super) fn most_to_draw(
    state: &GameState,
    res: &Resolution,
    player: PlayerId,
    max: u32,
    then: &[Effect],
) -> u32 {
    // COMPAT(rules_revision 6): below it the choice went past a limit, and the
    // cards beyond it were not drawn.
    let draws = state.rules_revision >= 6
        && then.first().is_some_and(|draw| {
            own_draw(state, res, player, draw) == Some(Amount::ResolutionChosenNumber)
        });
    match draws_left(state, player) {
        Some(left) if draws => max.min(left),
        _ => max,
    }
}

/// Carries an answer out as its resolution would have gone on: what it exiles
/// is exiled by the controller of the spell or ability, as [`super::run`] says
/// of the steps nobody is asked about.
pub(super) fn answered(
    state: &mut GameState,
    res: &mut Resolution,
    go_on: impl FnOnce(&mut GameState, &mut Resolution) -> super::Flow,
) -> super::Flow {
    let before = state.active_exiler;
    // COMPAT(rules_revision 6): below it a card exiled right after an answer (a
    // library that was searched for it) was exiled by nobody.
    if state.rules_revision >= 6 {
        state.active_exiler = Some(res.controller);
    }
    let flow = go_on(state, res);
    state.active_exiler = before;
    flow
}
