//! Route claims for decisions delivered to the assigned seat.
use super::{Hub, MAX_REPORTS, ipc, narrator, receipt_status, status};
use crate::seat::Report;
#[cfg(feature = "hosted-http")]
use baylee_seat::ranked::mcp::{Claim, Event, NOTE_CHARS};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;
use uuid::Uuid;

#[derive(Clone)]
pub(in crate::seat) enum Destination {
    Draft(PathBuf),
    #[cfg(feature = "hosted-http")]
    Gateway {
        lobby: baylee_seat::lobby::Lobby,
        chair: baylee_seat::lobby::Chair,
    },
    /// The Ranked runner that supervises this worker: it hears what the
    /// model says and passes it on to Central, never in the game's way.
    #[cfg(feature = "hosted-http")]
    Runner(Arc<Runner>),
}

/// The way to the supervising runner.
#[cfg(feature = "hosted-http")]
pub(in crate::seat) struct Runner {
    say: fn(&Event),
    playing: std::sync::atomic::AtomicBool,
}

#[cfg(feature = "hosted-http")]
impl Runner {
    pub(in crate::seat) fn new(say: fn(&Event)) -> Arc<Self> {
        Arc::new(Self {
            say,
            playing: std::sync::atomic::AtomicBool::new(false),
        })
    }

    /// The model's first question tells the runner that it plays.
    fn asked(&self, turn: u32) {
        if !self
            .playing
            .swap(true, std::sync::atomic::Ordering::AcqRel)
        {
            (self.say)(&Event::Playing { turn });
        }
    }

    /// A model's note, one line of at most [`NOTE_CHARS`].
    pub(super) fn note(&self, turn: u32, text: &str) {
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        let text: String = text.chars().take(NOTE_CHARS).collect();
        if !text.is_empty() {
            (self.say)(&Event::Note { turn, text });
        }
    }
}

pub(super) struct ReportReceipt {
    claim: Report,
    outcome: Option<Outcome>,
}

#[derive(Clone)]
pub(super) enum Evidence {
    Draft(Arc<baylee_seat::Request>),
    #[cfg(feature = "hosted-http")]
    Decision,
    #[cfg(feature = "hosted-http")]
    Asked {
        turn: u32,
        question: String,
    },
}

enum Outcome {
    Draft(Uuid),
    #[cfg(feature = "hosted-http")]
    Forwarded(String),
    #[cfg(feature = "hosted-http")]
    Reported,
}

impl Outcome {
    fn reply(&self) -> Value {
        match self {
            Self::Draft(id) => json!({"status":"saved_locally","report_id":id}),
            #[cfg(feature = "hosted-http")]
            Self::Forwarded(id) => json!({"status":"forwarded","report_id":id}),
            #[cfg(feature = "hosted-http")]
            Self::Reported => json!({"status":"reported"}),
        }
    }
}

impl Destination {
    pub(super) fn capture(&self, request: &baylee_seat::Request) -> Evidence {
        match self {
            Self::Draft(_) => Evidence::Draft(Arc::new(request.clone())),
            #[cfg(feature = "hosted-http")]
            Self::Gateway { .. } => Evidence::Decision,
            #[cfg(feature = "hosted-http")]
            Self::Runner(runner) => {
                runner.asked(request.view.turn);
                Evidence::Asked {
                    turn: request.view.turn,
                    question: baylee_seat::scripted::kind(&request.pending).to_owned(),
                }
            }
        }
    }

    async fn file(
        self,
        id: ipc::Id,
        claim: Report,
        evidence: Evidence,
        move_status: Option<&'static str>,
    ) -> Result<Outcome, &'static str> {
        match (self, evidence) {
            (Self::Draft(directory), Evidence::Draft(evidence)) => tokio::task::spawn_blocking(move || {
                let report_id = Uuid::now_v7();
                let mut narrator = narrator(&evidence);
                let full = narrator.wake(&evidence, &[], None);
                let text = json!({
                    "source": "mcp-seat", "untrusted": true, "status": "unverified",
                    "id": report_id, "build": baylee_build::short(), "seat": format!("P{}", id.seat + 1),
                    "claim": claim, "seat_evidence": full.text, "move_status": move_status
                });
                save_report(&directory, report_id, &text).map(|()| Outcome::Draft(report_id))
            }).await.ok().and_then(Result::ok).ok_or("report_not_saved"),
            #[cfg(feature = "hosted-http")]
            (Self::Gateway { lobby, chair }, Evidence::Decision) => {
                // The Gateway attaches its own record. The worker sends only the
                // claim and its decision anchor, without a second copy of the view.
                let body = json!({
                    "kind": "bug",
                    "text": format!("Observed:\n{}\n\nExpected:\n{}", claim.observed, claim.expected),
                    "client": {
                        "source": "mcp-seat", "untrusted": true, "build": baylee_build::short(),
                        "seat": id.seat, "decision_id": claim.decision_id, "rule": claim.rule,
                        "citation": claim.citation, "move_status": move_status
                    }
                });
                lobby.chair_report(&chair, body).await.map(Outcome::Forwarded).map_err(|_| "report_not_forwarded")
            }
            #[cfg(feature = "hosted-http")]
            (Self::Runner(runner), Evidence::Asked { turn, question }) => {
                (runner.say)(&Event::Fault {
                    claim: Box::new(Claim {
                        turn,
                        question,
                        kind: claim.kind,
                        cards: claim.cards,
                        observed: claim.observed,
                        expected: claim.expected,
                        rule: claim.rule,
                        citation: claim.citation,
                    }),
                });
                Ok(Outcome::Reported)
            }
            #[cfg(feature = "hosted-http")]
            _ => Err("unknown_evidence"),
        }
    }
}

impl Hub {
    pub(super) async fn report(self: &Arc<Self>, id: ipc::Id, report: Report) -> Value {
        if report.request_id == 0
            || !valid(&report.observed, 3000)
            || !valid(&report.expected, 3000)
            || report.citation.as_ref().is_some_and(|s| !valid(s, 800))
            || report.rule.as_ref().is_some_and(|s| !valid(s, 24))
            || report.kind.as_ref().is_some_and(|s| !valid(s, 24))
            || report.cards.len() > 4
            || report.cards.iter().any(|s| !valid(s, 200))
        {
            return status("invalid_report");
        }
        let Some(destination) = self.report_destination.clone() else {
            return status("reporting_disabled");
        };
        let (evidence, move_status) = {
            let mut state = self.state();
            let Some(binding) = state
                .bindings
                .get_mut(&id.seat)
                .filter(|b| b.id == id && b.reports)
            else {
                return status("reporting_disabled");
            };
            if let Some(previous) = binding.filed.get(&report.request_id) {
                return if previous.claim == report {
                    previous
                        .outcome
                        .as_ref()
                        .map_or_else(|| status("report_pending"), Outcome::reply)
                } else {
                    status("conflict")
                };
            }
            if binding.filed.len() >= MAX_REPORTS {
                return status("report_limit");
            }
            let Some(evidence) = binding.evidence.get(&report.decision_id).cloned() else {
                return status("unknown_evidence");
            };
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
                    claim: report.clone(),
                    outcome: None,
                },
            );
            (evidence, move_status)
        };
        let hub = Arc::clone(self);
        let request_id = report.request_id;
        tokio::spawn(async move {
            let outcome = destination.file(id, report, evidence, move_status).await;
            let reply = outcome
                .as_ref()
                .map_or_else(|failure| status(failure), Outcome::reply);
            if let Some(binding) = hub
                .state()
                .bindings
                .get_mut(&id.seat)
                .filter(|b| b.id == id)
            {
                if let Ok(outcome) = outcome {
                    if let Some(receipt) = binding.filed.get_mut(&request_id) {
                        receipt.outcome = Some(outcome);
                    }
                } else {
                    binding.filed.remove(&request_id);
                }
            }
            reply
        })
        .await
        .unwrap_or_else(|_| status("report_failed"))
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
