//! Recording every graph call a player makes (`hw_capture4`): the rows go to a
//! [`baylee_driver::rowdump`] file, so an execution provider can be timed and
//! checked against the CPU on the very inputs the net was asked.

use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

use baylee_driver::rowdump::{DumpRow, RowMeta, RowWriter};

use super::NetPlayer4;
use super::inference::StepRow;
use crate::features4::EncodedCandidates4;

enum Destination {
    File(RowWriter<BufWriter<File>>),
    #[cfg(feature = "deck-lab")]
    Decision(Option<Box<DumpRow>>),
}

/// Where a player's graph calls are written.
pub struct RowCapture4 {
    destination: Destination,
    game: u32,
    seat: u8,
    decisions: u64,
    observations: u64,
}

impl RowCapture4 {
    /// Starts a dump at `path` with `header`.
    ///
    /// # Errors
    /// When the file cannot be created or written.
    pub fn create(path: &Path, header: &serde_json::Value) -> anyhow::Result<Self> {
        let file = File::create(path)?;
        Ok(Self {
            destination: Destination::File(RowWriter::new(BufWriter::new(file), header)?),
            game: 0,
            seat: 0,
            decisions: 0,
            observations: 0,
        })
    }

    /// Keep a single decision in memory for an offline deck projection check.
    /// Install immediately before acting, detach before handling the answer.
    #[cfg(feature = "deck-lab")]
    #[must_use]
    pub const fn one_decision() -> Self {
        Self {
            destination: Destination::Decision(None),
            game: 0,
            seat: 0,
            decisions: 0,
            observations: 0,
        }
    }

    /// Consume the inputs of the graph call for one accepted action.
    ///
    /// # Errors
    /// Rejects file captures, observations, missing calls and repeated decisions.
    #[cfg(feature = "deck-lab")]
    pub fn into_decision(self) -> anyhow::Result<DumpRow> {
        match self.destination {
            Destination::Decision(Some(row)) if self.decisions == 1 && self.observations == 0 => {
                Ok(*row)
            }
            _ => anyhow::bail!("expected exactly one captured policy decision"),
        }
    }

    /// The game and seat the next rows belong to.
    pub const fn set_context(&mut self, game: u32, seat: u8) {
        self.game = game;
        self.seat = seat;
    }

    /// Decision rows (`K > 0`) written so far.
    pub const fn decisions(&self) -> u64 {
        self.decisions
    }

    /// Observation rows (`K = 0`) written so far.
    pub const fn observations(&self) -> u64 {
        self.observations
    }

    pub(super) fn record(
        &mut self,
        row: &StepRow,
        cands: &EncodedCandidates4,
        graph: u8,
        d_model: usize,
    ) -> anyhow::Result<()> {
        let meta = RowMeta {
            game: self.game,
            seat: self.seat,
            k: row.k_val,
            graph,
            head: cands.head as u8,
            pending_kind: cands.pending_kind as u8,
            candidates: u32::try_from(cands.candidates.len())?,
            pairs: u32::try_from(cands.pairs.len())?,
            label: format!("{:?}/{:?}", cands.pending_kind, cands.head),
        };
        if row.k_val == 0 {
            self.observations += 1;
        } else {
            self.decisions += 1;
        }
        let captured = DumpRow {
            meta,
            tensors: row.dump_tensors(d_model)?,
        };
        match &mut self.destination {
            Destination::File(writer) => writer.write(&captured),
            #[cfg(feature = "deck-lab")]
            Destination::Decision(slot) => {
                anyhow::ensure!(
                    self.decisions == 1 && self.observations == 0,
                    "expected one isolated policy decision"
                );
                *slot = Some(Box::new(captured));
                Ok(())
            }
        }
    }

    /// Flushes the dump.
    ///
    /// # Errors
    /// When flushing fails.
    pub fn finish(self) -> anyhow::Result<()> {
        match self.destination {
            Destination::File(writer) => writer.finish()?,
            #[cfg(feature = "deck-lab")]
            Destination::Decision(_) => anyhow::bail!("expected a file capture"),
        };
        Ok(())
    }
}

impl NetPlayer4 {
    /// Records every graph call from now on into `capture`; `None` stops it
    /// and hands the capture back.
    pub fn set_capture(&mut self, capture: Option<RowCapture4>) -> Option<RowCapture4> {
        std::mem::replace(&mut self.capture, capture)
    }

    /// The capture, to set its game and seat.
    pub const fn capture_mut(&mut self) -> Option<&mut RowCapture4> {
        self.capture.as_mut()
    }
}

#[cfg(all(test, feature = "deck-lab"))]
mod tests {
    use super::*;
    use crate::features4::{Candidate4, EncodedState4, HeadKind4, PendingKind4};
    use crate::netplay4::RECURRENT_SLOTS;

    #[test]
    fn memory_capture_requires_one_decision_and_preserves_every_tensor() -> anyhow::Result<()> {
        let state = EncodedState4::default();
        let menu = EncodedCandidates4 {
            head: HeadKind4::SingleChoice,
            pending_kind: PendingKind4::Priority,
            min_choices: 1,
            max_choices: 1,
            candidates: vec![Candidate4::default(); 2],
            pairs: Vec::new(),
            pair_objects: Vec::new(),
        };
        let make = |k| StepRow::pack(&state, &menu, &[0.25; RECURRENT_SLOTS * 4], k, 7, None);
        let decision = make(2)?;
        let mut capture = RowCapture4::one_decision();
        capture.set_context(4, 1);
        capture.record(&decision, &menu, 2, 4)?;
        let inputs = capture.into_decision()?;
        assert_eq!(
            (inputs.meta.game, inputs.meta.seat, inputs.meta.k),
            (4, 1, 2)
        );
        assert_eq!(inputs.tensors, decision.dump_tensors(4)?);
        assert!(RowCapture4::one_decision().into_decision().is_err());
        let mut mixed = RowCapture4::one_decision();
        assert!(mixed.record(&make(0)?, &menu, 0, 4).is_err());
        assert!(mixed.into_decision().is_err());
        let mut duplicate = RowCapture4::one_decision();
        duplicate.record(&decision, &menu, 2, 4)?;
        assert!(duplicate.record(&decision, &menu, 2, 4).is_err());
        assert!(duplicate.into_decision().is_err());
        Ok(())
    }
}
