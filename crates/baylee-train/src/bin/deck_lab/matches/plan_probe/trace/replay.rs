//! Match accepted neural rows against the converter, without a policy sidecar.
//! Other seats and forced answers still contribute to the passive history.
use super::{fingerprint, row};
use crate::Plan;
use anyhow::{Result, ensure};
use baylee_engine::choice::{ArrangePrompt, Pending};
use baylee_train::convert4::{
    Asks4, DecisionProbe, ReplayCheck, SeatInput11, TeamHands, stream_game4_asking,
};
use baylee_train::features4::{EncodedCandidates4, HeadKind4, PendingKind4};
use std::borrow::Cow;
use std::cell::RefCell;

mod frames;

/// Count real conversion frames separately from input-only comparisons.
#[derive(Clone, Copy, Default, serde::Serialize)]
pub(super) struct Counts {
    converted: u32,
    trigger_orders: u32,
    single_groups: u32,
}

impl Counts {
    pub(super) fn total(self) -> u32 {
        self.converted + self.trigger_orders + self.single_groups
    }
}

#[cfg(feature = "onnx")]
fn order_menu(p: &SeatInput11<'_>) -> Result<EncodedCandidates4> {
    let orderings =
        baylee_train::netplay4::strict_orderings11(p.state, p.pending, &p.view.trigger_order)
            .ok_or_else(|| anyhow::anyhow!("no strict neural ordering at {}", p.decision_seq))?;
    let mut menu = p.cands.clone();
    menu.candidates = orderings;
    Ok(menu)
}

#[cfg(not(feature = "onnx"))]
fn order_menu(_: &SeatInput11<'_>) -> Result<EncodedCandidates4> {
    anyhow::bail!("strict order replay requires onnx")
}

// Strict inference can ask the network about an order or a single group
// even when value-only conversion omits the decision. Report only the
// shape of a missing input, never a private question or candidate.
struct Input {
    seq: u64,
    hash: String,
    kind: PendingKind4,
    trigger_order: bool,
    single_group: bool,
}

pub(super) struct Expected {
    seat: u8,
    rows: Vec<Input>,
}

impl Expected {
    pub(super) fn new(seat: u8) -> Self {
        Self {
            seat,
            rows: Vec::new(),
        }
    }

    pub(super) fn record(
        &mut self,
        seq: u64,
        hash: String,
        pending: &Pending,
        menu: &EncodedCandidates4,
    ) {
        self.rows.push(Input {
            seq,
            hash,
            kind: PendingKind4::of(pending),
            trigger_order: matches!(
                pending,
                Pending::Arrange {
                    prompt: ArrangePrompt::TriggerOrder,
                    ..
                }
            ),
            single_group: matches!(menu.head, HeadKind4::SingleChoice)
                && matches!(menu.candidates.as_slice(), [c] if c.group_object_ids.len() > 1),
        });
    }

    fn missing(row: &Input) -> anyhow::Error {
        anyhow::anyhow!(
            "missing neural decision {} ({:?}, trigger_order={}, single_group={})",
            row.seq,
            row.kind,
            row.trigger_order,
            row.single_group
        )
    }

    fn advance(
        &self,
        mut counts: Counts,
        p: &SeatInput11<'_>,
        plan: &Plan,
        forced: bool,
    ) -> Result<Counts> {
        let index = counts.total();
        let Some(expected) = self.rows.get(index as usize) else {
            return Ok(counts);
        };
        let seq = expected.seq;
        if p.decision_seq < seq {
            return Ok(counts);
        }
        if p.decision_seq != seq {
            return Err(Self::missing(expected));
        }
        ensure!(
            p.seat == self.seat && p.view.seat.get() == self.seat,
            "wrong actor at decision {seq}"
        );
        // Only reconstruct an omitted input when the live policy really
        // used the net at this sequence. Never manufacture a training frame.
        let menu = if !forced {
            counts.converted += 1;
            Cow::Borrowed(p.cands)
        } else if expected.trigger_order {
            counts.trigger_orders += 1;
            Cow::Owned(order_menu(p)?)
        } else if expected.single_group {
            counts.single_groups += 1;
            Cow::Borrowed(p.cands)
        } else {
            return Err(Self::missing(expected));
        };
        let frame = super::super::alignment::project(plan, p.view, p.state);
        let actual = row(index, seq, p.pending, p.state, &menu, &frame)?;
        ensure!(
            fingerprint(&actual)? == expected.hash,
            "E11 input mismatch at decision {seq}"
        );
        Ok(counts)
    }

    pub(super) fn verify(self, record: &[u8], plan: &Plan) -> Result<Counts> {
        ensure!(!self.rows.is_empty(), "no neural inputs to verify");
        let frames = frames::Frames::new(self.seat);
        let progress = RefCell::new(Ok(Counts::default()));
        let inspect = |p: &SeatInput11<'_>, forced| {
            let mut result = progress.borrow_mut();
            if let Ok(counts) = *result {
                *result = self.advance(counts, p, plan, forced);
            }
        };
        let emitted = |p: &DecisionProbe<'_>| {
            frames.probe(p);
            if p.seat_input.is_some() {
                inspect(
                    &SeatInput11 {
                        decision_seq: p.decision_seq,
                        seat: p.seat,
                        pending: p.pending,
                        view: p.view,
                        state: p.state,
                        cands: p.cands,
                    },
                    false,
                );
            }
        };
        let check = stream_game4_asking(
            record,
            0,
            true,
            None,
            None,
            None,
            false,
            11,
            None,
            TeamHands::Private,
            Asks4 {
                value_only: true,
                probe: Some(&emitted),
                forced_probe: Some(&|p| inspect(p, true)),
                ..Default::default()
            },
            |step| frames.check(&step),
        )
        .map_err(|_| anyhow::anyhow!("E11 conversion failed"))?;
        frames.finish()?;
        ensure!(
            check.replay_check == ReplayCheck::Exact,
            "E11 replay must be exact"
        );
        let checked = progress.into_inner()?;
        if let Some(row) = self.rows.get(checked.total() as usize) {
            return Err(Self::missing(row));
        }
        Ok(checked)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::matches::plan_probe::{
        alignment,
        tests::{bear_preset, finished_record},
    };
    use baylee_train::convert4::probe_decisions4;

    pub(super) fn seat_record() -> Result<Vec<u8>> {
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
        Ok(record)
    }

    #[test]
    fn replay_binds_sequence_actor_and_projected_rows() -> Result<()> {
        let (plan, _) = bear_preset();
        let record = seat_record()?;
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
            expected.rows.push(Input {
                seq,
                hash,
                kind: PendingKind4::Priority,
                trigger_order: false,
                single_group: false,
            });
            expected.verify(&record, &plan)
        };
        let counts = verify(seat, seq, good.clone())?;
        assert_eq!(counts.converted, 1);
        assert_eq!(counts.total(), 1);
        assert!(verify(seat ^ 1, seq, good.clone()).is_err());
        assert!(verify(seat, u64::MAX, good).is_err());
        assert!(verify(seat, seq, changed).is_err());
        Ok(())
    }
}
