//! Only the disclosed credit flow takes a retry ID from the client. Identity
//! comes from the live session and Central checks it again at filing.
use super::{Feedback, Report, ReportKind, hex, hmac_sha256};
use crate::store::Session;
use baylee_account::reports::{Attribution, SessionProof};
use uuid::Uuid;

const INVALID: &str = "invalid or ineligible Bughunter request";

/// A session proof and the only alias that can travel with it.
pub(super) struct Submission {
    pub(super) proof: Attribution,
    pub(super) alias: String,
}

/// Never disclose the stable pseudonym used on earlier reports to a system
/// that also sees the fresh admission. Scope the alias to this submission,
/// including retries, under a separate HMAC domain for each purpose.
fn reporter(feedback: &Feedback, account: &str, id: Uuid, proof: &Attribution) -> String {
    let domain = match proof {
        Attribution::Bughunter(_) => "baylee bughunter submission v1",
        Attribution::Human(_) => "baylee human submission v1",
    };
    hex(&hmac_sha256(
        &feedback.key,
        format!("{domain}\0{account}\0{id}").as_bytes(),
    ))
}

/// Central admits AI accounts only to match-scoped ranked sessions. Their
/// bearers cannot reach this route. A model using an ordinary session marks
/// its reports in `client.source`. A source can suppress proof, never grant it.
fn admission<'a>(session: &'a Session, official: bool, report: &Report) -> Option<&'a str> {
    if !official
        || !session.central
        || session.guest
        || session.account_id.starts_with("ranked/")
        || matches!(
            report
                .client
                .get("source")
                .and_then(serde_json::Value::as_str),
            Some("llm-seat" | "llm-trainer" | "mcp-seat" | "log-assistant" | "offline" | "import")
        )
    {
        return None;
    }
    std::str::from_utf8(session.key.strip_prefix(b"central:")?).ok()
}

/// Only the canonical spelling of the client's retry key is accepted.
fn retry_id(value: &str) -> Result<Uuid, &'static str> {
    let request = Uuid::parse_str(value).map_err(|_| INVALID)?;
    if request
        .hyphenated()
        .encode_lower(&mut Uuid::encode_buffer())
        .as_bytes()
        != value.as_bytes()
    {
        return Err(INVALID);
    }
    Ok(request)
}

/// Called after bearer, scope and terms checks. A refused credit request
/// must never turn into an ordinary report.
pub(super) fn for_report(
    feedback: &Feedback,
    session: &Session,
    official: bool,
    report: &Report,
) -> Result<Option<Submission>, &'static str> {
    let sid = admission(session, official, report);
    let (id, proof) = if let Some(value) = &report.bughunter_request_id {
        if report.kind != ReportKind::Bug {
            return Err(INVALID);
        }
        let id = retry_id(value)?;
        let proof = SessionProof::new(sid.ok_or(INVALID)?, id.into_bytes()).ok_or(INVALID)?;
        (id, Attribution::Bughunter(proof))
    } else {
        let Some(sid) = sid else {
            return Ok(None);
        };
        let id = Uuid::now_v7();
        let Some(proof) = SessionProof::new(sid, id.into_bytes()) else {
            return Ok(None);
        };
        (id, Attribution::Human(proof))
    };
    Ok(Some(Submission {
        alias: reporter(feedback, &session.account_id, id, &proof),
        proof,
    }))
}

#[cfg(test)]
#[expect(
    clippy::manual_assert_eq,
    reason = "keep proofs and aliases out of failure messages"
)]
mod tests {
    use super::*;
    use serde_json::json;

    const REQUEST: &str = "0192d0c5-7b50-7a1f-8c2d-3e4f5a6b7c01";

    fn player() -> Session {
        Session {
            key: format!("central:{}", "ab".repeat(16)).into_bytes(),
            account_id: "local-projection".into(),
            guest: false,
            ban: None,
            must_change_password: false,
            terms: crate::terms::Standing::Accepted,
            central: true,
        }
    }

    fn report() -> Report {
        serde_json::from_value(json!({
            "kind": "bug", "text": "test", "client": {"build": {"version": "test"}},
            "bughunter_request_id": REQUEST,
            "account_id": "forged", "bughunter": {"sid": vec![2; 16]},
            "human": {"sid": vec![3; 16], "request_id": vec![4; 16]}
        }))
        .unwrap()
    }

    fn feedback() -> Feedback {
        Feedback::new(None, "fixture".into(), Some("test-key"), None)
    }

    fn ordinary(kind: ReportKind) -> Report {
        Report {
            kind,
            bughunter_request_id: None,
            ..report()
        }
    }

    #[test]
    fn the_alias_links_only_retries_in_its_own_domain() {
        let feedback = feedback();
        let id = Uuid::parse_str(REQUEST).unwrap();
        let proof = SessionProof::new(&"ab".repeat(16), id.into_bytes()).unwrap();
        let credit = Attribution::Bughunter(proof.clone());
        let human = Attribution::Human(proof);
        let alias = reporter(&feedback, "a", id, &credit);
        assert!(
            alias
                == hex(&hmac_sha256(
                    &feedback.key,
                    format!("baylee bughunter submission v1\0a\0{REQUEST}").as_bytes(),
                ))
        );
        assert!(alias != reporter(&feedback, "a", id, &human));
        for purpose in [&credit, &human] {
            let alias = reporter(&feedback, "a", id, purpose);
            assert_eq!(alias.len(), 64);
            assert!(alias == reporter(&feedback, "a", id, purpose));
            assert!(alias != reporter(&feedback, "a", Uuid::now_v7(), purpose));
            assert!(alias != reporter(&feedback, "b", id, purpose));
            assert!(alias != feedback.pseudonym("a"));
        }
    }

    #[test]
    fn a_disclosed_bug_uses_only_the_credit_proof_even_on_retry() {
        let feedback = feedback();
        let session = player();
        let bug = report();
        let initial = for_report(&feedback, &session, true, &bug)
            .unwrap()
            .unwrap();
        let retry = for_report(&feedback, &session, true, &bug)
            .unwrap()
            .unwrap();
        assert_eq!(initial.proof, retry.proof);
        assert!(initial.alias == retry.alias);
        assert!(
            serde_json::to_value(initial.proof).unwrap()
                == json!({
                    "bughunter": {
                        "sid": vec![0xab_u8; 16],
                        "request_id": Uuid::parse_str(REQUEST).unwrap().into_bytes()
                    }
                })
        );
        assert_eq!(bug.client, json!({"build": {"version": "test"}}));
    }

    #[test]
    fn every_kind_from_a_lobby_session_gets_a_fresh_proof_and_alias() {
        let feedback = feedback();
        let session = player();
        for kind in [
            ReportKind::Bug,
            ReportKind::Feedback,
            ReportKind::Improvement,
            ReportKind::Other,
            ReportKind::Crash,
        ] {
            let report = ordinary(kind);
            let submit = || {
                for_report(&feedback, &session, true, &report)
                    .unwrap()
                    .unwrap()
            };
            let first = submit();
            let second = submit();
            assert_ne!(first.proof, second.proof);
            assert!(first.alias != second.alias);
            assert!(first.alias != feedback.pseudonym(&session.account_id));
            let sent = serde_json::to_value(first.proof).unwrap();
            assert!(sent.get("bughunter").is_none());
            assert!(sent["human"]["sid"] == json!(vec![0xab_u8; 16]));
            let bytes: [u8; 16] =
                serde_json::from_value(sent["human"]["request_id"].clone()).unwrap();
            let id = Uuid::from_bytes(bytes);
            assert!(
                !id.is_nil()
                    && id.get_version_num() == 7
                    && id.get_variant() == uuid::Variant::RFC4122
            );
            assert!(id != Uuid::parse_str(REQUEST).unwrap());
        }
    }

    #[test]
    fn only_an_official_human_admission_can_carry_either_proof() {
        let feedback = feedback();
        let check = |session: &Session, official, mut bug: Report| {
            assert!(for_report(&feedback, session, official, &bug).is_err());
            bug.bughunter_request_id = None;
            assert!(
                for_report(&feedback, session, official, &bug)
                    .unwrap()
                    .is_none()
            );
        };
        check(&player(), false, report());
        for session in [
            Session {
                central: false,
                ..player()
            },
            Session {
                guest: true,
                ..player()
            },
            Session {
                key: vec![1; 32],
                ..player()
            },
            Session {
                key: format!("central:{}", "0".repeat(32)).into_bytes(),
                ..player()
            },
            Session {
                account_id: format!("ranked/{}", Uuid::now_v7()),
                ..player()
            },
        ] {
            check(&session, true, report());
        }
        for source in [
            "llm-seat",
            "llm-trainer",
            "mcp-seat",
            "log-assistant",
            "offline",
            "import",
        ] {
            let mut bug = report();
            bug.client["source"] = json!(source);
            check(&player(), true, bug);
        }
    }

    #[test]
    fn only_bugs_can_claim_credit() {
        for kind in [
            ReportKind::Feedback,
            ReportKind::Improvement,
            ReportKind::Other,
            ReportKind::Crash,
        ] {
            assert!(
                for_report(&feedback(), &player(), true, &Report { kind, ..report() }).is_err()
            );
        }
    }

    #[test]
    fn only_canonical_uuid_v7_retry_keys_are_accepted() {
        for id in [
            REQUEST.to_uppercase(),
            REQUEST.replace('-', ""),
            REQUEST.replace("-7a1f", "-4a1f"),
            REQUEST.replace("-8c2d", "-fc2d"),
            String::new(),
        ] {
            let bug = Report {
                bughunter_request_id: Some(id),
                ..report()
            };
            assert!(matches!(
                for_report(&feedback(), &player(), true, &bug),
                Err(INVALID)
            ));
        }
    }
}
