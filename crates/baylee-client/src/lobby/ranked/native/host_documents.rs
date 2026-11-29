//! Read and accept the exact game-specific set of operators through Central.
use super::{Reply, Worker, consent::localized};
use baylee_account::{
    Account, Error, RankedConsent, RankedHostDocuments,
    ranked::replica::{Fence, Role, SeatRequest, SeatResponse},
    terms::TermsVersion,
};
use baylee_client_core::{Phrase, i18n::Lang, terms::TermsDoc};
use std::{fmt::Write as _, sync::Arc};

/// Canonicalizes a gateway origin for equality & settings keys (lowercase
/// scheme/host, strip trailing `/` and default `:443` / `:80` ports).
pub(super) fn canonical_origin(origin: &str) -> String {
    let trimmed = origin.trim().trim_end_matches('/');
    let lower = trimmed.to_ascii_lowercase();
    if let Some(rest) = lower.strip_prefix("https://") {
        let host = rest.strip_suffix(":443").unwrap_or(rest);
        format!("https://{host}")
    } else if let Some(rest) = lower.strip_prefix("http://") {
        let host = rest.strip_suffix(":80").unwrap_or(rest);
        format!("http://{host}")
    } else {
        lower
    }
}

/// Whether `host_origin` refers to the same gateway as the player's `home_gateway`.
pub(super) fn same_gateway(host_origin: &str, home_gateway: &str) -> bool {
    let a = canonical_origin(host_origin);
    let b = canonical_origin(home_gateway);
    !a.is_empty() && a == b
}

/// Version-and-digest fingerprint for persisting accepted Gateway AGB versions.
pub(super) fn version_token(version: &TermsVersion) -> String {
    let mut out = String::with_capacity(version.version.len() + 1 + 64);
    out.push_str(&version.version);
    out.push(':');
    for byte in version.digest {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// Returns the `(canonical_origin, version_token)` pairs carried by `documents`.
pub(super) fn document_tokens(documents: &RankedHostDocuments) -> Vec<(String, String)> {
    documents
        .hosts
        .iter()
        .filter_map(|item| {
            let version = item.offer.host.terms.as_ref()?;
            Some((
                canonical_origin(&item.offer.host.origin),
                version_token(version),
            ))
        })
        .collect()
}

/// Whether the client has already accepted `version` on `origin` for `account`.
fn accepted_in_settings(
    origin: &str,
    version: &TermsVersion,
    account_key: Option<&str>,
    settings: Option<&crate::settings::ClientSettings>,
) -> bool {
    let (Some(account_key), Some(settings)) = (account_key, settings) else {
        return false;
    };
    let key = canonical_origin(origin);
    settings
        .ranked_gateway_terms
        .get(account_key)
        .and_then(|map| map.get(&key))
        .is_some_and(|saved| *saved == version_token(version))
}

/// Whether every operator in `documents` can be approved silently without
/// popping up the Gateway AGB modal:
/// - Same gateway as the player's home gateway (when home terms are not stale), OR
/// - Operator publishes no terms and needs none, OR
/// - Player has already accepted that operator's exact current terms version
///   (either confirmed by Central via `!needs_gateway_terms` or persisted in
///   `ClientSettings::ranked_gateway_terms` with matching version+digest).
pub(super) fn can_auto_approve(
    documents: &RankedHostDocuments,
    home_gateway: &str,
    home_terms_stale: Option<bool>,
    account_key: Option<&str>,
    settings: Option<&crate::settings::ClientSettings>,
) -> bool {
    if documents.hosts.is_empty() {
        return false;
    }
    documents.hosts.iter().all(|item| {
        let origin = &item.offer.host.origin;
        if same_gateway(origin, home_gateway) && home_terms_stale != Some(true) {
            return true;
        }
        match &item.offer.host.terms {
            None => !item.offer.needs_gateway_terms,
            Some(version) => {
                !item.offer.needs_gateway_terms
                    || accepted_in_settings(origin, version, account_key, settings)
            }
        }
    })
}

/// Same deduplication check for legacy single-host [`RankedConsent`].
pub(super) fn can_auto_approve_single(
    consent: &RankedConsent,
    home_gateway: &str,
    home_terms_stale: Option<bool>,
    account_key: Option<&str>,
    settings: Option<&crate::settings::ClientSettings>,
) -> bool {
    let origin = consent.origin();
    if same_gateway(origin, home_gateway) && home_terms_stale != Some(true) {
        return true;
    }
    accepted_in_settings(origin, &consent.document().version, account_key, settings)
}

pub(super) fn read(
    account: &Account,
    fence: Fence,
    cached: Option<Arc<RankedHostDocuments>>,
) -> Result<Arc<RankedHostDocuments>, Error> {
    if let Some(cached) = cached.filter(|d| d.fence == fence) {
        let SeatResponse::Hosts {
            fence: latest,
            hosts,
        } = account.replica(SeatRequest::Hosts {
            match_id: fence.match_id,
        })?
        else {
            return Err(Error::Rejected);
        };
        if latest == fence && cached.hosts.iter().map(|h| &h.offer).eq(&hosts) {
            return Ok(cached);
        }
    }
    let documents = account.ranked_host_documents(fence.match_id)?;
    if documents.fence != fence || documents.hosts.is_empty() || documents.hosts.len() > 2 {
        return Err(Error::Conflict);
    }
    Ok(Arc::new(documents))
}

pub(super) fn sheet(documents: &RankedHostDocuments, lang: Lang) -> Option<TermsDoc> {
    describe(documents.fence, &documents.hosts, lang)
}

fn describe(
    fence: Fence,
    hosts: &[baylee_account::RankedHostDocument],
    lang: Lang,
) -> Option<TermsDoc> {
    let mut markdown = String::from(Phrase::RankedHostsPurpose.text(lang));
    if hosts.len() == 1 {
        let _ = write!(markdown, "\n\n{}", Phrase::RankedSingleHost.text(lang));
    }
    for item in hosts {
        let offer = &item.offer;
        let role = match offer.role {
            Role::Primary => Phrase::RankedHostPlayerFacing,
            Role::Standby => Phrase::RankedHostVerifier,
        };
        let _ = write!(markdown, "\n- {} · {}", role.text(lang), offer.host.origin);
    }
    // List every Central-verified destination before any operator-provided
    // text. Long terms from the first operator cannot obscure the second.
    let mut digest = uuid::Uuid::from_bytes(fence.match_id).to_string();
    for item in hosts {
        let offer = &item.offer;
        let _ = write!(
            digest,
            "-{}-{}-",
            uuid::Uuid::from_bytes(offer.host.host_id),
            offer.host.epoch
        );
        if let Some(version) = &offer.host.terms {
            let source = item.document.as_ref().filter(|d| d.version == *version)?;
            let doc = localized(source, lang)?;
            let _ = write!(
                markdown,
                "\n\n## {}\n\n{}\n\n{}",
                Phrase::TermsTitle.fill(lang, &[&offer.host.origin]),
                Phrase::TermsVersion.fill(lang, &[&doc.version]),
                doc.markdown
            );
            for byte in version.digest {
                let _ = write!(digest, "{byte:02x}");
            }
        }
    }
    Some(TermsDoc {
        version: fence.generation.to_string(),
        digest: Some(digest),
        updated: None,
        markdown,
        lang: Some(lang.code().to_owned()),
    })
}

pub(super) fn answer(worker: &mut Worker) -> bool {
    let (Some(approve), Some(documents)) = (worker.host_choice, worker.documents.clone()) else {
        return false;
    };
    let tokens = if approve {
        document_tokens(&documents)
    } else {
        Vec::new()
    };
    if worker.submit(move |account| {
        Reply::Accepted(if approve {
            documents.accept(account)
        } else {
            documents.decline(account)
        })
    }) {
        worker.host_choice = None;
        worker.pending_accepted_terms = tokens;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_account::{
        RankedHostDocument,
        ranked::replica::{HostApproval, HostConsentOffer},
        terms::{TermsDocument, TermsText, TermsVersion},
    };

    #[test]
    fn both_verified_destinations_precede_operator_text_and_changed_terms_need_a_new_read() {
        let fence = Fence {
            match_id: [11; 16],
            generation: 4,
        };
        let version = TermsVersion {
            version: "2026.11".into(),
            digest: [9; 32],
        };
        let primary = RankedHostDocument {
            offer: HostConsentOffer {
                host: HostApproval {
                    epoch: 1,
                    host_id: [1; 16],
                    origin: "https://a.invalid".into(),
                    terms: Some(version.clone()),
                },
                role: Role::Primary,
                approved: false,
                needs_gateway_terms: true,
            },
            document: Some(TermsDocument {
                version,
                texts: vec![TermsText {
                    lang: "en".into(),
                    updated: None,
                    markdown: "body from host A".into(),
                }],
            }),
        };
        let verifier = RankedHostDocument {
            offer: HostConsentOffer {
                host: HostApproval {
                    epoch: 2,
                    host_id: [2; 16],
                    origin: "https://b.invalid".into(),
                    terms: None,
                },
                role: Role::Standby,
                approved: false,
                needs_gateway_terms: false,
            },
            document: None,
        };
        let mut hosts = [primary, verifier];
        let sheet = describe(fence, &hosts, Lang::De).unwrap();
        assert!(
            sheet.markdown.find("https://b.invalid").unwrap()
                < sheet.markdown.find("body from host A").unwrap()
        );
        assert!(
            sheet
                .markdown
                .contains(Phrase::RankedHostVerifier.text(Lang::De))
        );
        hosts[0].offer.host.terms.as_mut().unwrap().digest[0] ^= 1;
        assert!(describe(fence, &hosts, Lang::De).is_none());
        hosts[0].document.as_mut().unwrap().version.digest[0] ^= 1;
        assert_ne!(sheet, describe(fence, &hosts, Lang::De).unwrap());
        hosts[0].document = None;
        assert!(describe(fence, &hosts, Lang::De).is_none());
    }

    #[test]
    fn canonical_origin_normalizes_scheme_host_default_port_and_trailing_slash() {
        assert!(same_gateway(
            "HTTPS://Play.Baylee.App:443/",
            "https://play.baylee.app"
        ));
        assert!(same_gateway("http://127.0.0.1:80/", "http://127.0.0.1"));
        assert!(!same_gateway(
            "https://a.baylee.app",
            "https://b.baylee.app"
        ));
        assert!(!same_gateway("", ""));
    }

    #[test]
    fn gateway_terms_deduplication_is_version_and_digest_dependent() {
        let v1 = TermsVersion {
            version: "2026.11".into(),
            digest: [1; 32],
        };
        let v2 = TermsVersion {
            version: "2026.12".into(),
            digest: [2; 32],
        };
        let v1_changed_digest = TermsVersion {
            version: "2026.11".into(),
            digest: [9; 32],
        };
        let mut settings = crate::settings::ClientSettings::default();
        settings
            .ranked_gateway_terms
            .entry("acct-1".into())
            .or_default()
            .insert(
                canonical_origin("https://foreign.invalid"),
                version_token(&v1),
            );

        assert!(accepted_in_settings(
            "https://foreign.invalid/",
            &v1,
            Some("acct-1"),
            Some(&settings)
        ));
        assert!(!accepted_in_settings(
            "https://foreign.invalid",
            &v2,
            Some("acct-1"),
            Some(&settings)
        ));
        assert!(!accepted_in_settings(
            "https://foreign.invalid",
            &v1_changed_digest,
            Some("acct-1"),
            Some(&settings)
        ));
        assert!(!accepted_in_settings(
            "https://foreign.invalid",
            &v1,
            Some("acct-2"),
            Some(&settings)
        ));
    }
}
