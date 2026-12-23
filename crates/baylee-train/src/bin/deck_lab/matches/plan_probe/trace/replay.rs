//! Match accepted neural rows against the converter, without a policy sidecar.
//! Other seats and forced answers still contribute to the passive history.
use super::{fingerprint, row};
use crate::Plan;
use anyhow::{Result, ensure};
use baylee_train::convert4::{DecisionProbe, ReplayCheck, TeamHands, probe_decisions4};
use std::cell::RefCell;

pub(super) struct Expected {
    seat: u8,
    rows: Vec<(u64, String)>,
}

impl Expected {
    pub(super) fn new(seat: u8) -> Self {
        Self {
            seat,
            rows: Vec::new(),
        }
    }

    pub(super) fn record(&mut self, seq: u64, hash: String) {
        self.rows.push((seq, hash));
    }

    fn advance(&self, index: usize, p: &DecisionProbe<'_>, plan: &Plan) -> Result<usize> {
        let Some((seq, expected)) = self.rows.get(index) else {
            return Ok(index);
        };
        if p.decision_seq < *seq {
            return Ok(index);
        }
        ensure!(p.decision_seq == *seq, "missing neural decision {seq}");
        ensure!(
            p.seat == self.seat && p.view.seat.get() == self.seat && p.seat_input.is_some(),
            "wrong actor at decision {seq}"
        );
        let frame = super::super::alignment::project(plan, p.view, p.state);
        let actual = row(
            u32::try_from(index)?,
            *seq,
            p.pending,
            p.state,
            p.cands,
            &frame,
        )?;
        ensure!(
            fingerprint(&actual)? == *expected,
            "E11 input mismatch at decision {seq}"
        );
        Ok(index + 1)
    }

    pub(super) fn verify(self, record: &[u8], plan: &Plan) -> Result<u32> {
        ensure!(!self.rows.is_empty(), "no neural inputs to verify");
        let progress = RefCell::new(Ok(0));
        let check = probe_decisions4(record, 0, None, TeamHands::Private, &|p| {
            let mut result = progress.borrow_mut();
            if let Ok(index) = *result {
                *result = self.advance(index, p, plan);
            }
        })
        .map_err(|_| anyhow::anyhow!("E11 conversion failed"))?;
        ensure!(check == ReplayCheck::Exact, "E11 replay must be exact");
        let checked = progress.into_inner()?;
        ensure!(
            checked == self.rows.len(),
            "unmatched neural input at row {checked}"
        );
        Ok(u32::try_from(checked)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::matches::plan_probe::{
        alignment,
        tests::{bear_preset, finished_record},
    };

    #[test]
    fn replay_binds_sequence_actor_and_projected_rows() -> Result<()> {
        let (plan, _) = bear_preset();
        // As in the converter's net_game fixture, mark the answers as
        // submitted by a seat. No weights or behavior sidecar are involved.
        let mut record = Vec::new();
        for line in finished_record()
            .split(|&b| b == b'\n')
            .filter(|l| !l.is_empty())
        {
            let mut item: serde_json::Value = serde_json::from_slice(line)?;
            if item["kind"] == "input" {
                item["by"] = "seat".into();
            }
            serde_json::to_writer(&mut record, &item)?;
            record.push(b'\n');
        }
        let first = RefCell::new(None);
        probe_decisions4(&record, 0, None, TeamHands::Private, &|p| {
            if first.borrow().is_some() {
                return;
            }
            let mut frame = alignment::project(&plan, p.view, p.state);
            let hash = |frame: &super::super::EntityFrame| {
                fingerprint(&row(0, p.decision_seq, p.pending, p.state, p.cands, frame).unwrap())
                    .unwrap()
            };
            let good = hash(&frame);
            frame.entities[0] = Some([9.0; 4]);
            let changed = hash(&frame);
            *first.borrow_mut() = Some((p.seat, p.decision_seq, good, changed));
        })
        .map_err(anyhow::Error::msg)?;
        let (seat, seq, good, changed) = first.into_inner().unwrap();
        let verify = |actor, seq, hash| {
            let mut expected = Expected::new(actor);
            expected.record(seq, hash);
            expected.verify(&record, &plan)
        };
        assert_eq!(verify(seat, seq, good.clone())?, 1);
        assert!(verify(seat ^ 1, seq, good.clone()).is_err());
        assert!(verify(seat, u64::MAX, good).is_err());
        assert!(verify(seat, seq, changed).is_err());
        Ok(())
    }
}
