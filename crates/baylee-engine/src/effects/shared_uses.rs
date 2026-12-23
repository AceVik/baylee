//! Grants made together that may be used only so many times between them:
//! "until end of turn, you may play one of those cards". Each card has its
//! own effect, and the uses are counted here.

use super::EffectTable;
use baylee_core::ids::EffectId;

/// Effects registered one after the other, and the uses left to them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct SharedUses {
    first: EffectId,
    last: EffectId,
    left: u8,
}

impl SharedUses {
    fn holds(&self, id: EffectId) -> bool {
        self.first <= id && id <= self.last
    }
}

impl EffectTable {
    /// Lets the effects from `first` to `last` be used `uses` times in all.
    pub(crate) fn share_uses(&mut self, first: EffectId, last: EffectId, uses: u8) {
        self.shared.push(SharedUses {
            first,
            last,
            left: uses,
        });
    }

    /// Whether `id` is one of several grants that share their uses.
    pub(crate) fn shares_uses(&self, id: EffectId) -> bool {
        self.shared.iter().any(|shared| shared.holds(id))
    }

    /// One use of `id`; the last one ends every grant it was shared with.
    pub(crate) fn spend_shared_use(&mut self, id: EffectId) {
        let Some(shared) = self.shared.iter_mut().find(|shared| shared.holds(id)) else {
            return;
        };
        shared.left = shared.left.saturating_sub(1);
        if shared.left == 0 {
            let spent = *shared;
            self.remove_where(|effect| spent.holds(effect.id));
        }
    }

    /// Forgets the shares whose effects have all ended.
    pub(super) fn drop_ended_shares(&mut self) {
        if self.shared.is_empty() {
            return;
        }
        let mut shared = std::mem::take(&mut self.shared);
        shared.retain(|shared| {
            self.effects
                .iter()
                .chain(&self.parked)
                .any(|effect| shared.holds(effect.id))
        });
        self.shared = shared;
    }

    /// The shares, for `GameState::snapshot_hash`.
    pub(crate) fn shared_uses(&self) -> &[SharedUses] {
        &self.shared
    }
}
