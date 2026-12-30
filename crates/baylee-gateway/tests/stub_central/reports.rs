//! Report intake on the same loopback listener that signed the admission.
use super::Answer;
use serde_json::Value;

#[derive(Default)]
pub struct Desk {
    pub attempts: Vec<Value>,
    pub filed: usize,
    pub parts: Vec<Vec<u8>>,
    /// The answer to a report that carries `human`.
    pub refuse_human: Option<&'static str>,
    /// The bridge credential is wrong: every report is refused.
    pub refuse_all: bool,
}

impl Desk {
    pub(super) fn file(&mut self, body: &[u8]) -> Answer {
        let report: Value = serde_json::from_slice(body).unwrap();
        let human = report.get("human").is_some();
        self.attempts.push(report);
        if self.refuse_all {
            return (
                "401 Unauthorized",
                "text/plain",
                b"account request rejected\n".to_vec(),
            );
        }
        if human && let Some(status) = self.refuse_human {
            // An older Central refuses an unknown field on the bridge with
            // exactly the same 401 and body as an invalid credential.
            return (status, "text/plain", b"account request rejected\n".to_vec());
        }
        self.filed += 1;
        let receipt = format!(r#"{{"report_id":"{:032x}"}}"#, self.filed);
        ("201 Created", "application/json", receipt.into_bytes())
    }
}
