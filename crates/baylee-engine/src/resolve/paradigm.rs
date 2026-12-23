//! Paradigm (CR 702.192): a sorcery that comes back as a copy at the beginning
//! of each of its controller's first main phases.
//!
//! The delayed triggered ability lasts for the rest of the game and does not
//! care what becomes of the card (CR 603.7). It is kept as an emblem is: an
//! object in the command zone with that one ability, which every reader of the
//! table shows and names already.
use baylee_cards_dsl::{AbilityDef, Effect, PlayerRel, StepKind, Trigger, triggered};
use baylee_core::ids::{DamageSourceRef, PlayerId};

use super::Resolution;
use crate::choice::Pending;
use crate::object::{ObjectKind, Rider};
use crate::state::{CardLookup, GameState};
use crate::zone::ZoneLocation;

static AGAIN: &[AbilityDef] = &[triggered!(
    Trigger::StepBegin {
        step: StepKind::FirstMain,
        whose: PlayerRel::You
    },
    &[Effect::CastParadigmCopy]
)];

/// "If this is the first time a spell you control with this spell's name has
/// resolved this game": `you` has no such ability of that name yet.
pub(super) fn begin(state: &mut GameState, res: &Resolution, you: PlayerId) {
    let Some(spell) = state.object(res.source) else {
        return;
    };
    let (Some(card), face, name) = (spell.card, spell.face_index, spell.base.name) else {
        return;
    };
    let again = state
        .zones
        .list(ZoneLocation::Command(you))
        .iter()
        .any(|&id| {
            state.object(id).is_some_and(|object| {
                object.base.name == name
                    && object
                        .riders
                        .iter()
                        .any(|rider| matches!(rider, Rider::Paradigm(..)))
            })
        });
    if again || state.has_left(you) {
        return;
    }
    let id = state.create_bare(you, ObjectKind::Emblem, name, ZoneLocation::Command(you));
    if let Some(object) = state.object_mut(id) {
        object.riders.push(Rider::Paradigm(card, face));
        object.take_abilities(crate::object::AbilityList {
            acquisition: 0,
            token: None,
            abilities: AGAIN.into(),
            printed: None,
        });
    }
}

/// "Create a copy of this object in exile. You may cast the copy without paying
/// its mana cost." One that is not cast ceases to exist with the next
/// state-based actions (CR 704.5e).
pub(super) fn offer(state: &mut GameState, res: &mut Resolution) -> Option<Pending> {
    let you = res.controller;
    let (card, face) = state
        .object(res.source)?
        .riders
        .iter()
        .find_map(|rider| match rider {
            Rider::Paradigm(card, face) => Some((*card, *face)),
            _ => None,
        })?;
    let def = state.bases.card(card.index)?;
    let name = state.object(res.source)?.base.name;
    let copy = state.create_bare(you, ObjectKind::Card, name, ZoneLocation::Exile(you));
    let object = state.object_mut(copy)?;
    object.card = Some(card);
    object.riders.push(Rider::SpellCopy);
    state.switch_face(copy, def, usize::from(face));
    let version = state.object(copy)?.version;
    let copy = DamageSourceRef {
        object: copy,
        version,
    };
    super::hidden_exile::continue_play(state, res, vec![copy], false)
}
