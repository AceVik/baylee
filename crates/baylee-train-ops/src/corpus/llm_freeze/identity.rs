use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// The AGY teacher that must prove its medium-effort identity with a pinned request.
pub const HYDROGEN_MEDIUM: &str = "gemini-4-hydrogen-medium";

/// Bind an independent provider audit to the ordered, admitted Codex seats.
/// The original single-model evidence remains valid for Astra self-play.
///
/// # Errors
/// Rejects an unknown contract or model pair, and a seat whose audited mind is
/// not the one the game requested.
pub fn verify_provider_audit_identity(
    audit: &Value,
    requested_models: &Value,
    input_receipt: Option<&Value>,
) -> Result<()> {
    const ASTRA: &str = "gpt-6.2-astra";
    const TERRA: &str = "gpt-6.1-terra";
    if audit["audit_contract"] == "astra_direct_executed_v1" {
        ensure!(
            audit["schema_version"] == 1
                && audit["model"] == format!("codex:{ASTRA}")
                && audit["effort"] == "low"
                && *requested_models == json!([ASTRA, ASTRA])
                && input_receipt
                    .and_then(|receipt| receipt["requested_minds"].as_array())
                    .is_none_or(|minds| minds.len() == 2
                        && minds
                            .iter()
                            .all(|mind| { mind["effort"] == "low" && teacher(mind, ASTRA) })),
            "Invalid original Astra provider audit identity"
        );
        return Ok(());
    }
    let astra_medium = *requested_models == json!([ASTRA, ASTRA]);
    ensure!(
        audit["schema_version"] == 2
            && audit["audit_contract"] == "codex_direct_executed_v2"
            && (astra_medium
                || [json!([ASTRA, TERRA]), json!([TERRA, ASTRA])].contains(requested_models)),
        "Invalid Codex provider audit contract or model pair"
    );
    let input_receipt = input_receipt.context("Mixed Codex audit needs a pinned input receipt")?;
    let expected = input_receipt["requested_minds"]
        .as_array()
        .filter(|minds| minds.len() == 2)
        .context("Mixed Codex audit needs two requested minds")?;
    let audited = audit["seats"]
        .as_array()
        .filter(|seats| seats.len() == 2)
        .context("Mixed Codex audit needs two audited seats")?;
    ensure!(
        input_receipt["requested_models"] == *requested_models,
        "Mixed Codex audit request and receipt disagree"
    );
    let effort = if astra_medium { "medium" } else { "low" };
    for (seat, (audited, expected)) in audited.iter().zip(expected).enumerate() {
        let model = requested_models[seat]
            .as_str()
            .context("Missing model for mixed Codex audit seat")?;
        ensure!(
            audited["seat"] == seat
                && audited["mind"] == *expected
                && expected["kind"] == "llm_cli"
                && expected["provider"] == "codex"
                && expected["effort"] == effort
                && teacher(expected, model),
            "Mixed Codex provider audit identity mismatch on seat {seat}"
        );
    }
    Ok(())
}

/// Whether `mind`, as a game's request asked for it or its record declares
/// it, is a teacher whose games may become LLM-BC data for `model`: the
/// original low-effort CLI profiles, Codex Astra and AGY Hydrogen at medium,
/// `JetBrains` Junie,
/// or an Anthropic or OpenAI-compatible API mind. None declares a house level.
#[must_use]
pub fn teacher(mind: &Value, model: &str) -> bool {
    let cli = || match mind["provider"].as_str() {
        Some("agy") if model == HYDROGEN_MEDIUM => mind["effort"] == "medium",
        Some("codex") if model == "gpt-6.2-astra" => {
            matches!(mind["effort"].as_str(), Some("low" | "medium"))
        }
        Some(tool @ ("agy" | "codex")) => {
            let expected = if matches!(model, "gpt-6.1-terra" | "gpt-6.2-astra") {
                "codex"
            } else {
                "agy"
            };
            tool == expected && mind["effort"] == "low"
        }
        Some("junie") => mind.get("effort").is_none_or(Value::is_string),
        _ => false,
    };
    let api = || {
        matches!(mind["provider"].as_str(), Some("anthropic" | "openai"))
            && mind.get("effort").is_none_or(Value::is_string)
    };
    mind["model"] == model
        && mind.get("level").is_none_or(|v| v == "")
        && match mind["kind"].as_str() {
            Some("llm_cli") => cli(),
            Some("llm_api") => api(),
            _ => false,
        }
}

pub(super) fn verify(
    request: &Value,
    records: &[Value],
    artifacts: &BTreeMap<String, Vec<u8>>,
) -> Result<()> {
    let models = request["models"]
        .as_array()
        .filter(|m| m.len() == 2)
        .context("Two declared model seats are required")?;
    let bound = artifacts
        .get("input_receipt")
        .map(|raw| serde_json::from_slice::<Value>(raw))
        .transpose()?;
    let non_agy = records
        .iter()
        .any(|r| r["kind"] == "declared_mind" && r["mind"]["provider"] != "agy");
    let requires_receipt = models.iter().any(|m| {
        ["gpt-6.1-terra", "gpt-6.2-astra", HYDROGEN_MEDIUM]
            .iter()
            .any(|model| m == *model)
    }) || non_agy;
    ensure!(
        !requires_receipt || bound.is_some(),
        "This teacher requires the requested identity receipt"
    );
    let Some(bound) = bound else {
        return Ok(());
    };
    if bound.get("requested_minds").is_none() && !requires_receipt {
        return Ok(());
    }
    ensure!(
        bound["requested_models"] == request["models"]
            && bound["requested_minds"]
                .as_array()
                .is_some_and(|v| v.len() == 2),
        "Requested identity receipt/model mismatch"
    );
    for (seat, model) in models.iter().enumerate() {
        let expected = &bound["requested_minds"][seat];
        ensure!(
            model.as_str().is_some_and(|model| teacher(expected, model)),
            "Unsupported or mismatched requested teacher identity"
        );
        let declarations = records
            .iter()
            .filter(|r| r["kind"] == "declared_mind" && r["seat"].as_u64() == Some(seat as u64))
            .map(|r| &r["mind"])
            .collect::<Vec<_>>();
        ensure!(
            model.as_str().is_some_and(|model| chain_followed(
                &declarations,
                expected,
                requested_fallbacks(&bound, seat),
                model
            )),
            "Actual declared identity differs from requested identity"
        );
    }
    Ok(())
}

/// The fallbacks `receipt` asked for at `seat`, in chain order; none in a
/// receipt from before the chain.
#[must_use]
pub fn requested_fallbacks(receipt: &Value, seat: usize) -> &[Value] {
    receipt["requested_fallbacks"][seat]
        .as_array()
        .map_or(&[], Vec::as_slice)
}

/// Whether `declared`, one seat's declarations in the record's order,
/// follow what its request asked for: first `primary`, a teacher of
/// `model`; after it the mind playing again (a socket dialled again
/// declares it again) or a later one of `fallbacks`, each a teacher of its
/// own model, never one before it (a game never hands back); and at most
/// the house last, once the chain was used up, with nothing after it. The
/// house's answers are never labels; the teachers' before it stay.
#[must_use]
pub fn chain_followed(
    declared: &[&Value],
    primary: &Value,
    fallbacks: &[Value],
    model: &str,
) -> bool {
    let chain: Vec<&Value> = std::iter::once(primary).chain(fallbacks).collect();
    let Some((first, rest)) = declared.split_first() else {
        return false;
    };
    if **first != *primary || !teacher(primary, model) {
        return false;
    }
    let mut at = 0;
    let mut housed = false;
    for mind in rest {
        if housed {
            return false;
        }
        if mind["kind"] == "house" {
            housed = true;
            continue;
        }
        let Some(next) = (at..chain.len()).find(|&k| chain[k] == *mind) else {
            return false;
        };
        if next > 0 && !mind["model"].as_str().is_some_and(|own| teacher(mind, own)) {
            return false;
        }
        at = next;
    }
    true
}
