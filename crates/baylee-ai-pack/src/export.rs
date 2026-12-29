//! Mirrors the Encoder 11 G3 export declarations and the canonical rule
//! catalog digest. No training or inference dependency belongs in the reader.

use std::collections::BTreeMap;
use std::io::{self, BufWriter, Read, Write};

use anyhow::{Context as _, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use super::{hex, valid_hash};

pub(super) fn metadata(input: impl Read) -> Result<String> {
    let m: Value = serde_json::from_reader(input).context("invalid model.onnx.json")?;
    let cfg = &m["config"];
    let thinking = &m["thinking_outputs"];
    // export_onnx4 emits a precision field only for a converted FP16 graph.
    ensure!(
        m.get("precision").is_none()
            && m.get("float16_conversion").is_none()
            && m.get("rule_table_ablation").is_none()
            && m["encoder_version"] == 11
            && m["model_version"] == 5
            && m["trajectory_version"] == 2
            && m["sampling_version"] == 2
            && m["structure_version"] == 1,
        "expected a full FP32 Encoder 11 release"
    );
    ensure!(
        m["thinking_steps"] == 3
            && cfg["thinking_revision"] == 3
            && cfg["max_thinking_steps"] == 11
            && cfg["deliberation_steps"] == 11
            && cfg["default_thinking_steps"] == 3
            && cfg["scratchpad_steps"] == 2
            && thinking["contract"] == "deliberation_v2"
            && thinking["depth"] == "deliberation_steps"
            && thinking["trained_steps"] == 11
            && thinking["scratchpad_steps"] == 2
            && thinking["names"] == serde_json::json!(["think_confidence"]),
        "invalid G3 deliberation contract or default depth"
    );
    ensure!(
        m["graphs"]
            == serde_json::json!({
                "0":"model.k0.onnx", "3":"model.k3.onnx", "5":"model.k5.onnx",
                "7":"model.k7.onnx", "11":"model.k11.onnx"
            }),
        "invalid G3 graph set"
    );
    let arch = match cfg["candidate_context_revision"].as_u64() {
        Some(1) => "baylee_ai_v5_relational_v2",
        Some(2) => "baylee_ai_v5_relational_v2_candidate_v2",
        Some(3) => "baylee_ai_v5_relational_v2_candidate_v3",
        _ => anyhow::bail!("invalid candidate context revision"),
    };
    ensure!(
        m["architecture"] == arch
            && cfg["relational_revision"] == 2
            && m["entity_feat_width"] == 169
            && m["cand_feat_width"] == 53
            && cfg["global_feat_width"] == 80,
        "invalid G3 architecture"
    );
    for key in [
        "d_model",
        "n_heads",
        "n_layers",
        "entity_feat_width",
        "cand_feat_width",
    ] {
        ensure!(
            m[key] == cfg[key] && m[key].as_u64().is_some_and(|x| (1..=8192).contains(&x)),
            "inconsistent G3 dimension {key}"
        );
    }
    let width = m["d_model"].as_u64().context("missing model width")?;
    let heads = m["n_heads"].as_u64().context("missing head count")?;
    ensure!(width.is_multiple_of(heads), "inconsistent head count");
    let structure = m["structure_sha256"]
        .as_str()
        .context("missing catalog SHA-256")?;
    ensure!(
        valid_hash(structure)
            && m["source_checkpoint_sha256"]
                .as_str()
                .is_some_and(valid_hash),
        "invalid catalog or checkpoint SHA-256"
    );
    Ok(structure.to_owned())
}

// Field order is the lexicographic order of cardstructure::digest. Typed
// vectors avoid constructing a serde_json::Value for each byte in the DAG.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Catalog {
    dsl_source_sha256: String,
    nodes: Vec<Node>,
    roots: BTreeMap<String, u32>,
    tags: Vec<String>,
    version: u32,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Node {
    bytes: Vec<u8>,
    children: Vec<u32>,
    tag: u32,
}

struct HashWriter(Sha256);

impl Write for HashWriter {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        self.0.update(data);
        Ok(data.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub(super) fn catalog(input: impl Read, expected: &str) -> Result<()> {
    let catalog: Catalog = serde_json::from_reader(input).context("invalid card_structure.json")?;
    ensure!(
        catalog.version == 1
            && valid_hash(&catalog.dsl_source_sha256)
            && (1..=2_000_000).contains(&catalog.nodes.len())
            && catalog.tags.first().is_some_and(|tag| tag == "Unknown")
            && catalog.nodes[0].tag == 0
            && catalog
                .roots
                .values()
                .all(|&id| (id as usize) < catalog.nodes.len())
            && catalog
                .nodes
                .iter()
                .enumerate()
                .all(|(i, node)| (node.tag as usize) < catalog.tags.len()
                    && node.children.iter().all(|&id| (id as usize) < i)),
        "invalid rule catalog"
    );
    let mut hash = HashWriter(Sha256::new());
    let mut writer = BufWriter::new(&mut hash);
    serde_json::to_writer(&mut writer, &catalog)?;
    writer.flush()?;
    drop(writer);
    ensure!(
        hex(&hash.0.finalize()) == expected,
        "G3 structure_sha256 mismatch"
    );
    Ok(())
}
