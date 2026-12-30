//! A role is the player's own even when someone else controls their turn.
//! Only the player gets the menu. A single answer commits the choice and
//! the reveal, so even a counter of an ability has no response window.
use super::{
    CardLookup, Engine, GrantedActionId, GrantedActionOffer, LegalActions, PlayerId,
    SpecialActionCost, SpecialActionTiming,
};
use crate::choice::{GrantedActionKind, Pending};
use crate::zone::ZoneLocation;
use baylee_core::ids::{DamageSourceRef, ObjectId};
use baylee_core::types::TypeSet;

fn offer(choice: Option<DamageSourceRef>, counter: bool, forced: bool) -> GrantedActionOffer {
    // The upper half is outside the range of ordinary counted grants.
    // Keep an object distinct from a later incarnation at the same slot.
    let key = choice.map_or(0, |r| {
        u64::from(r.object.slot())
            + 1
            + (u64::from(r.object.generation()) << 25)
            + ((u64::from(r.version) & 0x1fff_ffff) << 33)
    });
    GrantedActionOffer {
        id: GrantedActionId::new((1 << 63) | key),
        source: DamageSourceRef {
            object: ObjectId::NO_SOURCE,
            version: 0,
        },
        ability: None,
        timing: SpecialActionTiming::Priority,
        cost: SpecialActionCost::Mana(baylee_core::mana::ManaCost::ZERO),
        effect: match choice {
            Some(choice) if forced => GrantedActionKind::ForcedTraitor { choice, counter },
            _ => GrantedActionKind::RevealTraitor { choice, counter },
        },
    }
}

impl<L: CardLookup, D: crate::engine::LoopDetection> Engine<L, D> {
    fn may_reveal(&self, player: PlayerId) -> bool {
        self.state.has_reveal_action(player)
            && !self.state.has_left(player)
            && self.mana_window.is_none()
            && self.controlled_actor(player) == player
            && crate::casting::may_begin_casting(&self.state, player)
            && crate::casting::timing_allows(
                &self.state,
                player,
                TypeSet::INSTANT,
                baylee_cards_dsl::KeywordSet::EMPTY,
            )
    }

    pub(in crate::engine) fn offer_reveal(&self, player: PlayerId, legal: &mut LegalActions) {
        if !self.may_reveal(player) {
            return;
        }
        let forced = self
            .state
            .traitor_table()
            .is_some_and(|t| t.revealed.is_some());
        let start = legal.granted_actions.len();
        // These are choices made on reveal. No spell or ability targets
        // the permanent, so shroud and the truce do not exclude it.
        for id in self.state.battlefield_seen() {
            if let Some(obj) = self.state.object(id)
                && !obj.characteristics().types.contains(TypeSet::LAND)
            {
                legal
                    .granted_actions
                    .push(offer(self.state.source_identity(id), false, forced));
            }
        }
        for &id in self.state.zones.list(ZoneLocation::Stack) {
            legal
                .granted_actions
                .push(offer(self.state.source_identity(id), true, forced));
        }
        if !forced && legal.granted_actions.len() == start {
            legal.granted_actions.push(offer(None, false, false));
        }
    }

    pub(super) fn take_reveal(&mut self, player: PlayerId, id: GrantedActionId) -> bool {
        if id.get() < (1 << 63) || !self.may_reveal(player) {
            return false;
        }
        let Pending::Priority { legal, .. } = &self.pending else {
            return false;
        };
        let Some((choice, counter)) = legal
            .granted_actions
            .iter()
            .find(|offer| offer.id == id)
            .and_then(|offer| offer.effect.traitor_choice())
        else {
            return false;
        };
        if choice.is_some_and(|r| self.state.source_identity(r.object) != Some(r))
            || !self.state.turn_up(player)
        {
            return false;
        }
        if let Some(r) = choice {
            if counter {
                crate::resolve::counter_on_reveal(&mut self.state, r.object, player);
            } else {
                crate::sba::destroy(&mut self.state, r.object);
            }
        }
        true
    }
}
