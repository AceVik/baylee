//! Match accepted neural rows against the converter, without a policy sidecar.
//! Other seats and forced answers still contribute to the passive history.
use super::{CastCoverage, fingerprint, row};
use crate::Plan;
use anyhow::{Context, Result, ensure};
use baylee_engine::choice::{ArrangePrompt, Pending};
use baylee_train::convert4::{
    Asks4, DecisionProbe, ReplayCheck, SeatInput11, TeamHands, stream_game4_asking,
};
use baylee_train::features4::{EncodedCandidates4, HeadKind4, PendingKind4};
use std::borrow::Cow;
use std::cell::RefCell;

mod frames;

#[derive(Default)]
pub(super) struct Verified {
    pub(super) casts: CastCoverage,
    pub(super) counts: Counts,
    pub(super) rows: Vec<serde_json::Value>,
}

struct Position {
    input_n: u64,
    seat_input: u32,
    step_cursor: u32,
    digest: Option<String>,
}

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
    casts: Option<String>,
    hash: String,
    kind: PendingKind4,
    trigger_order: bool,
    single_group: bool,
}

pub(super) struct Expected {
    pub(super) casts: CastCoverage,
    seat: u8,
    rows: Vec<Input>,
}

impl Expected {
    pub(super) fn new(seat: u8) -> Self {
        Self {
            casts: CastCoverage::default(),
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
        casts: Option<String>,
    ) {
        self.rows.push(Input {
            seq,
            casts,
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
        verified: &mut Verified,
        p: &SeatInput11<'_>,
        plan: &Plan,
        position: Option<Position>,
    ) -> Result<()> {
        let counts = &mut verified.counts;
        let index = counts.total();
        let Some(expected) = self.rows.get(index as usize) else {
            return Ok(());
        };
        let seq = expected.seq;
        if p.decision_seq < seq {
            return Ok(());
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
        let mut binding = serde_json::json!({
            "ordinal":index, "seat":self.seat, "decision_seq":seq, "row_sha256":expected.hash
        });
        let menu = if let Some(pos) = position {
            binding["kind"] = "converted".into();
            binding["input_n"] = pos.input_n.into();
            binding["seat_input"] = pos.seat_input.into();
            binding["step_cursor"] = pos.step_cursor.into();
            binding["frame_sha256"] = pos.digest.context("missing E11 probe digest")?.into();
            counts.converted += 1;
            Cow::Borrowed(p.cands)
        } else if expected.trigger_order {
            binding["kind"] = "trigger_order".into();
            counts.trigger_orders += 1;
            Cow::Owned(order_menu(p)?)
        } else if expected.single_group {
            binding["kind"] = "single_group".into();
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
        ensure!(
            verified.casts.observe(p.view, p.pending, p.state, &menu)? == expected.casts,
            "E11 cast projection mismatch at decision {seq}"
        );
        verified.rows.push(binding);
        Ok(())
    }

    pub(super) fn verify(self, record: &[u8], plan: &Plan) -> Result<Verified> {
        ensure!(!self.rows.is_empty(), "no neural inputs to verify");
        let frames = frames::Frames::new(self.seat);
        let progress = RefCell::new(Ok(Verified::default()));
        let inspect = |p: &SeatInput11<'_>, position| {
            let mut result = progress.borrow_mut();
            if let Ok(verified) = &mut *result
                && let Err(error) = self.advance(verified, p, plan, position)
            {
                *result = Err(error);
            }
        };
        let emitted = |p: &DecisionProbe<'_>| {
            if let Some(seat_input) = p.seat_input {
                inspect(
                    &SeatInput11 {
                        decision_seq: p.decision_seq,
                        seat: p.seat,
                        pending: p.pending,
                        view: p.view,
                        state: p.state,
                        cands: p.cands,
                    },
                    Some(Position {
                        input_n: p.input_n,
                        seat_input,
                        step_cursor: p.step_cursor,
                        digest: frames.probe(p),
                    }),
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
                forced_probe: Some(&|p| inspect(p, None)),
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
        if let Some(row) = self.rows.get(checked.counts.total() as usize) {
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
            let casts = CastCoverage::default()
                .observe(p.view, p.pending, p.state, p.cands)
                .unwrap();
            *first.borrow_mut() = Some((p.seat, p.decision_seq, good, changed, casts));
        })
        .map_err(anyhow::Error::msg)?;
        let (seat, seq, good, changed, casts) = first.into_inner().unwrap();
        let verify = |actor, seq, hash, casts| {
            let mut expected = Expected::new(actor);
            expected.rows.push(Input {
                seq,
                casts,
                hash,
                kind: PendingKind4::Priority,
                trigger_order: false,
                single_group: false,
            });
            expected.verify(&record, &plan)
        };
        let verified = verify(seat, seq, good.clone(), casts.clone())?;
        assert_eq!(verified.counts.converted, 1);
        assert_eq!(verified.counts.total(), 1);
        assert_eq!(verified.rows.len(), 1);
        let binding = &verified.rows[0];
        assert_eq!(binding["kind"], "converted");
        assert_eq!(binding["ordinal"], 0);
        assert_eq!(binding["seat"], seat);
        assert_eq!(binding["decision_seq"], seq);
        assert_eq!(binding["row_sha256"], good);
        assert_eq!(binding["frame_sha256"].as_str().unwrap().len(), 64);
        assert!(verify(seat, seq, good.clone(), Some("changed".into())).is_err());
        assert!(verify(seat ^ 1, seq, good.clone(), casts.clone()).is_err());
        assert!(verify(seat, u64::MAX, good, casts.clone()).is_err());
        assert!(verify(seat, seq, changed, casts).is_err());
        Ok(())
    }
}
