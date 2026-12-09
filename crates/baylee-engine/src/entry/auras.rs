//! Untargeted Aura attachment choices before entering (CR 303.4f–g).
use super::{Attempt, ChoicePrompt, GameState, ObjectId, Pending, Question, Zone, ZoneLocation};
use std::borrow::Cow;

pub(super) fn needs_choice(state: &GameState, id: ObjectId) -> bool {
    state.object(id).is_some_and(|object| {
        !matches!(object.zone, Zone::Stack | Zone::Battlefield)
            && !object.is_attached()
            && object
                .characteristics()
                .subtypes
                .contains(baylee_core::generated::subtypes::enchantment::AURA)
    })
}

pub(super) fn question(state: &GameState, entry: &mut Attempt) -> Option<(Question, Pending)> {
    if entry.is_cancelled() || !needs_choice(state, entry.object) {
        return None;
    }
    // The prospective controller applies to enchant restrictions without
    // changing control of the card while it is still in its old zone.
    // COMPAT(rules_revision 1): below it the card's current controller.
    let mut aura = Cow::Borrowed(state.object(entry.object)?);
    if state.rules_revision >= 1 && aura.controller != entry.controller {
        aura.to_mut().set_controller(entry.controller);
    }
    let simultaneous = &state.entries.simultaneous_members;
    let options: Vec<_> = state
        .battlefield_seen()
        .chain(state.players.iter().flat_map(|player| {
            state
                .zones
                .list(ZoneLocation::Graveyard(player.id))
                .iter()
                .copied()
        }))
        .filter(|host| {
            let coentrant = simultaneous.contains(&entry.object)
                && simultaneous.contains(host)
                && state.entries.ready.iter().any(|other| {
                    other.object == *host
                        && !other.is_cancelled()
                        && state
                            .object(*host)
                            .is_some_and(|o| o.version == other.version)
                });
            !coentrant && crate::aura_bindings::can_attach_object(state, &aura, *host)
        })
        .collect();
    let player_options: Vec<_> = state
        .players
        .iter()
        .map(|player| player.id)
        .filter(|&player| crate::aura_bindings::can_attach_object_to_player(state, &aura, player))
        .collect();
    if options.is_empty() && player_options.is_empty() {
        entry.refusal = Some(super::Refusal::StayInZone);
        return None;
    }
    if options.is_empty() {
        return Some((
            Question::AuraHost,
            Pending::ChoosePlayer {
                player: entry.controller,
                options: player_options,
            },
        ));
    }
    if player_options.is_empty() {
        return Some((
            Question::AuraHost,
            Pending::ChooseCards {
                player: entry.controller,
                options,
                min: 1,
                max: 1,
                prompt: ChoicePrompt::NewHost { aura: entry.object },
                total: None,
            },
        ));
    }
    Some((
        Question::AuraHost,
        Pending::ChooseTargets {
            player: entry.controller,
            options,
            player_options,
            min: 1,
            max: 1,
            reason: crate::choice::TargetPrompt::Targets,
        },
    ))
}
