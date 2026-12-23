//! Cards exiled to pay for an ability (Kylox's Voltstrider's "Collect
//! evidence 6: …").

use super::{CardLookup, Engine, ObjectId, Zone};
use crate::event::{Cause, GameEvent};
use crate::object::Rider;
use baylee_core::ids::DamageSourceRef;

impl<L: CardLookup, D: crate::engine::LoopDetection> Engine<L, D> {
    /// Makes the cards the payment since `since` exiled cards "exiled with"
    /// `source` (CR 607.2a), the source itself aside.
    pub(super) fn link_exiled_costs(&mut self, source: DamageSourceRef, since: u64) {
        // COMPAT(rules_revision 6): below it no price left a bond behind.
        if self.state.rules_revision < 6 {
            return;
        }
        let exiled: Vec<ObjectId> = self
            .state
            .journal
            .entries()
            .iter()
            .filter(|entry| entry.seq > since)
            .filter_map(|entry| match entry.event {
                GameEvent::ZoneChanged {
                    object,
                    to: Zone::Exile,
                    cause: Cause::Cost,
                    ..
                } if object != source.object => Some(object),
                _ => None,
            })
            .collect();
        let bonds = [
            Rider::ExiledWith {
                host: source.object,
                version: u16::try_from(source.version).unwrap_or(u16::MAX),
            },
            Rider::LinkedExile {
                source,
                acquisition: 0,
            },
        ];
        for card in exiled {
            let Some(card) = self
                .state
                .object_mut(card)
                .filter(|card| card.zone == Zone::Exile && card.is_card())
            else {
                continue;
            };
            for bond in bonds {
                if !card.riders.contains(&bond) {
                    card.riders.push(bond);
                }
            }
        }
    }
}
