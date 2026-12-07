//! Private report drafts for a decision actually offered to this seat.
use super::{Hub, MAX_REPORTS, ipc, narrator, receipt_status, status};
use crate::seat::Report;
use serde_json::{Value, json};
use std::sync::Arc;
use uuid::Uuid;

pub(super) struct ReportReceipt {
    id: Uuid,
    claim: Report,
    saved: bool,
}

impl Hub {
    pub(super) async fn report(self: &Arc<Self>, id: ipc::Id, report: Report) -> Value {
        if report.request_id == 0
            || !valid(&report.observed, 3000)
            || !valid(&report.expected, 3000)
            || report.citation.as_ref().is_some_and(|s| !valid(s, 800))
            || report.rule.as_ref().is_some_and(|s| !valid(s, 24))
        {
            return status("invalid_report");
        }
        let Some(directory) = self.report_directory.clone() else {
            return status("reporting_disabled");
        };
        let (report_id, evidence, move_status) = {
            let mut state = self.state();
            let Some(binding) = state
                .bindings
                .get_mut(&id.seat)
                .filter(|b| b.id == id && b.reports)
            else {
                return status("reporting_disabled");
            };
            if let Some(previous) = binding.filed.get(&report.request_id) {
                return if previous.claim != report {
                    status("conflict")
                } else if previous.saved {
                    json!({ "status": "saved_locally", "report_id": previous.id })
                } else {
                    status("report_pending")
                };
            }
            if binding.filed.len() >= MAX_REPORTS {
                return status("report_limit");
            }
            let Some(evidence) = binding.evidence.get(&report.decision_id).cloned() else {
                return status("unknown_evidence");
            };
            let report_id = Uuid::now_v7();
            let move_status = binding
                .moves
                .values()
                .rev()
                .find(|receipt| receipt.decision == report.decision_id)
                .and_then(|receipt| receipt.status)
                .map(receipt_status);
            binding.filed.insert(
                report.request_id,
                ReportReceipt {
                    id: report_id,
                    claim: report.clone(),
                    saved: false,
                },
            );
            (report_id, evidence, move_status)
        };
        let hub = Arc::clone(self);
        let request_id = report.request_id;
        tokio::spawn(async move {
            let saved = tokio::task::spawn_blocking(move || {
                let mut narrator = narrator(&evidence);
                let full = narrator.wake(&evidence, &[], None);
                let text = json!({
                    "source": "mcp-seat", "untrusted": true, "status": "unverified",
                    "id": report_id, "build": baylee_build::short(), "seat": format!("P{}", id.seat + 1),
                    "claim": report, "seat_evidence": full.text, "move_status": move_status
                });
                save_report(&directory, report_id, &text)
            }).await.is_ok_and(|result| result.is_ok());
            if let Some(binding) = hub.state().bindings.get_mut(&id.seat).filter(|b| b.id == id) {
                if saved {
                    if let Some(receipt) = binding.filed.get_mut(&request_id) { receipt.saved = true; }
                } else {
                    binding.filed.remove(&request_id);
                }
            }
            if saved { json!({ "status": "saved_locally", "report_id": report_id }) }
            else { status("report_not_saved") }
        }).await.unwrap_or_else(|_| status("report_not_saved"))
    }
}

fn save_report(directory: &std::path::Path, id: Uuid, text: &Value) -> std::io::Result<()> {
    use std::io::Write as _;
    std::fs::create_dir_all(directory)?;
    let writer = tempfile::NamedTempFile::new_in(directory)?;
    let mut writer = std::io::BufWriter::new(writer);
    serde_json::to_writer(&mut writer, text).map_err(std::io::Error::other)?;
    writer.flush()?;
    let file = writer
        .into_inner()
        .map_err(std::io::IntoInnerError::into_error)?;
    file.persist_noclobber(directory.join(format!("{id}.json")))
        .map_err(|e| e.error)?;
    Ok(())
}

fn valid(value: &str, max: usize) -> bool {
    !value.trim().is_empty()
        && value.len() <= max
        && !value
            .chars()
            .any(|c| c.is_control() && c != '\n' && c != '\t')
}
