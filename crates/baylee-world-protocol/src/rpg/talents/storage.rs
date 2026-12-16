//! Keep the original three fields and all existing rank and focus indices.
//! The wire format reserved 48 bits for additional single-rank nodes in
//! each hero and 18 bits for socket selections in each deck.

use super::{Loadout, RUNE_SHIFT, Rune, SLOTS, Talent, Talents, Tree, rune_capacity};

const INDIVIDUAL: usize = 26;
const RUNE_BITS: u32 = 3;
const RUNE_MASK: u32 = (1 << RUNE_BITS) - 1;
const _: () = {
    assert!(Talent::ALL.len() == INDIVIDUAL + (SLOTS - INDIVIDUAL) * 8);
    assert!(Rune::ALL.len() == RUNE_MASK as usize);
    assert!(Tree::ALL.len() * RUNE_BITS as usize + RUNE_SHIFT as usize == u32::BITS as usize);
    // A multi-rank node cannot be stored in a bit, and an opening flag
    // cannot share its position with a socket.
    let mut index = 0;
    while index < Talent::ALL.len() {
        let node = Talent::ALL[index];
        assert!(node as usize == index);
        assert!(index < INDIVIDUAL || node.max_rank() == 1);
        assert!(index < RUNE_SHIFT as usize || node.focus_cost() == 0);
        index += 1;
    }
};

/// Slot and mask for a single-rank talent beyond the original catalogue.
fn packed(index: usize) -> (usize, u8) {
    let bit = index - INDIVIDUAL;
    (INDIVIDUAL + bit / 8, 1 << (bit % 8))
}

impl Talents {
    /// Ranks learned, including abilities left out of the selected deck.
    pub fn rank(&self, node: Talent) -> u8 {
        let index = node as usize;
        if index < INDIVIDUAL {
            return self.ranks[index];
        }
        let (byte, mask) = packed(index);
        u8::from(self.ranks[byte] & mask != 0)
    }

    pub(super) fn set_rank(&mut self, node: Talent, rank: u8) {
        let index = node as usize;
        if index < INDIVIDUAL {
            self.ranks[index] = rank;
        } else {
            let (byte, mask) = packed(index);
            if rank == 0 {
                self.ranks[byte] &= !mask;
            } else {
                self.ranks[byte] |= mask;
            }
        }
    }
}

impl Loadout {
    pub(super) fn opening_bits(self) -> u32 {
        self.equipped & ((1 << RUNE_SHIFT) - 1)
    }

    pub(super) fn rune(self, tree: Tree) -> Option<Rune> {
        let shift = RUNE_SHIFT + RUNE_BITS * tree as u32;
        let code = (self.equipped >> shift) & RUNE_MASK;
        // Zero is the empty socket. Rune indices on the wire start at one.
        code.checked_sub(1).map(|id| Rune::ALL[id as usize])
    }

    pub(super) fn set_rune(&mut self, tree: Tree, rune: Option<Rune>) {
        let shift = RUNE_SHIFT + RUNE_BITS * tree as u32;
        let code = rune.map_or(0, |rune| 1 + rune as u32);
        self.equipped = (self.equipped & !(RUNE_MASK << shift)) | (code << shift);
    }

    pub(super) fn valid_runes(self, talents: &Talents, level: u8) -> bool {
        let mut seen = 0u8;
        for tree in Tree::ALL {
            if let Some(rune) = self.rune(tree) {
                let key = 1 << rune as u8;
                if talents.rank(tree.socket()) == 0 || seen & key != 0 {
                    return false;
                }
                seen |= key;
            }
        }
        seen.count_ones() <= u32::from(rune_capacity(level))
    }
}
