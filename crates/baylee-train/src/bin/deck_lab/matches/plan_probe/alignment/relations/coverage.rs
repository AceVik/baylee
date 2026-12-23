//! One menu per accepted E11 decision. Keep links and their digest in memory.
use super::{EncodedCandidates4, EncodedState4, Pending, PlayerAction, PlayerView};
use super::{candidate_counts, creature_types, links, mana_cast_counts, pack_object_id};
use crate::matches::plan_probe::trace::fingerprint;
use anyhow::{Result, ensure};
use std::collections::{BTreeMap, BTreeSet};

/// One observation per linked spell and partner copy. The same partner may
/// be understood on one interaction axis and unsupported on the other.
#[derive(Default, serde::Serialize)]
struct InteractionCoverage {
    menus_with_match: u64,
    menus_with_contrast: u64,
    casts_with_match: u64,
    unknown_copies: u64,
    unmatched_copies: u64,
    matched_copies: u64,
}

impl InteractionCoverage {
    fn note_cast(&mut self, copies: usize, counts: Option<[usize; 2]>) {
        let [known, matches] = counts.unwrap_or_default();
        self.casts_with_match += u64::from(matches > 0);
        self.unknown_copies += (copies - known) as u64;
        self.unmatched_copies += (known - matches) as u64;
        self.matched_copies += matches as u64;
    }

    fn note_menu(&mut self, creatures: &[Option<[usize; 2]>]) {
        let mut hit = false;
        let mut miss = false;
        for &[known, matches] in creatures.iter().flatten() {
            // A cast with both matching and nonmatching partners is a hit.
            // Only a different cast can supply the known zero for contrast.
            if known > 0 {
                hit |= matches > 0;
                miss |= matches == 0;
            }
        }
        self.menus_with_match += u64::from(hit);
        self.menus_with_contrast += u64::from(hit && miss);
    }

    fn note_bonus_menu(&mut self, links: &[super::Link], counts: &[Option<[usize; 2]>]) {
        let sources: BTreeSet<_> = links
            .iter()
            .filter(|link| link.subtype_bonus == Some(true))
            .map(|link| link.partner)
            .collect();
        if sources.is_empty() {
            return;
        }
        self.menus_with_match += 1;
        // A nonmatching spell must miss against the same source. A blank
        // partner elsewhere or a spell that receives a different bonus
        // cannot supply the negative alternative.
        let contrast = links.iter().any(|link| {
            link.subtype_bonus == Some(false)
                && sources.contains(&link.partner)
                && matches!(counts[link.candidate], Some([known, 0]) if known > 0)
        });
        self.menus_with_contrast += u64::from(contrast);
    }
}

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
    mana_cast: InteractionCoverage,
    subtype_bonus: InteractionCoverage,
    subtype_sources: super::sources::Sources,
    subtype_hand: super::hand::HandSources,
}

impl CastCoverage {
    fn note_creature(
        &mut self,
        counts: Option<[usize; 4]>,
        mana: Option<[usize; 2]>,
        bonus: Option<[usize; 2]>,
    ) {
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
        self.mana_cast.note_cast(copies, mana);
        self.subtype_bonus.note_cast(copies, bonus);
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
        let bonuses = super::lord_counts(&links, menu.candidates.len());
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
                self.note_creature(counts[index], mana[index], bonuses[index]);
            } else {
                self.unsupported_casts += 1;
            }
        }
        self.missing_from_menu += hand.len() as u64;
        self.mana_cast.note_menu(&mana);
        self.subtype_bonus.note_bonus_menu(&links, &bonuses);
        let sources = self.subtype_sources.observe(view, state, &links);
        let held = self.subtype_hand.observe(view, pending, state, menu);
        // Bind the separate artifact probe to exact replay without mixing
        // its candidates or partner copies into the creature denominators.
        let artifacts = view
            .hand
            .iter()
            .any(|c| c.types == super::TypeSet::ARTIFACT && legal.castable.contains(&c.id))
            .then(|| super::artifact_mana_counts(view, pending, state, menu));
        // Check the static bonus rows independently from both triggers.
        fingerprint(&(
            links, counts, mana, artifacts, bonuses, sources, held, &*self,
        ))
        .map(Some)
    }
}

#[test]
fn contrast_requires_a_separate_known_miss_in_the_same_menu() {
    let mut totals = InteractionCoverage::default();
    let mixed = Some([3, 1]);
    let miss = Some([2, 0]);
    totals.note_menu(&[miss]);
    totals.note_menu(&[None, mixed, Some([0, 0])]);
    assert_eq!(totals.menus_with_match, 1);
    assert_eq!(totals.menus_with_contrast, 0);
    totals.note_menu(&[miss, mixed, Some([2, 2]), miss]);
    assert_eq!(totals.menus_with_match, 2);
    assert_eq!(totals.menus_with_contrast, 1);
}

#[test]
fn mixed_groups_count_each_copy_and_each_cast_once() {
    let mut totals = CastCoverage::default();
    totals.note_creature(None, None, None);
    totals.note_creature(Some([4, 3, 3, 2]), None, Some([3, 1]));
    totals.note_creature(Some([2, 0, 0, 0]), Some([2, 2]), None);
    assert_eq!(totals.unlinked_creatures, 1);
    assert_eq!(totals.linked_creatures, 2);
    assert_eq!(totals.casts_with_entry_match, 1);
    assert_eq!(totals.casts_with_shared_type, 1);
    assert_eq!(totals.partner_copies, 6);
    assert_eq!(totals.shared_type_copies, 3);
    assert_eq!(totals.unknown_entry_copies, 3);
    assert_eq!(totals.unmatched_entry_copies, 1);
    assert_eq!(totals.matched_entry_copies, 2);
    assert_eq!(totals.mana_cast.casts_with_match, 1);
    assert_eq!(totals.mana_cast.matched_copies, 2);
    assert_eq!(totals.mana_cast.unknown_copies, 4);
    assert_eq!(totals.mana_cast.unmatched_copies, 0);
    assert_eq!(totals.subtype_bonus.casts_with_match, 1);
    assert_eq!(totals.subtype_bonus.matched_copies, 1);
    assert_eq!(totals.subtype_bonus.unmatched_copies, 2);
    assert_eq!(totals.subtype_bonus.unknown_copies, 3);
    totals.note_creature(Some([6, 0, 0, 0]), Some([4, 1]), None);
    assert_eq!(totals.mana_cast.casts_with_match, 2);
    assert_eq!(totals.mana_cast.matched_copies, 3);
    assert_eq!(totals.mana_cast.unknown_copies, 6);
    assert_eq!(totals.mana_cast.unmatched_copies, 3);
}

#[test]
fn bonus_contrast_needs_a_known_miss_against_the_same_source() {
    use super::{Link, lord_counts};
    let link = |candidate, partner, subtype_bonus| Link {
        candidate,
        partner,
        copies: 2,
        shared_type: true,
        entry_counter: None,
        mana_cast_counter: None,
        subtype_bonus,
    };
    let mut totals = InteractionCoverage::default();
    let hit = link(1, 4, Some(true));
    let miss = link(2, 4, Some(false));
    for links in [
        vec![hit, link(2, 5, Some(false)), link(2, 4, None)],
        vec![link(2, 5, Some(true)), link(1, 4, Some(true)), miss],
    ] {
        totals.note_bonus_menu(&links, &lord_counts(&links, 3));
    }
    assert_eq!(totals.menus_with_match, 2);
    assert_eq!(totals.menus_with_contrast, 0);
    let links = [
        link(2, 4, Some(false)),
        link(1, 4, Some(true)),
        link(0, 4, Some(false)),
    ];
    totals.note_bonus_menu(&links, &lord_counts(&links, 3));
    assert_eq!(totals.menus_with_match, 3);
    assert_eq!(totals.menus_with_contrast, 1);
}
