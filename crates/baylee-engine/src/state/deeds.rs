//! What players did this turn, for a sentence that asks later
//! ([`Amount::TimesDoneThisTurn`](baylee_cards_dsl::Amount::TimesDoneThisTurn)),
//! and each player's first spell of the game
//! ([`Condition::FirstSpellOfGame`](baylee_cards_dsl::Condition::FirstSpellOfGame)).
//! Both are kept only in a game with a card that asks.
use baylee_cards_dsl::{AbilityDef, ActivationZone, TurnDeed};
use baylee_core::ids::{DamageSourceRef, ObjectId, PlayerId};

use super::GameState;

impl GameState {
    /// Notes that `player` did `deed`.
    pub(crate) fn note_deed(&mut self, player: PlayerId, deed: TurnDeed) {
        if self.per_turn.deeds.tracked {
            self.per_turn.deeds.items.push((player, deed));
        }
    }

    /// Notes what activating this ability is, beyond an activation. The zone
    /// is the one the ability is activated in: its costs may have moved the
    /// card by now.
    pub(crate) fn note_activation(
        &mut self,
        player: PlayerId,
        ability: Option<&AbilityDef>,
        cycling: bool,
    ) {
        if !self.per_turn.deeds.tracked {
            return;
        }
        if cycling {
            self.note_deed(player, TurnDeed::Cycle);
        }
        if matches!(
            ability,
            Some(
                AbilityDef::Activated {
                    zone: ActivationZone::Graveyard,
                    ..
                } | AbilityDef::ActivatedConditional {
                    zone: ActivationZone::Graveyard,
                    ..
                } | AbilityDef::ModalActivated {
                    zone: ActivationZone::Graveyard,
                    ..
                }
            )
        ) {
            self.note_deed(player, TurnDeed::ActivateInGraveyard);
        }
    }

    /// Notes a spell `player` has cast, and that it came from a graveyard.
    pub(crate) fn note_cast(&mut self, player: PlayerId, spell: ObjectId, from_graveyard: bool) {
        if from_graveyard {
            self.note_deed(player, TurnDeed::CastFromGraveyard);
        }
        if self.first_spells.tracked
            && !self
                .first_spells
                .items
                .iter()
                .any(|(who, _)| *who == player)
            && let Some(cast) = self.source_identity(spell)
        {
            self.first_spells.items.push((player, cast));
        }
    }

    /// How often the players of `seats` did one of `deeds` this turn.
    pub(crate) fn times_done(&self, seats: &[PlayerId], deeds: &[TurnDeed]) -> u32 {
        let times = self
            .per_turn
            .deeds
            .items
            .iter()
            .filter(|(who, deed)| seats.contains(who) && deeds.contains(deed))
            .count();
        u32::try_from(times).unwrap_or(u32::MAX)
    }

    /// Whether `spell` is the first spell `you` cast this game: on the stack
    /// the very one, anywhere else nothing cast before it.
    pub(crate) fn is_first_spell(&self, spell: ObjectId, you: PlayerId) -> bool {
        let first: Option<DamageSourceRef> = self
            .first_spells
            .items
            .iter()
            .find(|(who, _)| *who == you)
            .map(|(_, cast)| *cast);
        if self
            .object(spell)
            .is_some_and(|object| object.zone == crate::zone::Zone::Stack)
        {
            first.is_some() && first == self.source_identity(spell)
        } else {
            first.is_none()
        }
    }
}
