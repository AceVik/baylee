//! Metadata contract validation and content identity without starting ONNX.
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Read as _;
use std::path::{Path, PathBuf};

use anyhow::Context as _;
use serde_json::Value;
use sha2::{Digest, Sha256};

/// Exact architecture label shared with the V5 checkpoint/export implementation.
pub const V5_ARCHITECTURE: &str = "baylee_ai_v5_relational_v1";
const V5_ARCHITECTURE_V2: &str = "baylee_ai_v5_relational_v2";
const V5_CANDIDATE_V2: &str = "baylee_ai_v5_relational_v2_candidate_v2";
/// Candidate revision 3: candidates attend to the board inside the graph; the
/// input and output tensors are those of every other V5 export.
const V5_CANDIDATE_V3: &str = "baylee_ai_v5_relational_v2_candidate_v3";

/// The candidate context revision an architecture label requires, if any.
fn candidate_revision(architecture: &Value) -> Option<u64> {
    match architecture.as_str() {
        Some(V5_CANDIDATE_V2) => Some(2),
        Some(V5_CANDIDATE_V3) => Some(3),
        _ => None,
    }
}

/// Content identity of the exact graph and metadata accepted by the loader.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct ModelIdentity {
    /// Major product family; older supported graphs remain V4.
    pub model_family: &'static str,
    /// Neural architecture's model contract version.
    pub model_version: u32,
    /// Input/candidate encoder contract, independent of model architecture.
    pub encoder_version: u32,
    /// Explicit input width for Encoder 9; omitted from archived identities.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub global_feat_width: Option<u32>,
    /// Explicit value-head target, absent only on legacy unmarked exports.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub critic_semantics: Option<super::CriticSemantics4>,
    /// Required explicit architecture for V5; never inferred for archived V4.
    pub architecture: Option<String>,
    /// SHA256 of the loaded ONNX bytes.
    pub onnx_sha256: String,
    /// All present fixed-depth graphs; includes K0 observation graph identity.
    pub depth_graph_sha256: BTreeMap<u8, String>,
    /// SHA256 of the exact companion JSON bytes.
    pub metadata_sha256: String,
    /// Exported parent checkpoint identity when the exporter supplied it.
    pub source_checkpoint_sha256: Option<String>,
    /// Arithmetic of the graphs when it is not FP32 (`float16`); FP32
    /// exports never name it, so their identities are unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub precision: Option<String>,
}

fn version(meta: &Value, key: &str) -> anyhow::Result<u32> {
    u32::try_from(
        meta[key]
            .as_u64()
            .with_context(|| format!("missing {key}"))?,
    )
    .with_context(|| format!("invalid {key}"))
}

fn contract(meta: &Value) -> anyhow::Result<(u32, u32, &'static str)> {
    let encoder = version(meta, "encoder_version")?;
    let model = version(meta, "model_version")?;
    let v4 = (encoder == 5 && model == 2) || ((encoder == 6 || encoder == 7) && model == 3);
    let v5 = (encoder == 7
        && model == 5
        && matches!(
            meta["architecture"].as_str(),
            Some(V5_ARCHITECTURE | V5_ARCHITECTURE_V2 | V5_CANDIDATE_V2 | V5_CANDIDATE_V3)
        ))
        || (matches!(encoder, 8 | 10 | 11)
            && model == 5
            && matches!(
                meta["architecture"].as_str(),
                Some(V5_ARCHITECTURE_V2 | V5_CANDIDATE_V2 | V5_CANDIDATE_V3)
            ))
        || (encoder == 9
            && model == 5
            && matches!(
                meta["architecture"].as_str(),
                Some(V5_ARCHITECTURE_V2 | V5_CANDIDATE_V2)
            ));
    anyhow::ensure!(
        (v4 || v5) && meta["trajectory_version"] == 2 && meta["sampling_version"] == 2,
        "incompatible neural model/encoder/architecture contracts"
    );
    if encoder == 9 {
        anyhow::ensure!(
            meta["global_feat_width"] == 82
                && meta["config"]["global_feat_width"] == 82
                && meta["config"]["relational_revision"] == 2
                && matches!(
                    meta["config"]["candidate_context_revision"].as_u64(),
                    Some(1 | 2)
                ),
            "Encoder 9 requires explicit global width 82 and v5 relational revision 2, candidate revision 1 or 2"
        );
    } else if matches!(encoder, 7 | 8 | 10 | 11) {
        for width in [
            &meta["global_feat_width"],
            &meta["config"]["global_feat_width"],
        ] {
            anyhow::ensure!(
                width.is_null() || *width == 80,
                "Legacy Encoder 7/8 requires global width 80 when explicitly declared"
            );
        }
    }
    if let Some(revision) = candidate_revision(&meta["architecture"]) {
        anyhow::ensure!(
            meta["config"]["relational_revision"] == 2
                && meta["config"]["candidate_context_revision"] == revision,
            "candidate architecture/revision mismatch"
        );
        for key in ["d_model", "n_heads", "n_layers"] {
            anyhow::ensure!(
                meta["config"][key] == meta[key],
                "candidate config dimension mismatch: {key}"
            );
        }
    } else if v5 {
        anyhow::ensure!(
            meta["config"]["candidate_context_revision"].is_null()
                || meta["config"]["candidate_context_revision"] == 1,
            "legacy architecture cannot declare new candidate context"
        );
    }
    if v5 {
        let width = version(meta, "d_model")?;
        let heads = version(meta, "n_heads")?;
        let layers = version(meta, "n_layers")?;
        anyhow::ensure!(
            heads > 0 && width > 0 && width % heads == 0 && layers > 0,
            "invalid V5 hidden width, head count or depth"
        );
    }
    Ok((encoder, model, if v5 { "v5" } else { "v4" }))
}

fn paths(path: &Path) -> (PathBuf, PathBuf) {
    if path.is_dir() {
        return (path.join("model.onnx"), path.join("model.onnx.json"));
    }
    let companion = path.with_extension("onnx.json");
    let metadata = if companion.exists() {
        companion
    } else {
        path.with_file_name("meta.json")
    };
    (path.to_path_buf(), metadata)
}

/// The SHA-256 of the file at `path`; a failure names the path.
pub(super) fn file_digest(path: &Path) -> anyhow::Result<String> {
    let reading = || format!("reading {}", path.display());
    let mut file = std::fs::File::open(path).with_context(reading)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; 16384];
    loop {
        let read = file.read(&mut buffer).with_context(reading)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hex_digest(&hasher.finalize()))
}

pub(super) fn hex_digest(bytes: &[u8]) -> String {
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        write!(output, "{byte:02x}").expect("write to String");
    }
    output
}

pub(super) fn verify_depth_graph(
    path: &Path,
    depth: u8,
    identity: &ModelIdentity,
) -> anyhow::Result<()> {
    let expected = identity.depth_graph_sha256.get(&depth).with_context(|| {
        format!(
            "depth graph was absent from initial model identity: depth {depth} expects {}, \
             which was missing when the model was read",
            path.display()
        )
    })?;
    anyhow::ensure!(
        &file_digest(path)? == expected,
        "depth graph changed since initial model identity: depth {depth}, {}",
        path.display()
    );
    Ok(())
}

fn read_metadata(path: &Path) -> anyhow::Result<(PathBuf, Value, Vec<u8>)> {
    let (graph, metadata) = paths(path);
    let bytes = std::fs::read(&metadata)
        .with_context(|| format!("reading the model metadata {}", metadata.display()))?;
    let meta: Value = serde_json::from_slice(&bytes)
        .with_context(|| format!("parsing the model metadata {}", metadata.display()))?;
    Ok((graph, meta, bytes))
}

/// Route Auto before resolving any legacy precision subdirectories. The
/// selected loader still validates the complete model and its catalog.
pub(super) fn declared_g3_depth(path: &Path) -> anyhow::Result<Option<u8>> {
    let (_, meta, _) = read_metadata(path)?;
    if !super::thinking::graph_depths(&meta)?.contains(&11) {
        return Ok(None);
    }
    Ok(Some(u8::try_from(
        meta["thinking_steps"]
            .as_u64()
            .context("missing thinking_steps")?,
    )?))
}

pub(super) fn read_model(path: &Path) -> anyhow::Result<(PathBuf, Value, ModelIdentity)> {
    let (graph, meta, bytes) = read_metadata(path)?;
    let (encoder_version, model_version, model_family) = contract(&meta)?;
    let critic_semantics = super::critic::read_semantics(&meta)?;
    let source_checkpoint_sha256 = meta["source_checkpoint_sha256"].as_str().map(str::to_owned);
    let precision = meta["precision"].as_str().map(str::to_owned);
    anyhow::ensure!(
        matches!(precision.as_deref(), None | Some("float16")),
        "unsupported graph precision {precision:?}"
    );
    let parent = graph.parent().context("model graph parent")?;
    let mut depth_graph_sha256 = BTreeMap::new();
    let depths = super::thinking::graph_depths(&meta)?;
    let g3 = depths.contains(&11);
    for depth in depths {
        let path = parent.join(format!("model.k{depth}.onnx"));
        if g3 || path.exists() {
            depth_graph_sha256.insert(depth, file_digest(&path)?);
        }
    }
    let onnx_sha256 = file_digest(&graph)?;
    if g3 {
        let k = u8::try_from(version(&meta, "thinking_steps")?)?;
        anyhow::ensure!(
            depth_graph_sha256.get(&k) == Some(&onnx_sha256),
            "G3 default graph differs from model.k{k}.onnx"
        );
    }
    let identity = ModelIdentity {
        model_family,
        model_version,
        encoder_version,
        global_feat_width: (encoder_version == 9).then_some(82),
        critic_semantics,
        architecture: if model_family == "v5" {
            Some(
                meta["architecture"]
                    .as_str()
                    .context("V5 architecture")?
                    .to_owned(),
            )
        } else {
            None
        },
        onnx_sha256,
        depth_graph_sha256,
        metadata_sha256: hex_digest(&Sha256::digest(&bytes)),
        source_checkpoint_sha256,
        precision,
    };
    Ok((graph, meta, identity))
}

/// Validates metadata and fingerprints the graph without opening a model session.
///
/// # Errors
/// Refuses missing/corrupt files or unsupported model/encoder/architecture pairs.
pub fn inspect_model_identity(path: &Path) -> anyhow::Result<ModelIdentity> {
    read_model(path).map(|(_, _, identity)| identity)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn candidate_context_revision_has_a_distinct_strict_identity() {
        for (architecture, revision) in [(V5_CANDIDATE_V2, 2), (V5_CANDIDATE_V3, 3)] {
            for encoder in [7, 8] {
                let mut meta = json!({"encoder_version":encoder,"model_version":5,
                    "architecture":architecture,"trajectory_version":2,"sampling_version":2,
                    "d_model":32,"n_heads":4,"n_layers":1,
                    "config":{"relational_revision":2,"candidate_context_revision":revision,
                        "d_model":32,"n_heads":4,"n_layers":1}});
                assert_eq!(contract(&meta).unwrap(), (encoder, 5, "v5"));
                meta["config"]["candidate_context_revision"] = json!(1);
                assert!(contract(&meta).is_err());
                meta["config"]["candidate_context_revision"] = json!(5 - revision);
                assert!(contract(&meta).is_err());
                meta["config"]["candidate_context_revision"] = json!(revision);
                meta["config"]["relational_revision"] = json!(1);
                assert!(contract(&meta).is_err());
                meta["config"]["relational_revision"] = json!(2);
                meta["architecture"] = json!(V5_ARCHITECTURE_V2);
                assert!(contract(&meta).is_err());
            }
        }
        let decoder_e9 = json!({"encoder_version":9,"model_version":5,
            "architecture":V5_CANDIDATE_V3,"trajectory_version":2,"sampling_version":2,
            "global_feat_width":82,"d_model":32,"n_heads":4,"n_layers":1,
            "config":{"relational_revision":2,"candidate_context_revision":3,
                "global_feat_width":82,"d_model":32,"n_heads":4,"n_layers":1}});
        assert!(contract(&decoder_e9).is_err());
    }

    #[test]
    fn encoder8_requires_v5_relational_v2_without_migrating_legacy_contracts() {
        let mut meta = json!({"encoder_version":8,"model_version":5,
            "architecture":V5_ARCHITECTURE_V2,"trajectory_version":2,"sampling_version":2,
            "d_model":640,"n_heads":10,"n_layers":12});
        assert_eq!(contract(&meta).unwrap(), (8, 5, "v5"));
        meta["architecture"] = json!(V5_ARCHITECTURE);
        assert!(contract(&meta).is_err());
        meta["architecture"] = json!(V5_ARCHITECTURE_V2);
        meta["model_version"] = json!(3);
        assert!(contract(&meta).is_err());
        meta["model_version"] = json!(5);
        meta["encoder_version"] = json!(9);
        assert!(contract(&meta).is_err());
    }

    #[test]
    fn encoder9_binds_explicit_width_and_matching_relational_candidate_revision() {
        for (architecture, candidate) in [(V5_ARCHITECTURE_V2, 1), (V5_CANDIDATE_V2, 2)] {
            let valid = json!({"encoder_version":9,"model_version":5,"architecture":architecture,
                "trajectory_version":2,"sampling_version":2,"global_feat_width":82,
                "d_model":32,"n_heads":4,"n_layers":1,"config":{"d_model":32,"n_heads":4,"n_layers":1,
                    "relational_revision":2,"candidate_context_revision":candidate,"global_feat_width":82}});
            assert_eq!(contract(&valid).unwrap(), (9, 5, "v5"));
            for pointer in [
                "/global_feat_width",
                "/config/global_feat_width",
                "/config/relational_revision",
                "/config/candidate_context_revision",
            ] {
                let mut broken = valid.clone();
                *broken.pointer_mut(pointer).unwrap() = Value::Null;
                assert!(contract(&broken).is_err(), "missing {pointer}");
            }
            for encoder in [7, 8] {
                let mut wrong = valid.clone();
                wrong["encoder_version"] = json!(encoder);
                assert!(contract(&wrong).is_err());
            }
            let mut wrong = valid;
            wrong["config"]["candidate_context_revision"] = json!(3 - candidate);
            assert!(contract(&wrong).is_err());
        }
    }

    #[test]
    fn v4_contracts_remain_supported_and_v5_requires_its_own_architecture() {
        for (encoder, model) in [(5, 2), (6, 3), (7, 3), (7, 5)] {
            let mut meta = json!({"encoder_version":encoder,"model_version":model,
                "trajectory_version":2,"sampling_version":2,"d_model":640,"n_heads":10,"n_layers":12});
            if model == 5 {
                assert!(contract(&meta).is_err());
                meta["architecture"] = json!("unknown");
                assert!(contract(&meta).is_err());
                meta["architecture"] = json!(V5_ARCHITECTURE);
            }
            let (_, _, family) = contract(&meta).unwrap();
            assert_eq!(family, if model == 5 { "v5" } else { "v4" });
        }
        let invalid = json!({"encoder_version":6,"model_version":5,"architecture":V5_ARCHITECTURE,
            "trajectory_version":2,"sampling_version":2});
        assert!(contract(&invalid).is_err());
    }

    #[test]
    fn identity_pins_model_metadata_and_each_runtime_depth_graph_without_onnx() {
        struct Directory(PathBuf);
        impl Drop for Directory {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let directory = Directory(
            std::env::temp_dir().join(format!("baylee-model-identity-{}", uuid::Uuid::now_v7())),
        );
        std::fs::create_dir(&directory.0).unwrap();
        let meta = json!({"encoder_version":7,"model_version":5,"architecture":V5_ARCHITECTURE,
            "trajectory_version":2,"sampling_version":2,"d_model":640,"n_heads":10,"n_layers":12});
        std::fs::write(
            directory.0.join("model.onnx.json"),
            serde_json::to_vec(&meta).unwrap(),
        )
        .unwrap();
        std::fs::write(directory.0.join("model.onnx"), b"main graph fixture").unwrap();
        std::fs::write(
            directory.0.join("model.k0.onnx"),
            b"observation graph fixture",
        )
        .unwrap();
        let identity = inspect_model_identity(&directory.0).unwrap();
        assert_eq!(identity.model_family, "v5");
        assert!(identity.critic_semantics.is_none());
        assert!(
            serde_json::to_value(&identity)
                .unwrap()
                .get("critic_semantics")
                .is_none()
        );
        assert_eq!(identity.architecture.as_deref(), Some(V5_ARCHITECTURE));
        assert_eq!(
            identity.onnx_sha256,
            hex_digest(&Sha256::digest(b"main graph fixture"))
        );
        let path = directory.0.join("model.k0.onnx");
        verify_depth_graph(&path, 0, &identity).unwrap();
        std::fs::write(&path, b"changed graph").unwrap();
        assert!(verify_depth_graph(&path, 0, &identity).is_err());
        assert_ne!(inspect_model_identity(&directory.0).unwrap(), identity);
        assert!(verify_depth_graph(&path, 2, &identity).is_err());
        let mut meta = meta;
        for semantics in [
            json!({"kind":"mtg_side_outcome_utility_v1"}),
            json!({"kind":"failure_terminal_research_utility_v1",
                "objective":"failure_terminal_utility_minus_frozen_source_value_uncentered_v1",
                "target_contract":"failure_terminal_research_v1"}),
        ] {
            meta["critic_semantics"] = semantics.clone();
            std::fs::write(
                directory.0.join("model.onnx.json"),
                serde_json::to_vec(&meta).unwrap(),
            )
            .unwrap();
            let marked = inspect_model_identity(&directory.0).unwrap();
            assert_eq!(
                serde_json::to_value(marked).unwrap()["critic_semantics"],
                semantics
            );
        }
        meta["critic_semantics"] = json!({"kind":"unrecognized"});
        std::fs::write(
            directory.0.join("model.onnx.json"),
            serde_json::to_vec(&meta).unwrap(),
        )
        .unwrap();
        assert!(inspect_model_identity(&directory.0).is_err());
    }

    /// A model directory of `files` beside metadata `read_model` accepts.
    fn model_dir(files: &[&str]) -> tempfile::TempDir {
        let directory = tempfile::tempdir().unwrap();
        let meta = json!({"encoder_version":7,"model_version":5,"architecture":V5_ARCHITECTURE,
            "trajectory_version":2,"sampling_version":2,"d_model":640,"n_heads":10,"n_layers":12});
        for name in files {
            let bytes = if *name == "model.onnx.json" {
                serde_json::to_vec(&meta).unwrap()
            } else {
                name.as_bytes().to_vec()
            };
            std::fs::write(directory.path().join(name), bytes).unwrap();
        }
        directory
    }

    #[test]
    fn g3_fingerprints_and_uses_only_exact_declared_depths() {
        let directory = model_dir(&["model.onnx.json", "model.onnx", "model.k2.onnx"]);
        let dir = directory.path();
        let mut meta: Value =
            serde_json::from_slice(&std::fs::read(dir.join("model.onnx.json")).unwrap()).unwrap();
        let write = |meta: &Value| {
            std::fs::write(
                dir.join("model.onnx.json"),
                serde_json::to_vec(meta).unwrap(),
            )
            .unwrap();
        };
        for depth in [0, 3, 5, 7, 11] {
            let name = format!("model.k{depth}.onnx");
            std::fs::write(dir.join(&name), name.as_bytes()).unwrap();
            meta["graphs"][depth.to_string()] = json!(name);
        }
        // Stale G3 files cannot alter the graph mapping of a legacy export.
        assert_eq!(super::declared_g3_depth(dir).unwrap(), None);
        let old = inspect_model_identity(dir).unwrap();
        assert_eq!(
            old.depth_graph_sha256.keys().copied().collect::<Vec<_>>(),
            [0, 2]
        );
        assert_eq!(
            [0, 1, 2, 3, 4, 5, 6, 7, 8].map(|k| old.depth_graph(k)),
            [0, 1, 2, 4, 4, 8, 8, 8, 8]
        );
        assert!(old.validate_thinking_steps(11).is_err());
        meta["config"] = json!({"thinking_revision":3, "max_thinking_steps":11,
            "default_thinking_steps":3, "deliberation_steps":11, "scratchpad_steps":2});
        meta["thinking_outputs"] = json!({"contract":"deliberation_v2", "depth":"deliberation_steps",
            "trained_steps":11, "scratchpad_steps":2, "names":["think_confidence"]});
        meta["thinking_steps"] = json!(3);
        write(&meta);
        assert!(
            inspect_model_identity(dir).is_err(),
            "mismatched default graph"
        );
        std::fs::copy(dir.join("model.k3.onnx"), dir.join("model.onnx")).unwrap();
        let g3 = inspect_model_identity(dir).unwrap();
        assert_eq!(super::declared_g3_depth(dir).unwrap(), Some(3));
        assert_eq!(
            g3.depth_graph_sha256.keys().copied().collect::<Vec<_>>(),
            [0, 3, 5, 7, 11]
        );
        assert_eq!(g3.depth_graph(0), 0);
        let mut net = super::super::NetPlayer4::without_graphs(7, 8);
        net.model_dir = dir.to_owned();
        net.model_identity = g3;
        net.states_confidence = super::super::thinking::states_confidence(&meta);
        for depth in [3, 5, 7, 11] {
            net.set_thinking_steps(depth).unwrap();
            assert_eq!(net.thinking_steps, depth);
            assert_eq!(net.model_identity.depth_graph(depth), depth);
        }
        for depth in [0, 1, 2, 4, 6, 8, 9, 10, 12, u8::MAX] {
            assert!(net.set_thinking_steps(depth).is_err());
            assert_eq!(net.thinking_steps, 11);
        }
        assert!(net.set_no_thinking().is_err());
        net.set_thinking_steps(3).unwrap();
        assert!(net.set_adaptive_thinking(4, 0.7).is_err());
        net.set_adaptive_thinking(11, 0.7).unwrap();
        assert!(net.set_thinking_steps(11).is_err());
        for key in [
            "/config/thinking_revision",
            "/config/default_thinking_steps",
            "/config/max_thinking_steps",
            "/config/deliberation_steps",
            "/config/scratchpad_steps",
            "/thinking_outputs/scratchpad_steps",
            "/thinking_outputs/names",
            "/thinking_outputs/trained_steps",
            "/thinking_outputs/contract",
            "/thinking_outputs/depth",
            "/graphs/5",
            "/thinking_steps",
        ] {
            let mut broken = meta.clone();
            *broken.pointer_mut(key).unwrap() = Value::Null;
            write(&broken);
            assert!(inspect_model_identity(dir).is_err(), "{key}");
        }
        write(&meta);
        std::fs::remove_file(dir.join("model.k11.onnx")).unwrap();
        assert!(inspect_model_identity(dir).is_err());
    }

    /// A missing graph or metadata is named by its path, not only by the
    /// operating system's "No such file or directory".
    #[test]
    fn a_missing_model_file_is_named_by_its_path() {
        let directory = model_dir(&["model.onnx.json", "model.k2.onnx"]);
        let why = format!(
            "{:#}",
            inspect_model_identity(directory.path()).unwrap_err()
        );
        let graph = directory.path().join("model.onnx").display().to_string();
        assert!(why.contains(&format!("reading {graph}: ")), "{why}");

        let directory = model_dir(&["model.onnx", "model.k2.onnx"]);
        let why = format!(
            "{:#}",
            inspect_model_identity(directory.path()).unwrap_err()
        );
        let metadata = directory.path().join("model.onnx.json");
        assert!(
            why.contains(&format!(
                "reading the model metadata {}: ",
                metadata.display()
            )),
            "{why}"
        );

        std::fs::write(&metadata, b"{").unwrap();
        let why = format!(
            "{:#}",
            inspect_model_identity(directory.path()).unwrap_err()
        );
        assert!(
            why.contains(&format!(
                "parsing the model metadata {}: ",
                metadata.display()
            )),
            "{why}"
        );
    }

    /// A depth graph that was missing when the model was read names its
    /// depth and the file it was expected in.
    #[test]
    fn a_depth_graph_absent_from_the_identity_names_its_depth_and_file() {
        let directory = model_dir(&["model.onnx.json", "model.onnx", "model.k2.onnx"]);
        let identity = inspect_model_identity(directory.path()).unwrap();
        let deep = directory.path().join("model.k2.onnx");
        verify_depth_graph(&deep, 2, &identity).unwrap();

        let observation = directory.path().join("model.k0.onnx");
        let why = verify_depth_graph(&observation, 0, &identity)
            .unwrap_err()
            .to_string();
        assert!(why.contains("absent from initial model identity"), "{why}");
        assert!(
            why.contains(&format!("depth 0 expects {}", observation.display())),
            "{why}"
        );

        std::fs::write(&deep, b"changed graph").unwrap();
        let why = verify_depth_graph(&deep, 2, &identity)
            .unwrap_err()
            .to_string();
        assert!(
            why.contains(&format!("depth 2, {}", deep.display())),
            "{why}"
        );
        std::fs::remove_file(&deep).unwrap();
        let why = format!("{:#}", verify_depth_graph(&deep, 2, &identity).unwrap_err());
        assert!(
            why.contains(&format!("reading {}: ", deep.display())),
            "{why}"
        );
    }

    #[test]
    fn v5_revision_two_is_explicit_and_unknown_revision_three_is_refused() {
        let mut meta = serde_json::json!({"encoder_version":7,"model_version":5,
            "architecture":V5_ARCHITECTURE_V2,"trajectory_version":2,"sampling_version":2,
            "d_model":640,"n_heads":10,"n_layers":12});
        assert_eq!(contract(&meta).unwrap().2, "v5");
        meta["architecture"] = serde_json::json!("baylee_ai_v5_relational_v3");
        assert!(contract(&meta).is_err());
    }
}
