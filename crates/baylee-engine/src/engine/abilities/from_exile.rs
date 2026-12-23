//! Abilities that work while their card is in exile (Torrent Elemental,
//! Mister Immortal).

use super::{CardLookup, Engine, ObjectId, PlayerId, Status, Zone};

impl<L: CardLookup, D: crate::engine::LoopDetection> Engine<L, D> {
    /// Whether `player` may use what `card` can do from exile: it lies there
    /// and is theirs. A card exiled face down has no abilities to use.
    pub(super) fn works_from_exile(&self, player: PlayerId, card: ObjectId) -> bool {
        self.state.object(card).is_some_and(|o| {
            o.zone == Zone::Exile && o.owner == player && !o.status.contains(Status::FACE_DOWN)
        })
    }
}
