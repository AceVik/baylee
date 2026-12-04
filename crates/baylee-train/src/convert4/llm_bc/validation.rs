use super::{Input, LlmBc4, alignment, artifact, json_lines, schema::Manifest, sha};
use anyhow::{Context, ensure};
use baylee_engine::choice::PlayerAction;
use baylee_train_ops::corpus::llm_freeze::{
    chain_followed, requested_fallbacks, requires_pinned_request, teacher,
};
use serde_json::Value;
use std::collections::BTreeMap;

#[allow(
    clippy::too_many_lines,
    reason = "Keep game-level LLM provenance validation in one linear pass"
)]
pub(super) fn load(
    run: &[u8],
    manifest: &[u8],
    record: &[u8],
    game: &str,
) -> anyhow::Result<LlmBc4> {
    let run: Value = serde_json::from_slice(run)?;
    ensure!(
        run["llm_bc_version"] == 1,
        "Missing explicit LLM run contract"
    );
    let manifest: Manifest = serde_json::from_slice(manifest)?;
    ensure!(
        manifest.schema_version == 1
            && manifest.contract == "admitted_executed_llm_v1"
            && manifest.source_game == game,
        "LLM manifest contract/game mismatch"
    );
    ensure!(
        manifest.record_sha256 == sha(record),
        "LLM record hash mismatch"
    );
    let request = manifest.request.json()?;
    let receipt = manifest.admitted_receipt.json()?;
    let technical = manifest.technical_result.json()?;
    let astra = manifest
        .seats
        .iter()
        .any(|seat| seat.model == "gpt-6.2-astra");
    ensure!(
        astra == manifest.provider_audit.is_some(),
        "Astra requires independent provider audit evidence"
    );
    ensure!(
        receipt["status"] == "admitted"
            && receipt["request"] == request
            && receipt["technical"] == technical,
        "LLM admission receipt mismatch"
    );
    ensure!(
        technical["schema_version"] == 1
            && technical["status"] == "complete"
            && technical["record_sha256"] == manifest.record_artifact_sha256,
        "Incomplete LLM technical receipt"
    );
    ensure!(
        request["attempt_id"] == game && request["models"].as_array().is_some_and(|v| v.len() == 2),
        "LLM request source/model count mismatch"
    );
    ensure!(
        request["bc_only"] == true
            && request["ppo_eligible"] == false
            && request["semantic_quality_gate"] == false,
        "LLM run must be technical BC-only"
    );
    // An evaluation (`llm_collector4 collect --evaluation`) may have seated
    // any deck: its games are numbers only, never BC.
    ensure!(
        request["numbers_only"] != true,
        "LLM game {game} is an evaluation's, numbers only"
    );
    for check in [
        "connection",
        "view_boundary",
        "full_record",
        "replay",
        "provenance",
    ] {
        ensure!(
            technical["checks"][check] == true,
            "LLM technical check missing"
        );
    }
    artifact(
        &technical,
        "anonymized_record",
        &manifest.record_artifact_sha256,
    )?;
    let rows = json_lines(record)?;
    ensure!(
        rows.first().is_some_and(|v| v["kind"] == "header")
            && rows.last().is_some_and(|v| v["kind"] == "end"),
        "Incomplete LLM record"
    );
    let header = &rows[0];
    ensure!(
        header["preset"]["seats"]
            .as_array()
            .is_some_and(|v| v.len() == 2)
            && technical["actual_seed"] == header["preset"]["seed"],
        "LLM seat count/actual seed mismatch"
    );
    ensure!(
        manifest.seats.len() == 2 && technical["seats"].as_array().is_some_and(|v| v.len() == 2),
        "Two LLM seats required"
    );
    let winners = rows.last().context("LLM End")?["winners"]
        .as_array()
        .context("LLM winners")?;
    ensure!(
        winners.len() <= 1 && winners.iter().all(|v| v.as_u64().is_some_and(|s| s < 2)),
        "Invalid duel terminal outcome"
    );
    ensure!(
        technical["terminal"]["draw"] == winners.is_empty()
            && technical["terminal"]["winner_seat"]
                == winners.first().cloned().unwrap_or(Value::Null),
        "LLM terminal receipt mismatch"
    );
    let input_receipt = if let Some(pin) = &manifest.input_receipt {
        artifact(&technical, "input_receipt", &pin.sha256)?;
        let value = pin.json()?;
        ensure!(
            value["requested_models"] == request["models"]
                && value["requested_minds"]
                    .as_array()
                    .is_some_and(|v| v.len() == 2),
            "LLM requested identity receipt mismatch"
        );
        Some(value)
    } else {
        None
    };
    let audited = manifest
        .provider_audit
        .as_ref()
        .map(|pin| {
            super::provider_audit::AuditedGame::load(
                pin,
                &manifest,
                &technical,
                &request["models"],
                input_receipt.as_ref(),
            )
        })
        .transpose()?;
    // Beside who the teacher is, who answered: a game the house answered
    // more than 5 % of a seat's questions of is no teacher data
    // (`house_share`). convert4 leaves such a game out before it converts;
    // here it can only fail.
    if let Some(reason) = super::house_share::refusal(&technical) {
        anyhow::bail!("LLM game {game} refused: {reason}");
    }
    let mut remaining = BTreeMap::new();
    for (seat, evidence) in manifest.seats.iter().enumerate() {
        ensure!(
            usize::from(evidence.seat) == seat && request["models"][seat] == evidence.model,
            "LLM requested model/seat mismatch"
        );
        ensure!(
            technical["seats"][seat]["seat"] == seat
                && technical["seats"][seat]["model"] == evidence.model
                && technical["seats"][seat]["declared_mind_verified"] == true,
            "LLM technical model binding mismatch"
        );
        if let Some(input) = &input_receipt {
            ensure!(
                teacher(&input["requested_minds"][seat], &evidence.model),
                "LLM requested provider/model identity mismatch"
            );
        }
        let declarations: Vec<_> = rows
            .iter()
            .filter(|v| v["kind"] == "declared_mind" && v["seat"] == seat)
            .map(|v| &v["mind"])
            .collect();
        // A missing request is supported for original low-effort AGY data;
        // a Gemini 4 teacher above low effort proves what it asked for.
        ensure!(
            match &input_receipt {
                Some(input) => chain_followed(
                    &declarations,
                    &input["requested_minds"][seat],
                    requested_fallbacks(input, seat),
                    &evidence.model,
                ),
                None =>
                    !requires_pinned_request(&evidence.model)
                        && !declarations.is_empty()
                        && declarations
                            .iter()
                            .all(|mind| teacher(mind, &evidence.model) && mind["provider"] == "agy"),
            },
            "LLM actual declared model mismatch"
        );
        let inputs: Vec<_> = rows
            .iter()
            .filter(|v| v["kind"] == "input" && v["seat"] == seat && v["by"] == "seat")
            .cloned()
            .collect();
        let transcript = evidence.transcript.bytes()?;
        artifact(
            &technical,
            &format!("transcript_seat{seat}"),
            &evidence.transcript.sha256,
        )?;
        artifact(
            &technical,
            &format!("executed_provenance_seat{seat}"),
            &evidence.origins.sha256,
        )?;
        let origins = evidence.origins.json()?;
        let transcript = json_lines(&transcript)?;
        let eligible = alignment::verify(&transcript, &inputs, &origins)?;
        let direct = audited
            .as_ref()
            .map(|audit| audit.direct(seat, evidence, &transcript, &inputs, &origins))
            .transpose()?;
        for (row, eligible) in inputs.into_iter().zip(eligible) {
            let action: PlayerAction = serde_json::from_value(row["action"].clone())?;
            if action.is_automation_setting() {
                continue;
            }
            let n = row["n"].as_u64().context("LLM input number")?;
            let eligible = eligible && direct.as_ref().is_none_or(|accepted| accepted.contains(&n));
            ensure!(
                remaining
                    .insert(
                        n,
                        Input {
                            seat: evidence.seat,
                            action,
                            model: evidence.model.clone(),
                            eligible
                        }
                    )
                    .is_none(),
                "Duplicate LLM record input"
            );
        }
    }
    Ok(LlmBc4 { remaining })
}
