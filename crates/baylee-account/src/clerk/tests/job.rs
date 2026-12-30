//! One job for every transport. The browser's page includes this file, so that
//! both must come to the same answers.
use crate::{clerk::Clerk, terms};
use central_api::presence::Choice;

/// A job of several questions, with an argument or an answer of every shape.
pub async fn job(clerk: &mut Clerk, answers: &mut Vec<String>) {
    let mut note = |answer: String| answers.push(answer);
    note(format!("{:?}", clerk.public_id().await));
    note(clerk.endpoint_origin().await);
    note(format!("{:?}", clerk.presence_choice().await));
    note(format!("{:?}", clerk.set_presence(Choice::Offline).await));
    note(format!("{:?}", clerk.presence_choice().await));
    let preferences = serde_json::json!({"theme": "dusk", "none": null});
    let gateways = vec!["https://gate.example".into()];
    note(format!(
        "{:?}",
        clerk.save(Some(preferences), Some(gateways)).await
    ));
    let (one, other) = ([1; 32], [2; 32]);
    note(format!("{:?}", clerk.local_vault_key(one).await));
    note(format!("{:?}", clerk.local_vault_key(other).await));
    note(format!(
        "{:?}",
        clerk.chat_identity().await.map(|key| *key.bytes())
    ));
    let subject = terms::TermsSubject::Gateway {
        origin: "https://gate.example".into(),
    };
    let version = terms::TermsVersion {
        version: "v2".into(),
        digest: [4; 32],
    };
    note(format!("{:?}", clerk.accept_terms(subject, version).await));
    // The stand-in does not know this one: a refusal crosses too.
    note(format!("{:?}", clerk.own_awards().await.map(drop)));
    note(format!("{:?}", clerk.check_active().await));
}
