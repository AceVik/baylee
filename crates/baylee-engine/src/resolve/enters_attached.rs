//! A card that comes back with another face up and attached
//! (`Effect::ReturnSourceAttachedAs`, CR 712.11a, 303.4i), and what the
//! source is attached to as the host of something else
//! (`AttachHost::HostOfSource`).

use super::{AwaitingOp, Resolution, attached_host, subjects, wave15b};
use crate::state::{CardLookup as _, GameState};
use crate::zone::Zone;
use baylee_cards_dsl::{AttachHost, TargetSpec};
use baylee_core::generated::subtypes::enchantment::AURA;
use baylee_core::ids::{DamageSourceRef, TargetRef};

/// The object or player a host names without anybody choosing.
pub(super) fn named_host(
    state: &GameState,
    res: &Resolution,
    host: AttachHost,
) -> Option<TargetRef> {
    match host {
        AttachHost::Spec(spec) => wave15b::resolve_spec_host(state, res, spec),
        AttachHost::HostOfSource => {
            let (object, version) = attached_host(state, res)?;
            let host = DamageSourceRef { object, version };
            subjects::on_battlefield(state, host).then_some(TargetRef::Object(host))
        }
        AttachHost::ChosenPermanent(_) | AttachHost::ChosenPlayer(_) => None,
    }
}

/// Resolves `Effect::ReturnSourceAttachedAs`. The card shows its new face
/// before anything asks where it may be attached, because that face's enchant
/// ability decides it (CR 303.4k says the same of an Aura turned face up);
/// a card that stays shows its front face again.
pub(super) fn return_source_as(
    state: &mut GameState,
    res: &mut Resolution,
    face: u8,
    host: TargetSpec,
) {
    let you = res.controller;
    let Some(card) = subjects::moving_source(state, res).filter(|card| {
        state
            .object(card.object)
            .is_some_and(|object| object.is_card() && object.zone == Zone::Graveyard)
    }) else {
        return;
    };
    if state.has_left(you) {
        return;
    }
    let Some(host) = wave15b::resolve_spec_host(state, res, host) else {
        return;
    };
    let Some((shown, def)) = state.object(card.object).and_then(|object| {
        let def = state.bases.card(object.card?.index)?;
        Some((object.face_index, def))
    }) else {
        return;
    };
    // CR 712.11a: a card without another face stays in its zone.
    if !def.can_transform() || usize::from(face) >= def.faces.len() {
        return;
    }
    state.turn_over(card.object, def, usize::from(face));
    let is_aura = state
        .object(card.object)
        .is_some_and(|object| object.characteristics().subtypes.contains(AURA));
    match wave15b::enter_card_attached(state, card, you, is_aura, false, Some(host)) {
        None => {
            state.turn_over(card.object, def, usize::from(shown));
        }
        Some((_, Some((object, host)))) => {
            res.awaiting = Some(AwaitingOp::Entry {
                next: None,
                after: Some(super::after_entry::AfterEntry::AttachEntered { object, host }),
            });
        }
        Some((_, None)) => {}
    }
}
