//! An optional independent check for frozen V5/E11 diagnostics.
//! Read local bytes only. No graph or checkpoint is executed.
use super::{fingerprint, is_digest};
use anyhow::{Result, ensure};
use baylee_train_ops::files::{hex, read_json, sha256};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::Path;

#[cfg(test)]
mod tests;

fn check_binding(model: &Value, checkpoint: &str, catalog: &str) -> Result<()> {
    let id = &model["identity"];
    ensure!(
        id["model_family"] == "v5"
            && id["model_version"] == 5
            && id["architecture"] == "baylee_ai_v5_relational_v2"
            && id["encoder_version"] == 11
            && id.get("precision").is_none()
            && id["metadata_sha256"].as_str().is_some_and(is_digest)
            && id["onnx_sha256"].as_str().is_some_and(is_digest)
            && id["depth_graph_sha256"]["2"] == id["onnx_sha256"],
        "expected the V5/E11 FP32 K2 graph"
    );
    ensure!(
        is_digest(checkpoint) && id["source_checkpoint_sha256"] == checkpoint,
        "frozen checkpoint differs from the pilot"
    );
    // An exact binding serializes neither identity_left_out nor an ablation.
    // Reject additions until their effect on the input contract is known.
    ensure!(
        is_digest(catalog)
            && model["catalog"]
                == json!({
                    "policy": "exact",
                    "model_structure_sha256": catalog,
                    "catalog_sha256": catalog,
                    "identical": true,
                    "new_roots": 0, "new_tags": 0, "appended_cards": 0,
                    "appended_tokens": 0, "changed_roots": 0, "withdrawn": []
                })
            && model["rule_refs_left_out"] == 0,
        "expected an exact current catalog with all rule references"
    );
    Ok(())
}

pub(super) fn check_files(model: &Value, root: &Path, current: &Path) -> Result<()> {
    let graphs = root.join("graphs");
    let id = &model["identity"];
    let checkpoint = sha256(&root.join("net.pt"))?;
    // Match cardstructure::digest, which hashes canonical JSON, not the
    // physical order or whitespace in either card_structure.json.
    let catalog = fingerprint(&read_json(current)?)?;
    check_binding(model, &checkpoint, &catalog)?;
    let path = graphs.join("model.onnx.json");
    let metadata = std::fs::read(path)?;
    let meta: Value = serde_json::from_slice(&metadata)?;
    ensure!(
        id["metadata_sha256"] == hex(&Sha256::digest(&metadata))
            && meta["source_checkpoint_sha256"] == checkpoint
            && meta["structure_sha256"] == catalog
            && meta["graphs"]["2"] == "model.k2.onnx"
            && meta["thinking_steps"] == 2
            && meta.get("precision").is_none()
            && meta.get("rule_table_ablation").is_none()
            && [
                "encoder_version",
                "model_version",
                "architecture",
                "critic_semantics"
            ]
            .iter()
            .all(|key| meta[*key] == id[*key]),
        "frozen export metadata differs"
    );
    ensure!(
        fingerprint(&read_json(&graphs.join("card_structure.json"))?)? == catalog,
        "exported catalog differs from the current build"
    );
    for file in ["model.onnx", "model.k2.onnx"] {
        ensure!(
            sha256(&graphs.join(file))? == id["onnx_sha256"],
            "frozen {file} differs"
        );
    }
    Ok(())
}
