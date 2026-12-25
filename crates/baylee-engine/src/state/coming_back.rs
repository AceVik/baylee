//! Cards in exile that return to the battlefield by themselves: "exile target
//! creature, return it at the beginning of the next end step".

use super::{DelayedAction, GameState};
use crate::object::{GameObject, Rider};
use crate::zone::Zone;
use baylee_cards_dsl::Effect;
use baylee_core::ids::{DamageSourceRef, ObjectId};

impl GameState {
    /// Whether `card` lies in exile and a delayed triggered ability still to
    /// come puts it onto the battlefield under its owner's control
    /// (`CR 603.7`).
    ///
    /// Only what the rules will do at a named time: a card exiled "until" its
    /// host leaves waits for something that may never happen.
    #[must_use]
    pub fn comes_back_from_exile(&self, card: ObjectId) -> bool {
        self.object(card)
            .filter(|object| object.zone == Zone::Exile)
            .is_some_and(|object| {
                self.delayed
                    .iter()
                    .any(|waiting| returns(&waiting.action, card, object))
            })
    }
}

fn returns(action: &DelayedAction, card: ObjectId, object: &GameObject) -> bool {
    let this = DamageSourceRef {
        object: card,
        version: object.version,
    };
    // "Return the cards exiled this way": the link to the source says which.
    let linked = |source: ObjectId, effects: &[Effect]| {
        effects.contains(&Effect::ReturnLinkedToBattlefield)
            && object
                .riders
                .iter()
                .any(|rider| matches!(rider, Rider::Linked { host, .. } if *host == source))
    };
    match action {
        DelayedAction::ReturnToBattlefield { card, version } => {
            this.object == *card && this.version == *version
        }
        DelayedAction::ReturnExiledGroup { objects, .. } => objects.contains(&this),
        DelayedAction::FlickerformReturn { host, auras, .. } => {
            *host == this || auras.contains(&this)
        }
        DelayedAction::Trigger {
            source, effects, ..
        }
        | DelayedAction::TriggerAbout {
            source, effects, ..
        } => linked(*source, effects),
        DelayedAction::GeneralTrigger(spec) => linked(spec.source, spec.effects),
        _ => false,
    }
}
