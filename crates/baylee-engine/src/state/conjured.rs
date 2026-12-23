//! Cards an effect brings into the game that no deck contains
//! ([`Effect::Conjure`]).

use super::reads::printed_pt_cda;
use super::setup::has_offboard_static;
use super::{CardLookup, GameState, SetupError};
use crate::event::Cause;
use crate::object::{CardRef, GameObject, ObjectKind};
use crate::zone::{Zone, ZoneLocation, ZonePosition};
use baylee_cards_dsl::{AbilityDef, CardDef, Effect};
use baylee_core::ids::{CardIndex, DamageSourceRef, ObjectId, PlayerId, PrintRef};
use std::sync::Arc;

/// The cards the abilities of `def` can conjure.
fn conjured_by(def: &CardDef) -> Vec<CardIndex> {
    let mut found = Vec::new();
    let mut seen = 0;
    for face in 0..def.faces.len() {
        for ability in def.abilities_for_face(face) {
            let mut look = |effects: &'static [Effect]| {
                Effect::walk(effects, &mut seen, &mut |effect| {
                    if let Effect::Conjure(what) = effect {
                        found.extend_from_slice(what.cards);
                    }
                });
            };
            match ability {
                AbilityDef::Spell { effects, .. }
                | AbilityDef::Activated { effects, .. }
                | AbilityDef::ActivatedConditional { effects, .. }
                | AbilityDef::Triggered { effects, .. }
                | AbilityDef::Loyalty { effects, .. }
                | AbilityDef::SagaChapter { effects, .. } => look(effects),
                AbilityDef::ModalSpell { modes, .. }
                | AbilityDef::Modal { modes, .. }
                | AbilityDef::ModalActivated { modes, .. }
                | AbilityDef::ModalTriggered { modes, .. } => {
                    for mode in *modes {
                        look(mode.effects);
                    }
                }
                _ => {}
            }
        }
    }
    found
}

impl GameState {
    /// Admits what `def` can conjure, and what that can conjure, before the
    /// game begins: a resolution finds a card's rules only in the game's own
    /// table.
    pub(super) fn admit_conjured(
        &mut self,
        def: &'static CardDef,
        lookup: &impl CardLookup,
    ) -> Result<(), SetupError> {
        for card in conjured_by(def) {
            if !self.bases.cards.contains_key(&card) {
                let made = lookup.card(card).ok_or(SetupError::UnknownCard(card))?;
                self.card_base(made, card);
                self.admit_printed_card(card, lookup)?;
            }
        }
        Ok(())
    }

    /// Creates a card owned by `owner` and puts it where it goes, on the
    /// battlefield attached to `host` if there is one. `None` where it may
    /// not go there; then there is no such card.
    pub(crate) fn conjure(
        &mut self,
        owner: PlayerId,
        card: CardIndex,
        to: ZoneLocation,
        host: Option<DamageSourceRef>,
    ) -> Option<ObjectId> {
        let def = self.bases.card(card)?;
        let base = self.card_base(def, card);
        let printed = CardRef {
            index: card,
            print: PrintRef::UNKNOWN,
        };
        if let Some(host) = host {
            let aura = GameObject::new_card(ObjectId::NO_SOURCE, owner, printed, Arc::clone(&base));
            if !crate::aura_bindings::can_attach_prospective_object(self, &aura, host.object) {
                return None;
            }
        }
        let timestamp = self.next_timestamp();
        let id = self.arena.insert_with(|id| {
            let mut object = GameObject::new_card(id, owner, printed, base);
            object.timestamp = timestamp;
            object.controlled_since = timestamp;
            object.zone = Zone::OutsideGame;
            if to == ZoneLocation::Battlefield {
                object.kind = ObjectKind::Permanent;
            }
            object.attached_to = host.map(|host| host.object);
            object
        });
        if has_offboard_static(def) {
            self.offboard_static_candidates.push(id);
        }
        if let Some(modifier) = printed_pt_cda(def) {
            self.printed_pt_cda.push((id, modifier));
        }
        let _ = self.move_object(id, to, ZonePosition::Top, Cause::Effect);
        if self
            .object(id)
            .is_some_and(|object| object.zone != Zone::OutsideGame)
            || self.entries.contains(id)
        {
            return Some(id);
        }
        // "Can't enter the battlefield": it stays outside the game, where
        // nobody's card is waiting.
        self.offboard_static_candidates.retain(|&other| other != id);
        self.printed_pt_cda.retain(|&(other, _)| other != id);
        self.arena.remove(id);
        None
    }
}
