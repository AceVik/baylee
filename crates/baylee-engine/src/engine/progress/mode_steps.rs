//! A spell of which several modes were chosen, as one program with a step per
//! mode: each mode is followed with its own targets and nobody else's
//! (CR 700.2c, 608.2c), also a mode that has none.

use super::super::Engine;
use crate::object::GameObject;
use crate::resolve::{self, ModalTargetStep};
use crate::state::CardLookup;
use baylee_cards_dsl::{Effect, SpellMode};
use baylee_core::ids::{ObjectId, SeatSet};
use smallvec::SmallVec;

/// The chosen modes in the order they are printed; `None` for a spell of
/// which one mode was chosen, or none.
fn chosen(obj: &GameObject, modes: &'static [SpellMode]) -> Option<Vec<&'static SpellMode>> {
    if let Some(packed) = obj.repeated_modes() {
        return Some(
            crate::casting::chosen_repeated_modes(modes, packed)
                .map(|(_, mode)| mode)
                .collect(),
        );
    }
    (obj.modes != 0).then(|| {
        crate::casting::chosen_modes(modes, obj.modes)
            .map(|(_, mode)| mode)
            .collect()
    })
}

/// The program of the chosen modes, whether the spell targets, the targets
/// the first mode begins with, and those of every later mode. The place of
/// the second word "target" is `None`: a step says it.
#[allow(clippy::type_complexity)] // what `Engine::modal_program` answers
pub(super) fn of_chosen_modes(
    obj: &GameObject,
    modes: &'static [SpellMode],
) -> Option<(
    Vec<Effect>,
    bool,
    Option<usize>,
    Option<ModalTargetStep>,
    Vec<ModalTargetStep>,
)> {
    let mut clauses: Vec<(SmallVec<[ObjectId; 2]>, SeatSet)> = vec![
        (obj.targets.clone(), crate::eval::first_target_players(obj)),
        (
            SmallVec::from_slice(obj.second_targets()),
            obj.second_target_players(),
        ),
    ];
    clauses.extend(
        obj.extra_target_instances()
            .iter()
            .map(|clause| (clause.targets.clone(), clause.players)),
    );
    let mut clauses = clauses.into_iter();
    let mut own = |asks: bool| {
        asks.then(|| clauses.next())
            .flatten()
            .unwrap_or_else(|| (SmallVec::new(), SeatSet::new()))
    };
    let mut program = Vec::new();
    let mut steps = Vec::new();
    let mut targeted = false;
    for mode in chosen(obj, modes)? {
        targeted |= mode.targets.is_some() || mode.second_targets.is_some();
        let (targets, target_players) = own(mode.targets.is_some());
        let (second_targets, second_players) = own(mode.second_targets.is_some());
        steps.push(ModalTargetStep {
            left_from_end: program.len(),
            targets,
            target_players,
            second_targets: second_targets.into_iter().collect(),
            second_players,
            third_targets: SmallVec::new(),
            third_players: SeatSet::new(),
        });
        program.extend(resolve::flatten(mode.effects));
    }
    for step in &mut steps {
        step.left_from_end = program.len() - step.left_from_end;
    }
    let first = (!steps.is_empty()).then(|| steps.remove(0));
    Some((program, targeted, None, first, steps))
}

impl<L: CardLookup, D: crate::engine::LoopDetection> Engine<L, D> {
    /// Where each chosen mode of the resolving `obj` begins, in effects from
    /// the end, and whether it targets. A mode that does nothing begins
    /// nowhere. Empty for everything but a spell with several modes.
    pub(super) fn mode_starts(&self, obj: &GameObject) -> Vec<(usize, bool)> {
        // COMPAT(rules_revision 6): see `Engine::modal_program`.
        if self.state.rules_revision < 6 {
            return Vec::new();
        }
        let Some(modes) = obj
            .card
            .and_then(|card| self.lookup.card(card.index))
            .and_then(|def| {
                def.abilities_for_face(usize::from(obj.face_index))
                    .iter()
                    .find_map(|ability| ability.modal_spell().map(|(modes, ..)| modes))
            })
            .and_then(|modes| chosen(obj, modes))
        else {
            return Vec::new();
        };
        let mut left = 0;
        let mut starts: Vec<_> = modes
            .iter()
            .rev()
            .filter_map(|mode| {
                let effects = resolve::flatten(mode.effects).len();
                left += effects;
                (effects > 0).then_some((
                    left,
                    mode.targets.is_some() || mode.second_targets.is_some(),
                ))
            })
            .collect();
        starts.reverse();
        starts
    }
}
