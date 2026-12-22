//! Instructions to another player, and to a permanent the instruction names
//! itself.

#[allow(clippy::wildcard_imports)] // the interpreter vocabulary
use super::*;
use baylee_cards_dsl::{Filter, TargetSpec};
use baylee_core::ids::DamageSourceRef;

/// Who the resolution belongs to while another player carries out the
/// instructions of an [`Effect::AsPlayer`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(in crate::resolve) struct ActingFrame {
    /// Effects left after the scope: the place its end is recognised by.
    pub(super) tail_from_end: usize,
    /// The controller the end of the scope gives back.
    pub(super) controller: PlayerId,
}

/// [`Effect::AsPlayer`]: opens the scope, and closes it when the same
/// instruction comes round again behind its body.
pub(super) fn as_player(
    state: &mut GameState,
    res: &mut Resolution,
    who: PlayerRel,
    effects: &'static [Effect],
    op: Effect,
) {
    let after_len = res.effects.len().saturating_sub(res.pc + 1);
    if let Some(frame) = res
        .subject
        .acting_frames
        .pop_if(|frame| frame.tail_from_end == after_len)
    {
        res.controller = frame.controller;
        state.active_exiler = Some(frame.controller);
        return;
    }
    let Some(player) = players_of(who, state, res.controller, res)
        .first()
        .copied()
        .filter(|&player| !state.has_left(player))
    else {
        return;
    };
    if effects.is_empty() {
        return;
    }
    res.subject.acting_frames.push(ActingFrame {
        tail_from_end: after_len,
        controller: std::mem::replace(&mut res.controller, player),
    });
    state.active_exiler = Some(player);
    let mut body = flatten(effects);
    body.push(op);
    let next = res.pc + 1;
    res.effects.splice(next..next, body);
}

/// The permanent an instruction names without targeting it: the event's, the
/// one the source is attached to, or the source. As it last existed, so a
/// caller that acts on the battlefield asks for that itself.
pub(super) fn named_permanent(
    state: &GameState,
    res: &Resolution,
    target: TargetSpec,
) -> Option<DamageSourceRef> {
    match target {
        TargetSpec::EventObject => subjects::event(state, res),
        TargetSpec::ThisObject => subjects::source(state, res),
        TargetSpec::Object(Filter::AttachedToBySource) => {
            attached_host(state, res).map(|(object, version)| DamageSourceRef { object, version })
        }
        _ => subjects::target(state, res, *res.targets.first()?),
    }
}

/// CR 723.3b, and the copy in exile goes with the designation (CR 723.3c).
pub(super) fn unprepare(state: &mut GameState, res: &Resolution, target: TargetSpec) {
    if let Some(permanent) = named_permanent(state, res, target)
        && subjects::on_battlefield(state, permanent)
    {
        state.unprepare(permanent);
        state.sync_prepared_copies();
    }
}

/// CR 725.2g: outside a combat phase nothing happens.
pub(super) fn end_combat_phase(state: &mut GameState) {
    if state.turn.phase == crate::turn::Phase::Combat {
        state.ending = Some(crate::state::Ending::CombatPhase);
    }
}

/// Everything `filter` matches goes to its owner at once.
pub(super) fn to_owners(state: &mut GameState, res: &Resolution, filter: &'static Filter) {
    let context = res.rule_context();
    let changes: Vec<(ObjectId, PlayerId)> = state
        .battlefield_seen()
        .filter_map(|id| state.object(id).map(|object| (id, object)))
        .filter(|(_, object)| {
            eval::matches_with_context(filter, state, object, res.controller, context)
        })
        .map(|(id, object)| (id, object.owner))
        .collect();
    gain_control(state, &changes);
}
