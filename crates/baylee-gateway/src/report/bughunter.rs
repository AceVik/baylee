//! A retry ID comes from the disclosed client flow. Identity always comes
//! from the live session verified by the gateway and checked again by Central.
use super::{BugHunterAttribution, Feedback, Report, ReportKind, hex, hmac_sha256};
use crate::store::Session;
use uuid::Uuid;

const INVALID: &str = "invalid or ineligible Bughunter request";

/// A counted report must not disclose the stable pseudonym used on earlier
/// reports to a system that also sees the fresh admission. Scope its alias
/// to just this submission, including retries, under a separate HMAC domain.
pub(super) fn reporter(feedback: &Feedback, account: &str, request: Option<&str>) -> String {
    let Some(id) = request else {
        return feedback.pseudonym(account);
    };
    hex(&hmac_sha256(
        &feedback.key,
        format!("baylee bughunter submission v1\0{account}\0{id}").as_bytes(),
    ))
}

/// Only called after normal bearer, scope and terms checks. A legacy client
/// omitting the field never sends a session identifier, even after launch.
/// Central applies the cutoff to the original filing, so a retry across
/// midnight still identifies the same operation.
pub(super) fn for_report(
    session: &Session,
    official: bool,
    report: &Report,
) -> Result<Option<BugHunterAttribution>, &'static str> {
    let Some(value) = report.bughunter_request_id.as_deref() else {
        return Ok(None);
    };
    if !official || !session.central || session.guest || report.kind != ReportKind::Bug {
        return Err(INVALID);
    }
    let request = Uuid::parse_str(value).map_err(|_| INVALID)?;
    if request
        .hyphenated()
        .encode_lower(&mut Uuid::encode_buffer())
        .as_bytes()
        != value.as_bytes()
    {
        return Err(INVALID);
    }
    let sid = session.key.strip_prefix(b"central:").ok_or(INVALID)?;
    let sid = std::str::from_utf8(sid).map_err(|_| INVALID)?;
    BugHunterAttribution::new(sid, request.into_bytes())
        .map(Some)
        .ok_or(INVALID)
}

#[cfg(test)]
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
            "account_id": "forged", "bughunter": {"sid": vec![2; 16]}
        }))
        .unwrap()
    }

    #[test]
    fn the_alias_links_only_retries_and_never_earlier_pseudonymous_reports() {
        let feedback = Feedback::new(None, "fixture".into(), Some("test-key"), None);
        let alias = reporter(&feedback, "a", Some(REQUEST));
        assert_eq!(alias, reporter(&feedback, "a", Some(REQUEST)));
        assert_ne!(alias, reporter(&feedback, "a", Some("another")));
        assert_ne!(alias, reporter(&feedback, "b", Some(REQUEST)));
        assert_ne!(alias, feedback.pseudonym("a"));
        assert_eq!(reporter(&feedback, "a", None), feedback.pseudonym("a"));
    }

    #[test]
    fn only_a_disclosed_submission_uses_the_real_sid() {
        let session = player();
        let mut bug = report();
        let initial = for_report(&session, true, &bug).unwrap().unwrap();
        let retry = for_report(&session, true, &bug).unwrap().unwrap();
        assert_eq!(initial, retry);
        assert_eq!(
            serde_json::to_value(&initial).unwrap(),
            json!({
                "sid": vec![0xab_u8; 16],
                "request_id": Uuid::parse_str(REQUEST).unwrap().into_bytes()
            })
        );
        assert_eq!(bug.client, json!({"build": {"version": "test"}}));
        bug.bughunter_request_id = None;
        assert!(for_report(&session, true, &bug).unwrap().is_none());
    }

    #[test]
    fn guests_local_sessions_other_gateways_and_non_bugs_cannot_claim() {
        let bug = report();
        assert!(for_report(&player(), false, &bug).is_err());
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
        ] {
            assert!(for_report(&session, true, &bug).is_err());
        }
        for kind in [
            ReportKind::Feedback,
            ReportKind::Improvement,
            ReportKind::Other,
            ReportKind::Crash,
        ] {
            assert!(for_report(&player(), true, &Report { kind, ..report() }).is_err());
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
            assert_eq!(for_report(&player(), true, &bug), Err(INVALID));
        }
    }
}
