//! Check what the converter actually emits, after its per-seat buffer.
//! Only fingerprints survive the probe callback. No new targets or records.
use super::fingerprint;
use anyhow::{Result, ensure};
use baylee_train::cardstructure::refs::candidate_refs;
use baylee_train::convert4::{DecisionProbe, Step4};
use baylee_train::features4::{Candidate4, PendingKind4};
use std::cell::RefCell;
use std::collections::VecDeque;

fn probe_digest(p: &DecisionProbe<'_>) -> Result<String> {
    let candidates = &p.cands.candidates;
    let coordinates = (
        p.game_id,
        p.seat,
        p.step_cursor,
        p.seat_input,
        Some(p.input_n),
        p.turn,
    );
    fingerprint(&(
        coordinates,
        p.source,
        p.state,
        p.cands.head as u8,
        PendingKind4::of(p.pending) as u8,
        candidates.iter().map(|c| &c.feat).collect::<Vec<_>>(),
        candidates.iter().map(|c| c.entity_idx).collect::<Vec<_>>(),
        candidates
            .iter()
            .map(|c| c.rel_seat_idx)
            .collect::<Vec<_>>(),
        candidates.iter().map(|c| c.card_id).collect::<Vec<_>>(),
        candidates
            .iter()
            .map(Candidate4::named_face)
            .collect::<Vec<_>>(),
        candidates.iter().map(|c| c.ability_idx).collect::<Vec<_>>(),
        candidates
            .iter()
            .map(|c| candidate_refs(c, p.state))
            .collect::<Vec<_>>(),
        &p.cands.pairs,
        p.target,
    ))
}

#[cfg(test)]
mod tests;

fn frame_digest(s: &Step4) -> Result<String> {
    let coordinates = (
        s.game_id,
        s.seat,
        s.step_cursor,
        s.seat_input,
        s.record_input_n,
        s.turn,
    );
    fingerprint(&(
        coordinates,
        s.provenance.source,
        &s.state,
        s.head,
        s.pending_kind,
        &s.cand_feat,
        &s.cand_entity_idx,
        &s.cand_rel_seat_idx,
        &s.cand_card_id,
        &s.cand_face_id,
        &s.cand_ability_idx,
        &s.cand_rule_refs,
        &s.pairs,
        &s.target,
    ))
}

pub(super) struct Frames {
    seat: u8,
    // The converter may see the next decision before emitting the previous
    // one. Its final flush can emit a decision with is_terminal set.
    waiting: RefCell<VecDeque<Result<String>>>,
}

impl Frames {
    pub(super) fn new(seat: u8) -> Self {
        Self {
            seat,
            waiting: RefCell::default(),
        }
    }

    pub(super) fn probe(&self, p: &DecisionProbe<'_>) -> Option<String> {
        if p.seat != self.seat || p.seat_input.is_none() {
            return None;
        }
        let expected = probe_digest(p);
        let digest = expected.as_ref().ok().cloned();
        self.waiting.borrow_mut().push_back(expected);
        digest
    }

    pub(super) fn check(&self, step: &Step4) -> Result<(), String> {
        if step.seat != self.seat || step.seat_input.is_none() {
            return Ok(());
        }
        let expected = self.waiting.borrow_mut().pop_front();
        if step.is_decision
            && let Some(Ok(digest)) = expected
            && frame_digest(step).is_ok_and(|actual| actual == digest)
        {
            return Ok(());
        }
        Err("E11 decision frame differs from probe".into())
    }

    pub(super) fn finish(self) -> Result<()> {
        ensure!(
            self.waiting.into_inner().is_empty(),
            "missing E11 decision frame"
        );
        Ok(())
    }
}
