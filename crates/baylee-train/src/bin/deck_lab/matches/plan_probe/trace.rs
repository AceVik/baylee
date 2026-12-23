//! Ordered evidence for independently checking deck rows at replay time.
//! Inputs are limited to policy data. Hashes and ordinals are never features.

use super::{EntityFrame, PlayerView, alignment::relations::CastCoverage};
use anyhow::{Result, ensure};
use baylee_engine::choice::Pending;
use baylee_train::convert4::{ReplayCheck, verify_record4};
use baylee_train::failure_terminal::sha;
use baylee_train::features4::{EncodedCandidates4, EncodedState4};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

mod replay;

pub(in crate::matches) fn fingerprint(value: &impl Serialize) -> Result<String> {
    Ok(sha(&serde_json::to_vec(value)?))
}

#[derive(Serialize)]
pub(in crate::matches) struct Header<'a> {
    pub arm: &'a str,
    pub table: u32,
    pub seat: u8,
    pub format: &'a str,
    pub rules_revision: u16,
    pub deck_digest: [u8; 32],
    pub plan_sha256: String,
    pub export_sha256: &'a str,
}

#[derive(Serialize)]
pub(in crate::matches) struct Receipt {
    file: String,
    rows: u32,
    sha256: String,
    exact_record_sha256: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    replayed_e11_rows: Option<replay::Counts>,
    #[serde(skip_serializing_if = "Option::is_none")]
    e11_cast_coverage: Option<CastCoverage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    e11_bindings: Option<serde_json::Value>,
}

/// Check the engine trajectory separately from the policy input hashes.
/// The full record contains private information and stays in memory.
pub(super) fn exact_record(record: &[u8]) -> Result<String> {
    let check = verify_record4(record).map_err(|_| anyhow::anyhow!("deck game replay failed"))?;
    ensure!(
        check == ReplayCheck::Exact,
        "deck game requires exact replay"
    );
    Ok(sha(record))
}

pub(in crate::matches) struct Writer {
    file: String,
    sink: BufWriter<File>,
    digest: Sha256,
    rows: u32,
    last: Option<u64>,
    replay: Option<replay::Expected>,
}

// Include ordered group members, question and menu. Identical boards
// alone do not identify a decision. Replay rebuilds this row from scratch.
fn row(
    ordinal: u32,
    decision_seq: u64,
    pending: &Pending,
    state: &EncodedState4,
    menu: &EncodedCandidates4,
    frame: &EntityFrame,
) -> Result<serde_json::Value> {
    Ok(serde_json::json!({
        "ordinal":ordinal, "decision_seq":decision_seq,
        "pending_sha256":fingerprint(pending)?,
        "encoded_state_sha256":fingerprint(state)?,
        "candidates_sha256":fingerprint(menu)?,
        "frame":frame,
    }))
}

impl Writer {
    pub(in crate::matches) fn open(dir: &Path, header: &Header<'_>, replay: bool) -> Result<Self> {
        let file = format!("plan-{}-{}-{}.jsonl", header.table, header.arm, header.seat);
        let mut writer = Self {
            sink: BufWriter::new(File::create_new(dir.join(&file))?),
            file,
            digest: Sha256::new(),
            rows: 0,
            last: None,
            replay: replay.then(|| replay::Expected::new(header.seat)),
        };
        writer.line(&serde_json::json!({"schema":"deck_plan_trace_v1", "game":header}))?;
        Ok(writer)
    }

    fn line(&mut self, value: &impl Serialize) -> Result<()> {
        let mut bytes = serde_json::to_vec(value)?;
        bytes.push(b'\n');
        self.sink.write_all(&bytes)?;
        self.digest.update(bytes);
        Ok(())
    }

    pub(in crate::matches) fn record(
        &mut self,
        decision_seq: u64,
        view: &PlayerView,
        pending: &Pending,
        state: &EncodedState4,
        menu: &EncodedCandidates4,
        frame: &EntityFrame,
    ) -> Result<()> {
        ensure!(
            self.last.is_none_or(|n| n < decision_seq),
            "unordered decisions"
        );
        ensure!(
            frame.entities.len() == state.entity_feat.len().max(1),
            "wrong entity axis"
        );
        let row = row(self.rows, decision_seq, pending, state, menu, frame)?;
        self.line(&row)?;
        if let Some(replay) = &mut self.replay {
            let casts = replay.casts.observe(view, pending, state, menu)?;
            replay.record(decision_seq, fingerprint(&row)?, pending, menu, casts);
        }
        self.last = Some(decision_seq);
        self.rows += 1;
        Ok(())
    }

    pub(in crate::matches) fn finish(
        mut self,
        count: u32,
        record: &[u8],
        plan: &crate::Plan,
    ) -> Result<Receipt> {
        ensure!(self.rows == count, "incomplete plan trace");
        let sha256 = baylee_train_ops::files::hex(&self.digest.finalize());
        let mut replayed_e11_rows = None;
        let mut e11_cast_coverage = None;
        let mut e11_bindings = None;
        let exact_record_sha256 = if let Some(replay) = self.replay {
            let verified = replay.verify(record, plan)?;
            ensure!(
                verified.counts.total() == count && verified.rows.len() == count as usize,
                "incomplete E11 replay"
            );
            let record_digest = sha(record);
            let schema = "deck_plan_frames_v1";
            let seal = fingerprint(&(schema, &sha256, &record_digest, &verified.rows))?;
            replayed_e11_rows = Some(verified.counts);
            e11_cast_coverage = Some(verified.casts);
            e11_bindings = Some(serde_json::json!({
                "schema":schema, "rows":verified.rows, "sha256":seal
            }));
            record_digest
        } else {
            exact_record(record)?
        };
        self.sink.flush()?;
        self.sink.get_ref().sync_all()?;
        Ok(Receipt {
            file: self.file,
            rows: self.rows,
            sha256,
            exact_record_sha256,
            replayed_e11_rows,
            e11_cast_coverage,
            e11_bindings,
        })
    }
}
