//! A spell an ability exiles as it resolves, instead of its card going to the
//! graveyard (`Effect::ExileEventSpellAsItResolves`).
//!
//! It is one of the "instead"s [`crate::choice::SpellEnding`] chooses among.
//! Where two abilities each say it of one spell, the first applies: the card
//! is not going to the graveyard any more, so the other finds nothing to
//! replace (CR 616.1f). `SpellEnding::Exile` stands for all of them, so the
//! player is not asked which of two such abilities it is.

use crate::event::Cause;
use crate::object::{GameObject, Rider};
use crate::state::{DelayedAction, DelayedTrigger, DelayedWhen, GameState};
use crate::zone::{Zone, ZoneLocation, ZonePosition};
use baylee_cards_dsl::{Effect, ExiledSpell, ExiledSpellThen, TargetSpec};
use baylee_core::ids::{DamageSourceRef, ObjectId, PlayerId};

static RETURNS: [Effect; 1] = [Effect::ReturnToHand {
    target: TargetSpec::EventObject,
}];

/// What an ability said of this spell, if its card would go to the graveyard
/// of the player whose ability that is.
pub(super) fn said_of(spell: &GameObject) -> Option<(PlayerId, DamageSourceRef, ExiledSpell)> {
    spell.riders.iter().find_map(|rider| match *rider {
        Rider::ExiledAsItResolves { by, source, what } if by == spell.owner => {
            Some((by, source, what))
        }
        _ => None,
    })
}

/// Exiles the resolving spell if an ability said so, and does the rest of
/// what it said with the card. Says whether it did.
pub(super) fn exile(state: &mut GameState, spell: ObjectId) -> bool {
    let Some((by, source, what)) = state.object(spell).and_then(said_of) else {
        return false;
    };
    let _ = state.move_object(
        spell,
        ZoneLocation::Exile(by),
        ZonePosition::Top,
        Cause::Effect,
    );
    // Another replacement may have had the card (CR 614.5).
    let Some(version) = state
        .object(spell)
        .filter(|card| card.zone == Zone::Exile)
        .map(|card| card.version)
    else {
        return true;
    };
    if let Some((kind, n)) = what.counter {
        crate::replacement::put_counters_by(state, by, spell, kind, u16::from(n));
    }
    match what.then {
        ExiledSpellThen::Stays => {}
        ExiledSpellThen::GainsSuspend => {
            if let Some(card) = state.object_mut(spell)
                && !card.riders.contains(&Rider::Suspend)
            {
                card.riders.push(Rider::Suspend);
            }
        }
        ExiledSpellThen::BecomesPlotted => {
            state.plot_card_into_exile(by, spell);
        }
        ExiledSpellThen::ReturnsToHandAtNextEndStep => {
            state.delayed.push(DelayedTrigger {
                controller: by,
                when: DelayedWhen::NextEndStep,
                action: DelayedAction::TriggerAbout {
                    source: source.object,
                    source_version: source.version,
                    effects: &RETURNS,
                    text: crate::text_changes::TextChangeMap::IDENTITY,
                    object: spell,
                    version,
                    subject: None,
                },
            });
        }
    }
    true
}
