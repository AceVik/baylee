//! Verify the replay receipt against the exact bytes of each live JSONL row.
//! The emitted Step4 digest is opaque here. No private records are available.
use super::{Counts, TraceRow, fingerprint, is_digest};
use anyhow::{Context, Result, ensure};
use baylee_train_ops::files::hex;
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const SCHEMA: &str = "deck_plan_frames_v1";

#[derive(Deserialize)]
struct Position {
    input_n: u64,
    seat_input: u32,
    step_cursor: u32,
}

pub(super) struct Bindings<'a> {
    rows: std::slice::Iter<'a, Value>,
    seat: u8,
    last: Option<Position>,
    expected: Counts,
    observed: Counts,
}

impl<'a> Bindings<'a> {
    pub(super) fn read(receipt: &'a Value, header: &Value) -> Result<Option<Self>> {
        let Some(binding) = receipt.get("e11_bindings") else {
            return Ok(None);
        };
        ensure!(
            binding.as_object().is_some_and(|obj| obj.len() == 3)
                && binding["schema"] == SCHEMA
                && receipt["exact_record_sha256"]
                    .as_str()
                    .is_some_and(is_digest),
            "invalid E11 binding context"
        );
        let rows = binding["rows"].as_array().context("missing E11 bindings")?;
        let seal = fingerprint(&json!([
            SCHEMA,
            receipt["sha256"],
            receipt["exact_record_sha256"],
            rows
        ]))?;
        ensure!(binding["sha256"] == seal, "E11 binding SHA-256 differs");
        Ok(Some(Self {
            rows: rows.iter(),
            seat: serde_json::from_value(header["game"]["seat"].clone())?,
            last: None,
            expected: serde_json::from_value(receipt["replayed_e11_rows"].clone())?,
            observed: Counts::default(),
        }))
    }

    pub(super) fn check(&mut self, row: &TraceRow, bytes: &[u8]) -> Result<()> {
        let binding = self.rows.next().context("missing E11 binding")?;
        let fields = binding.as_object().context("invalid E11 binding")?.len();
        ensure!(
            binding["ordinal"] == row.ordinal
                && binding["decision_seq"] == row.decision_seq
                && binding["seat"] == self.seat
                && binding["row_sha256"] == hex(&Sha256::digest(bytes)),
            "E11 binding differs at ordinal {}",
            row.ordinal
        );
        // All five common fields are mandatory. Only converted decisions
        // carry the four additional frame fields, even if a field is null.
        match binding["kind"].as_str() {
            Some("trigger_order") if fields == 5 => self.observed.trigger_orders += 1,
            Some("single_group") if fields == 5 => self.observed.single_groups += 1,
            Some("converted") if fields == 9 => {
                let cursor = Position::deserialize(binding)?;
                ensure!(
                    binding["frame_sha256"].as_str().is_some_and(is_digest),
                    "invalid E11 frame digest"
                );
                ensure!(
                    self.last.as_ref().is_none_or(|last| {
                        cursor.input_n > last.input_n
                            && cursor.seat_input > last.seat_input
                            && cursor.step_cursor > last.step_cursor
                    }),
                    "unordered E11 frame at ordinal {}",
                    row.ordinal
                );
                self.last = Some(cursor);
                self.observed.converted += 1;
            }
            _ => anyhow::bail!("invalid E11 binding fields at ordinal {}", row.ordinal),
        }
        Ok(())
    }

    pub(super) fn finish(self, rows: u32) -> Result<()> {
        ensure!(
            rows > 0 && self.rows.len() == 0,
            "E11 binding length differs"
        );
        ensure!(self.observed == self.expected, "E11 binding counts differ");
        Ok(())
    }
}
