//! [`Effect::AddPhases`] and [`Effect::AdditionalStep`]: phases and steps
//! added to this turn (CR 500.8 to 500.10).
//!
//! [`Effect::AddPhases`]: baylee_cards_dsl::Effect::AddPhases
//! [`Effect::AdditionalStep`]: baylee_cards_dsl::Effect::AdditionalStep

use baylee_cards_dsl::{AddedPhase, PhasesAdded, PhasesAfter, StepKind, ThatCombat};
use baylee_core::ids::DamageSourceRef;

use super::{Resolution, amount2};
use crate::state::coming_phases::{AttackersOnly, ComingPhase};
use crate::state::{DelayedAction, DelayedTrigger, DelayedTriggerSpec, DelayedWhen, GameState};
use crate::turn::{Phase, Step};

/// A turn with more phases than this never ends on its own.
const MOST_IN_A_TURN: u32 = 250;

/// Writes down the phases this turn still has, the last one first, unless an
/// effect already did.
pub(super) fn list_the_rest(state: &mut GameState) {
    if state.per_turn.phase_stack_active.0 {
        return;
    }
    state.per_turn.phase_stack_active.0 = true;
    let rest: &[Phase] = match state.turn.phase {
        Phase::Beginning => &[Phase::SecondMain, Phase::Combat, Phase::FirstMain],
        Phase::FirstMain => &[Phase::SecondMain, Phase::Combat],
        Phase::Combat => &[Phase::SecondMain],
        Phase::SecondMain | Phase::Ending => &[],
    };
    let list = &mut state.per_turn.extra_phases.0;
    list.extend(rest.iter().map(|&phase| ComingPhase::from(phase)));
}

/// "After this phase, there is an additional …". The most recently added
/// phase comes first (CR 500.8).
pub(super) fn add(state: &mut GameState, res: &Resolution, added: &'static PhasesAdded) {
    let times = amount2(&added.times, state, res.controller, res);
    // An added phase would come after the ending phase, whose cleanup step
    // ends the turn here.
    if times == 0 || state.turn.phase == Phase::Ending {
        return;
    }
    list_the_rest(state);
    let Some(at) = place(state, added.after) else {
        return;
    };
    for _ in 0..times {
        if state.per_turn.extra_phases_created.0 >= MOST_IN_A_TURN {
            return;
        }
        // Each one goes below the one before it, so the first comes first.
        for &phase in added.phases {
            state.per_turn.extra_phases_created.0 += 1;
            let mark = state.per_turn.extra_phases_created.0;
            let coming = match phase {
                AddedPhase::Main => Phase::SecondMain.into(),
                AddedPhase::Beginning => Phase::Beginning.into(),
                AddedPhase::Upkeep => ComingPhase {
                    upkeep_alone: true,
                    ..Phase::Beginning.into()
                },
                AddedPhase::Combat => that_combat(state, res, added.that_combat, mark),
            };
            state.per_turn.extra_phases.0.insert(at, coming);
        }
    }
}

/// Where in the list, the last phase of the turn first, a phase stands that
/// comes directly after the one the card names. `None` once that one is over.
fn place(state: &GameState, after: PhasesAfter) -> Option<usize> {
    let list = &state.per_turn.extra_phases.0;
    let begun = state.per_turn.main_phases_begun;
    let missing = match after {
        PhasesAfter::ThisPhase => 0,
        PhasesAfter::SecondMain if state.turn.step == Step::Main => 2_u32.checked_sub(begun)?,
        PhasesAfter::SecondMain => 2_u32.checked_sub(begun).filter(|missing| *missing > 0)?,
    };
    if missing == 0 {
        return Some(list.len());
    }
    list.iter()
        .enumerate()
        .rev()
        .filter(|(_, coming)| matches!(coming.phase, Phase::FirstMain | Phase::SecondMain))
        .nth(usize::try_from(missing - 1).ok()?)
        .map(|(at, _)| at)
}

/// An added combat phase with what the card says about it.
fn that_combat(
    state: &mut GameState,
    res: &Resolution,
    what: ThatCombat,
    mark: u32,
) -> ComingPhase {
    let mut coming = ComingPhase::from(Phase::Combat);
    match what {
        ThatCombat::Plain => {}
        ThatCombat::Begins(effects) => {
            coming.mark = Some(mark);
            let source_version = super::subjects::source(state, res)
                .map(|source| source.version)
                .or_else(|| state.object_or_departed(res.source).map(|o| o.version))
                .unwrap_or(0);
            state.delayed.push(DelayedTrigger {
                controller: res.controller,
                when: DelayedWhen::ThatCombat(mark),
                action: DelayedAction::GeneralTrigger(Box::new(DelayedTriggerSpec {
                    source: res.source,
                    source_version,
                    effects,
                    text: res.text,
                    condition: None,
                    targets: None,
                    remembered: None,
                    related_objects: Vec::new(),
                })),
            });
        }
        ThatCombat::OnlyMatching(filter) => {
            coming.attackers = Some(AttackersOnly::Matching(
                filter,
                res.controller,
                res.rule_context(),
            ));
        }
        ThatCombat::OnlyTargets => {
            coming.attackers = Some(AttackersOnly::These(
                res.targets
                    .iter()
                    .filter_map(|&object| {
                        state.object(object).map(|o| DamageSourceRef {
                            object,
                            version: o.version,
                        })
                    })
                    .collect(),
            ));
        }
    }
    coming
}

/// "There is an additional [end or upkeep] step after this step."
pub(super) fn add_step(state: &mut GameState, kind: StepKind) {
    let steps = &mut state.per_turn.added_steps;
    let steps = match (kind, state.turn.step) {
        (StepKind::Upkeep, Step::Upkeep) => &mut steps.upkeeps,
        (StepKind::End, Step::End) => &mut steps.end_steps,
        _ => return,
    };
    if steps.to_come < MOST_IN_A_TURN {
        steps.to_come += 1;
    }
}
