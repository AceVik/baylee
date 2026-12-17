//! Line up confirmed blockers in their own lane. Drafts only step forward:
//! moving the other cards sideways would take them out from under the pointer.

use super::{Duel, ObjectId, STAGE_STEP, SeatSlot, TableLayout, Vec2, across};
use baylee_client_core::board::{BoardModel, Lane};
use baylee_client_core::layout::{CARD_SPAN, LaneKind, LanePacking};
use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct Formation {
    // Sum and count: a creature blocking several attackers stands between them.
    targets: BTreeMap<ObjectId, (Vec2, usize)>,
}

impl Formation {
    /// Resolve from the packed destinations, independent of pod order, frame
    /// rate and the camera. Never chase a card still gliding to its destination.
    pub(super) fn read(duel: &Duel, board: &BoardModel, layout: &TableLayout) -> Self {
        let mut formation = Self::default();
        let Some(view) = duel.view.as_ref().filter(|v| !v.combat.blockers.is_empty()) else {
            return formation;
        };
        let mut attackers: BTreeMap<_, _> = view
            .combat
            .blockers
            .iter()
            .map(|pair| (pair.attacker, None))
            .collect();
        for pod in &board.pods {
            let Some(slot) = layout.shown(pod.player) else {
                continue;
            };
            let Some(lane) = pod
                .lanes
                .iter()
                .find(|lane| lane.kind == LaneKind::Creatures)
            else {
                continue;
            };
            if !lane
                .groups
                .iter()
                .any(|g| attackers.contains_key(&g.representative))
            {
                continue;
            }
            let packing = lane.pack(slot);
            let window = packing.window(duel.rows.first((pod.player, lane.kind)));
            let front = slot.lane_center(lane.kind) + slot.forward() * (STAGE_STEP * slot.scale);
            let axis = across(slot) * (slot.scale * slot.battlefield_card_scale());
            for i in window.shown {
                if let Some(position) = attackers.get_mut(&lane.groups[i].representative) {
                    *position = Some(front + axis * (packing.offsets[i] + window.shift));
                }
            }
        }
        for pair in &view.combat.blockers {
            if let Some(&Some(position)) = attackers.get(&pair.attacker) {
                let entry = formation.targets.entry(pair.blocker).or_default();
                entry.0 += position;
                entry.1 += 1;
            }
        }
        formation
    }

    /// Keep the scroll window, section boundaries, pile footprints and
    /// attachment gaps intact. The normal placement pass still computes
    /// plate room and z-order from the final cells.
    pub(super) fn arrange(
        &self,
        slot: &SeatSlot,
        lane: &Lane,
        packing: &mut LanePacking,
    ) -> Option<Vec<usize>> {
        if self.targets.is_empty()
            || slot.parked
            || lane.kind != LaneKind::Creatures
            || packing.overflowing
            || !lane
                .groups
                .iter()
                .any(|g| self.targets.contains_key(&g.representative))
        {
            return None;
        }
        let center = slot.lane_center(lane.kind);
        let scale = slot.scale.max(1e-3) * slot.battlefield_card_scale();
        let axis = across(slot);
        let aims: Vec<_> = lane
            .groups
            .iter()
            .map(|g| {
                self.targets
                    .get(&g.representative)
                    .map(|&(sum, count)| (sum / count as f32 - center).dot(axis) / scale)
            })
            .collect();
        let mut order: Vec<_> = (0..aims.len()).collect();
        let plain = |i: usize| {
            let group = &lane.groups[i];
            !group.is_stack() && group.attached.is_empty()
        };
        for run in order.chunk_by_mut(|&a, &b| {
            plain(a) && plain(b) && lane.groups[a].section == lane.groups[b].section
        }) {
            if run.len() > 1 {
                match_cells(run, &packing.offsets, &aims);
            }
        }
        let edge = (slot.lane_width() / scale - CARD_SPAN) * 0.5;
        if let Some(&last) = packing.offsets.last().filter(|&&last| last < edge) {
            // pack_gaps centres the entire row, including a pile's left reach.
            distribute(&mut packing.offsets, &order, &aims, edge - last);
        }
        Some(order)
    }
}

/// Left-to-right matching in the defender's frame, reserving a distinct cell
/// for each remaining blocker. Equal targets retain their board order.
fn match_cells(run: &mut [usize], offsets: &[f32], aims: &[Option<f32>]) {
    let mut blockers: Vec<_> = run
        .iter()
        .filter_map(|&i| aims[i].map(|x| (i, x)))
        .collect();
    if blockers.is_empty() {
        return;
    }
    blockers.sort_by(|a, b| a.1.total_cmp(&b.1));
    let start = run[0];
    let mut idle = (start..start + run.len()).filter(|&i| aims[i].is_none());
    let mut first = 0;
    let mut remaining = blockers.len();
    for (index, target) in blockers {
        let last = run.len() - remaining;
        while first < last && target > offsets[start + first].midpoint(offsets[start + first + 1]) {
            run[first] = idle.next().expect("a cell free of blockers");
            first += 1;
        }
        run[first] = index;
        first += 1;
        remaining -= 1;
    }
    for (cell, index) in run[first..].iter_mut().zip(idle) {
        *cell = index;
    }
}

/// Adjacent cells can only move *apart*. Pool conflicting shifts at their
/// mean, so two blockers straddle one attacker and wider fights can spread
/// independently. Idle neighbours move only as far as clearance requires.
fn distribute(offsets: &mut [f32], order: &[usize], aims: &[Option<f32>], margin: f32) {
    struct Cluster {
        first: usize,
        last: usize,
        shift: f32,
        count: usize,
    }
    let mut clusters = Vec::<Cluster>::new();
    for (i, &index) in order.iter().enumerate() {
        let Some(x) = aims[index] else { continue };
        let mut group = Cluster {
            first: i,
            last: i,
            shift: x - offsets[i],
            count: 1,
        };
        while let Some(prev) = clusters.pop_if(|prev| prev.shift > group.shift) {
            group.first = prev.first;
            group.count += prev.count;
            group.shift += (prev.shift - group.shift) * prev.count as f32 / group.count as f32;
        }
        clusters.push(group);
    }
    let mut next = 0;
    let mut left = -margin;
    for group in clusters {
        let shift = group.shift.clamp(-margin, margin);
        for offset in &mut offsets[next..group.first] {
            *offset += 0.0_f32.clamp(left, shift);
        }
        for offset in &mut offsets[group.first..=group.last] {
            *offset += shift;
        }
        next = group.last + 1;
        left = shift;
    }
    for offset in &mut offsets[next..] {
        *offset += left.max(0.0);
    }
}
