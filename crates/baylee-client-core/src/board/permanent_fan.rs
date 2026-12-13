//! Individual access to one pile while preserving the engine's object IDs.

use super::{BoardModel, HashSet, ObjectId, PlayerView, Registry, card_group, wear_shown_prints};

/// Keep the old representative on the felt. A page pulls at most five
/// more cards from beneath it, leaving the rest as one counted group.
const EXTRA: usize = 5;

/// The public permanents temporarily shown separately on one lane.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PermanentFan {
    anchor: ObjectId,
    start: usize,
    shown: Vec<ObjectId>,
    total: usize,
}

impl PermanentFan {
    /// Ask for the first page. [`Self::open`] validates this against the
    /// fresh projection before the scene sees a single card.
    pub fn first(anchor: ObjectId) -> Self {
        Self {
            anchor,
            start: 1,
            shown: Vec::new(),
            total: 0,
        }
    }

    /// The permanent at the head of the original pile.
    pub fn anchor(&self) -> ObjectId {
        self.anchor
    }

    /// Whether this was a card drawn out of the pile.
    pub fn pulled(&self, id: ObjectId) -> bool {
        self.shown.contains(&id)
    }

    /// Last card to bring into view on an overflowing row.
    pub fn last(&self) -> Option<ObjectId> {
        self.shown.last().copied()
    }

    /// Visit every member of even a very large group without ever
    /// materialising that many extra cards. A final press closes the fan.
    pub fn next_page(&self) -> Option<Self> {
        let start = self.start + self.shown.len();
        (start < self.total).then(|| Self {
            start,
            ..Self::first(self.anchor)
        })
    }

    /// Shift activation of an opened pile still means the complete group.
    pub fn whole(&self, board: &BoardModel, id: ObjectId) -> Option<Vec<ObjectId>> {
        if self.anchor != id && !self.pulled(id) {
            return None;
        }
        let mut ids = board.group(self.anchor)?.members.clone();
        if self.start > ids.len() || ids.len() + self.shown.len() != self.total {
            return None;
        }
        ids.splice(self.start..self.start, self.shown.iter().copied());
        Some(ids)
    }

    /// Split a newly built board. If a target, tap, move or change of
    /// perspective has divided the original pile, close instead of carrying
    /// a stale face, offer, or ID into the new view.
    pub fn open(
        &mut self,
        board: &mut BoardModel,
        view: &PlayerView,
        activatable: &HashSet<ObjectId>,
        reg: Registry<'_>,
    ) -> bool {
        for lane in board.pods.iter_mut().flat_map(|pod| &mut pod.lanes) {
            let Some(i) = lane
                .groups
                .iter()
                .position(|g| g.representative == self.anchor)
            else {
                continue;
            };
            let pile = &mut lane.groups[i];
            let total = pile.count();
            if self.start >= total
                || pile.status.is_face_down()
                || !pile.attached.is_empty()
                || (self.total != 0 && self.total != total)
            {
                return false;
            }
            let end = (self.start + EXTRA).min(total);
            let slice = &pile.members[self.start..end];
            if !self.shown.is_empty() && self.shown != slice {
                return false;
            }
            let mut cards = Vec::with_capacity(slice.len());
            for &id in slice {
                let Some(obj) = view.object(id).filter(|o| !o.status.is_face_down()) else {
                    return false;
                };
                let mut card = card_group(
                    obj,
                    None,
                    activatable.contains(&id),
                    pile.proposed,
                    pile.section,
                    reg,
                );
                wear_shown_prints(&mut card, view, reg);
                cards.push(card);
            }
            self.total = total;
            self.shown.clear();
            self.shown.extend(pile.members.drain(self.start..end));
            pile.activatable = pile.members.iter().all(|id| activatable.contains(id));
            let after_pile = i + 1;
            lane.groups.splice(after_pile..after_pile, cards);
            return true;
        }
        false
    }
}
