//! A lobby login is enough to vouch for a report. A game is optional.
use super::{Gateway, report};
use crate::stub_central::{self, Stub};
use baylee_client_core::bugreport::{CrashFile, crash_submission};
use serde_json::json;
use std::time::Duration;
use uuid::Uuid;

const SESSION: u8 = 7;

fn signed_in() -> (Stub, Gateway, stub_central::Settings, String) {
    let stub = Stub::serve(Duration::ZERO);
    let (gw, settings) = stub_central::gateway_with(
        &stub,
        "reports-human",
        &[
            ("BAYLEE_REPORTS_TO", "central".to_owned()),
            ("BAYLEE_FEEDBACK_KEY", "pseudonym-key".to_owned()),
        ],
    );
    let token = stub_central::linked(&gw, &stub, SESSION);
    (stub, gw, settings, token)
}

#[test]
#[expect(
    clippy::manual_assert_eq,
    reason = "keep proofs and aliases out of failure messages"
)]
fn a_lobby_report_has_one_proof_from_the_login_and_none_in_the_parts() {
    use std::io::Read as _;
    let (stub, gw, _settings, token) = signed_in();
    let send = |body: &str| {
        let (status, answer) = report(gw.port, Some(&token), body);
        assert_eq!(status, 201);
        let receipt: serde_json::Value = serde_json::from_str(&answer).unwrap();
        assert_eq!(receipt.as_object().unwrap().len(), 1);
        assert!(receipt["report_id"].is_string());
    };
    let request = Uuid::now_v7();
    let mut body = json!({
        "kind": "bug", "text": "test", "client": {},
        "human": {"sid": [0], "request_id": request},
        "bughunter": {"sid": [1], "request_id": request}
    });
    send(&body.to_string());
    body["bughunter_request_id"] = json!(request);
    send(&body.to_string());
    let mut file = CrashFile::default();
    file.record.message = "crash".into();
    let offline = crash_submission(&file, None).sealed(&[]).unwrap().0;
    send(&offline);
    file.gateway = Some("https://gateway.example".into());
    let online = crash_submission(&file, None).sealed(&[]).unwrap().0;
    send(&online);
    let deadline = std::time::Instant::now() + crate::common::WAIT_BUDGET;
    while stub.shared.reports.lock().unwrap().parts.len() < 2 {
        assert!(
            std::time::Instant::now() < deadline,
            "missing client details"
        );
        std::thread::sleep(crate::common::WAIT_STEP);
    }
    let desk = stub.shared.reports.lock().unwrap();
    assert_eq!(desk.filed, 4);
    let [bug, credited, deferred, crash] = desk.attempts.as_slice() else {
        panic!("one POST per report");
    };
    for submitted in [bug, crash] {
        assert!(submitted.get("bughunter").is_none());
        assert!(submitted["human"]["sid"] == json!(vec![SESSION; 16]));
        assert!(submitted["human"]["request_id"] != json!(request.into_bytes()));
        assert!(submitted["reporter"] != deferred["reporter"]);
    }
    assert!(bug["reporter"] != crash["reporter"]);
    assert!(credited.get("human").is_none());
    assert!(credited["bughunter"]["request_id"] == json!(request.into_bytes()));
    assert!(credited["bughunter"]["sid"] == json!(vec![SESSION; 16]));
    assert!(deferred.get("bughunter").is_none() && deferred.get("human").is_none());
    for part in &desk.parts {
        let mut client = String::new();
        flate2::read::GzDecoder::new(part.as_slice())
            .read_to_string(&mut client)
            .unwrap();
        assert!(!client.contains("sid") && !client.contains("request_id"));
        assert!(!client.contains("reporter") && !client.contains("gateway.example"));
    }
}

/// A Central that does not know the proof refuses it as it refuses a wrong
/// credential. The report arrives once all the same. Any other refusal is
/// about the report, and is never tried without the proof.
#[test]
fn a_central_from_before_the_proof_still_gets_the_report_once() {
    let (stub, gw, _settings, token) = signed_in();
    let body = r#"{"kind":"feedback","text":"test","client":{}}"#;
    for (refuse_human, refuse_all, reply, proofs, filed) in [
        (Some("401 Unauthorized"), false, 201, &[true, false][..], 1),
        (None, true, 502, &[true, false], 0),
        (Some("429 Too Many Requests"), false, 503, &[true; 3], 0),
        (Some("500 Internal Server Error"), false, 502, &[true], 0),
    ] {
        {
            let mut desk = stub.shared.reports.lock().unwrap();
            desk.refuse_human = refuse_human;
            desk.refuse_all = refuse_all;
            desk.filed = 0;
            desk.attempts.clear();
        }
        assert_eq!(report(gw.port, Some(&token), body).0, reply);
        let mut desk = stub.shared.reports.lock().unwrap();
        assert_eq!(desk.filed, filed);
        let sent: Vec<bool> = desk
            .attempts
            .iter()
            .map(|sent| sent.get("human").is_some())
            .collect();
        assert_eq!(sent, proofs);
        for attempt in &mut desk.attempts {
            attempt.as_object_mut().unwrap().remove("human");
        }
        assert!(desk.attempts.iter().all(|sent| sent == &desk.attempts[0]));
    }
}
