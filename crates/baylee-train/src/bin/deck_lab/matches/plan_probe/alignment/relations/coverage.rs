//! One menu per accepted E11 decision. Keep links and their digest in memory.
use super::{EncodedCandidates4, EncodedState4, Pending, PlayerAction, PlayerView};
use super::{candidate_counts, creature_types, links, mana_cast_counts, pack_object_id};
use crate::matches::plan_probe::trace::fingerprint;
use anyhow::{Result, ensure};
use std::collections::BTreeMap;

#[derive(Default, serde::Serialize)]
pub(in crate::matches::plan_probe) struct CastCoverage {
    priority_menus: u64,
    menus_with_hand_casts: u64,
    legal_hand_casts: u64,
    missing_from_menu: u64,
    unsupported_casts: u64,
    unlinked_creatures: u64,
    linked_creatures: u64,
    casts_with_shared_type: u64,
    casts_with_entry_match: u64,
    partner_copies: u64,
    shared_type_copies: u64,
    unknown_entry_copies: u64,
    unmatched_entry_copies: u64,
    matched_entry_copies: u64,
}

impl CastCoverage {
    fn note_creature(&mut self, counts: Option<[usize; 4]>) {
        let Some([copies, shared, known, matches]) = counts else {
            self.unlinked_creatures += 1;
            return;
        };
        self.linked_creatures += 1;
        self.casts_with_shared_type += u64::from(shared > 0);
        self.casts_with_entry_match += u64::from(matches > 0);
        self.partner_copies += copies as u64;
        self.shared_type_copies += shared as u64;
        self.unknown_entry_copies += (copies - known) as u64;
        self.unmatched_entry_copies += (known - matches) as u64;
        self.matched_entry_copies += matches as u64;
    }

    /// Compare the ordered projection and running denominators, even when
    /// there are no links. A legal cast may be truncated from the menu.
    pub(in crate::matches::plan_probe) fn observe(
        &mut self,
        view: &PlayerView,
        pending: &Pending,
        state: &EncodedState4,
        menu: &EncodedCandidates4,
    ) -> Result<Option<String>> {
        let Pending::Priority { legal, .. } = pending else {
            return Ok(None);
        };
        ensure!(pending.asked() == Some(view.seat), "wrong priority seat");
        self.priority_menus += 1;
        let mut hand = BTreeMap::new();
        for held in &view.hand {
            if legal.castable.contains(&held.id) {
                ensure!(
                    hand.insert(pack_object_id(held.id), held).is_none(),
                    "duplicate hand object"
                );
            }
        }
        self.menus_with_hand_casts += u64::from(!hand.is_empty());
        self.legal_hand_casts += hand.len() as u64;
        let links = links(view, pending, state, menu);
        let counts = candidate_counts(&links, menu.candidates.len());
        let mana = mana_cast_counts(&links, menu.candidates.len());
        for (index, item) in menu.candidates.iter().enumerate() {
            let Some(PlayerAction::CastSpell { card }) = item.action else {
                continue;
            };
            if !view.hand.iter().any(|held| held.id == card) {
                continue;
            }
            let Some(held) = hand.remove(&pack_object_id(card)) else {
                anyhow::bail!("duplicate or illegal hand cast");
            };
            if creature_types(held).is_some() {
                self.note_creature(counts[index]);
            } else {
                self.unsupported_casts += 1;
            }
        }
        self.missing_from_menu += hand.len() as u64;
        fingerprint(&(links, counts, mana, &*self)).map(Some)
    }
}

#[test]
fn mixed_groups_count_each_copy_and_each_cast_once() {
    let mut totals = CastCoverage::default();
    totals.note_creature(None);
    totals.note_creature(Some([4, 3, 3, 2]));
    totals.note_creature(Some([2, 0, 0, 0]));
    assert_eq!(totals.unlinked_creatures, 1);
    assert_eq!(totals.linked_creatures, 2);
    assert_eq!(totals.casts_with_entry_match, 1);
    assert_eq!(totals.casts_with_shared_type, 1);
    assert_eq!(totals.partner_copies, 6);
    assert_eq!(totals.shared_type_copies, 3);
    assert_eq!(totals.unknown_entry_copies, 3);
    assert_eq!(totals.unmatched_entry_copies, 1);
    assert_eq!(totals.matched_entry_copies, 2);
}
