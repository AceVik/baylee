//! Cards an instruction exiled become cards "exiled with" its source
//! ([`Effect::LinkRemembered`]).
//!
//! [`Effect::LinkRemembered`]: baylee_cards_dsl::Effect::LinkRemembered

use super::{GameState, Resolution, subjects};
use crate::object::{LinkUntil, Rider};
use crate::zone::Zone;
use baylee_core::ids::{DamageSourceRef, ObjectId};

/// The bond of [`Effect::ExileTargetsWithSource`]: later abilities of the
/// same permanent find the cards (CR 607.2a), and nothing brings them back.
///
/// [`Effect::ExileTargetsWithSource`]: baylee_cards_dsl::Effect::ExileTargetsWithSource
pub(super) fn link_remembered(state: &mut GameState, res: &Resolution) {
    bind(state, res, None);
}

/// The same bond, and the cards go back to `from` as the source leaves the
/// battlefield (CR 610.3).
pub(super) fn hold_remembered(
    state: &mut GameState,
    res: &Resolution,
    from: baylee_cards_dsl::ZoneRef,
) {
    let back = match from {
        baylee_cards_dsl::ZoneRef::Hand => LinkUntil::HostLeavesToHand,
        baylee_cards_dsl::ZoneRef::Graveyard => LinkUntil::HostLeavesToGraveyard,
        _ => LinkUntil::HostLeaves,
    };
    bind(state, res, Some(back));
}

fn bind(state: &mut GameState, res: &Resolution, until: Option<LinkUntil>) {
    let Some(source) = state
        .recorded_ability_source(res.on_stack)
        .or_else(|| subjects::source(state, res))
        .or_else(|| {
            super::source_version(state, res).map(|version| DamageSourceRef {
                object: res.source,
                version,
            })
        })
    else {
        return;
    };
    let acquisition = subjects::acquisition(state, res);
    let exiled: Vec<ObjectId> = res
        .subject
        .remembered()
        .unwrap_or_default()
        .iter()
        .map(|card| card.reference)
        .filter(|card| {
            state.object(card.object).is_some_and(|object| {
                object.zone == Zone::Exile && object.version == card.version && object.is_card()
            })
        })
        .map(|card| card.object)
        .collect();
    let bonds = [
        Rider::ExiledWith {
            host: source.object,
            version: u16::try_from(source.version).unwrap_or(u16::MAX),
        },
        Rider::LinkedExile {
            source,
            acquisition,
        },
    ];
    for card in exiled {
        if let Some(card) = state.object_mut(card) {
            for bond in bonds {
                if !card.riders.contains(&bond) {
                    card.riders.push(bond);
                }
            }
            if until.is_some() {
                card.riders.push(Rider::Linked {
                    host: source.object,
                    until,
                });
            }
        }
    }
}
