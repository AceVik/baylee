//! Facing a dilemma (CR 700.17): a player chooses one or more modes for a
//! spell or ability.

use crate::choice::CastModeKind;
use crate::event::GameEvent;
use crate::state::GameState;
use baylee_cards_dsl::{AbilityDef, KeywordAction, Trigger};
use baylee_core::ids::{DamageSourceRef, ObjectId, PlayerId};

impl GameState {
    /// `player` has chosen one or more modes for one spell or ability.
    pub(crate) fn note_dilemma(&mut self, player: PlayerId) {
        if self.per_turn.dilemmas_faced.0.tracked {
            self.per_turn.dilemmas_faced.0.items.push(player);
        }
        self.note_deed(player, baylee_cards_dsl::TurnDeed::FaceDilemma);
        self.note_performed(KeywordAction::FaceDilemma, player, None);
    }

    /// `player`'s spell or ability counters a spell, which is still on the
    /// stack.
    pub(crate) fn spell_countered(&mut self, spell: ObjectId, player: PlayerId) {
        self.journal
            .record(GameEvent::SpellCountered { object: spell });
        let countered = self.source_identity(spell);
        self.note_performed(KeywordAction::CounterSpell, player, countered);
    }

    /// Journals a keyword action somebody watches for
    /// ([`Trigger::Performs`]).
    pub(crate) fn note_performed(
        &mut self,
        action: KeywordAction,
        player: PlayerId,
        object: Option<DamageSourceRef>,
    ) {
        if self.watched_for(action) {
            self.journal.record(GameEvent::Performed {
                action,
                player,
                object,
            });
        }
    }

    /// `player` has milled these cards, each of them now where it went.
    pub(crate) fn note_milled(&mut self, player: PlayerId, cards: &[ObjectId]) {
        if !self.watched_for(KeywordAction::Mill) {
            return;
        }
        for &card in cards {
            let object = self.source_identity(card);
            self.journal.record(GameEvent::Performed {
                action: KeywordAction::Mill,
                player,
                object,
            });
        }
    }

    fn watched_for(&self, action: KeywordAction) -> bool {
        self.has_trigger_observer(
            |t| matches!(t, Trigger::Performs { action: watched, .. } if *watched == action),
        )
    }
}

/// Whether a spell cast this way had modes chosen for it (CR 700.2a). A card
/// with overload is written as two modes, its own cost being the second
/// (CR 702.96a), and prints none: its caster chooses a cost, not a mode.
pub(super) fn chose_modes(option: Option<CastModeKind>, abilities: &[AbilityDef]) -> bool {
    matches!(
        option,
        Some(CastModeKind::Mode(_) | CastModeKind::Modes(_) | CastModeKind::RepeatedModes(_))
    ) && abilities.iter().any(|ability| {
        ability
            .modal_spell()
            .is_some_and(|(modes, ..)| modes.iter().all(|mode| mode.cost_override.is_none()))
    })
}
