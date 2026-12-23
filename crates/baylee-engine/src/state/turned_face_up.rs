//! What a permanent says about being turned face up, and what forbids it.

use super::GameState;
use crate::object::GameObject;
use baylee_cards_dsl::{AbilityDef, Modifier, ReplacementRule};
use baylee_core::ids::ObjectId;

impl GameState {
    /// Whether an effect says this face-down permanent can't be turned face
    /// up (`Modifier::CantBeTurnedFaceUp`).
    pub(crate) fn stays_face_down(&self, object: &GameObject) -> bool {
        self.effects.iter().any(|effect| {
            effect.modifier == Modifier::CantBeTurnedFaceUp
                && crate::effects::applies_to(self, effect, object)
        })
    }

    /// "As this creature is turned face up, put ... counters on it"
    /// (CR 708.11), before anything sees it face up. One that has no
    /// abilities once it is face up says nothing.
    pub(crate) fn as_turned_face_up(&mut self, id: ObjectId) {
        let Some(list) = self.printed_ability_list(id) else {
            return;
        };
        let rules: Vec<_> = list
            .abilities
            .iter()
            .filter_map(|ability| match ability {
                AbilityDef::Replacement(ReplacementRule::TurnedFaceUpWithCounters {
                    kind,
                    amount,
                }) => Some((*kind, *amount)),
                _ => None,
            })
            .collect();
        if rules.is_empty() {
            return;
        }
        self.refresh_characteristics();
        let Some(object) = self.object(id) else {
            return;
        };
        let current = object.characteristics();
        if current.abilities_lost.is_some() || current.rules_text_lost {
            return;
        }
        let controller = object.controller;
        for (kind, amount) in rules {
            let context = crate::eval::live_context(self, id);
            let amount = crate::eval::amount_with_context(&amount, self, controller, context, None);
            let amount = u16::try_from(amount).unwrap_or(u16::MAX);
            crate::entry::put_counters(self, controller, id, kind, amount);
        }
    }
}
