//! Suspend with an announced number of time counters (CR 702.62a): the
//! special action that ends an activation written with
//! [`Effect::SuspendWithX`](baylee_cards_dsl::Effect::SuspendWithX).

use crate::engine::Engine;
use crate::object::Rider;
use crate::state::CardLookup;
use crate::zone::Zone;
use baylee_cards_dsl::CounterKind;
use baylee_core::ids::{ObjectId, PlayerId};

impl<L: CardLookup, D: crate::engine::LoopDetection> Engine<L, D> {
    /// The card was exiled as the last part of the price: it is there with
    /// `x` time counters at once, and the player keeps priority (CR 116.2f,
    /// CR 116.3).
    pub(super) fn finish_suspend_with_x(&mut self, player: PlayerId, card: ObjectId, x: u32) {
        if let Some(object) = self
            .state
            .object_mut(card)
            .filter(|object| object.zone == Zone::Exile)
        {
            object.riders.push(Rider::Suspend);
            object
                .counters
                .add(CounterKind::Time, u16::try_from(x).unwrap_or(u16::MAX));
        }
        self.after_action(player);
    }
}
