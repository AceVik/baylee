use super::check_binding;
use serde_json::{Value, json};

#[test]
fn bind_every_file_and_compare_catalogs_by_content() -> anyhow::Result<()> {
    use super::{check_files, fingerprint, sha256};
    use std::fs;

    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let graphs = root.join("graphs");
    fs::create_dir(&graphs)?;
    let current = root.join("current.json");
    let rules = json!({"roots": {}, "nodes": []});
    let catalog = fingerprint(&rules)?;
    fs::write(&current, serde_json::to_vec_pretty(&rules)?)?;
    fs::write(
        graphs.join("card_structure.json"),
        serde_json::to_vec(&rules)?,
    )?;
    fs::write(root.join("net.pt"), b"checkpoint")?;
    let checkpoint = sha256(&root.join("net.pt"))?;
    fs::write(graphs.join("model.onnx"), b"graph")?;
    fs::write(graphs.join("model.k2.onnx"), b"graph")?;
    let graph = sha256(&graphs.join("model.onnx"))?;
    let (mut model, _, _) = fixture();
    let id = &mut model["identity"];
    let meta = json!({
        "encoder_version":11, "model_version":5, "architecture":id["architecture"],
        "critic_semantics":id["critic_semantics"], "source_checkpoint_sha256":checkpoint,
        "structure_sha256":catalog, "thinking_steps":2, "graphs":{"2":"model.k2.onnx"}
    });
    let metadata = graphs.join("model.onnx.json");
    fs::write(&metadata, serde_json::to_vec_pretty(&meta)?)?;
    id["metadata_sha256"] = sha256(&metadata)?.into();
    id["source_checkpoint_sha256"] = checkpoint.into();
    id["onnx_sha256"] = json!(graph);
    id["depth_graph_sha256"]["2"] = graph.into();
    model["catalog"]["catalog_sha256"] = json!(catalog);
    model["catalog"]["model_structure_sha256"] = catalog.into();
    check_files(&model, root, &current)?;
    for path in [
        root.join("net.pt"),
        graphs.join("model.onnx"),
        graphs.join("model.k2.onnx"),
        metadata,
        graphs.join("card_structure.json"),
        current.clone(),
    ] {
        let valid = fs::read(&path)?;
        fs::write(&path, b"{}")?;
        assert!(
            check_files(&model, root, &current).is_err(),
            "{}",
            path.display()
        );
        fs::write(path, valid)?;
    }
    Ok(())
}

fn fixture() -> (Value, String, String) {
    let checkpoint = "ac".repeat(32);
    let catalog = "bd".repeat(32);
    let model = json!({
        "identity": {
            "model_family": "v5",
            "model_version": 5,
            "encoder_version": 11,
            "architecture": "baylee_ai_v5_relational_v2",
            "critic_semantics": {"kind": "mtg_side_outcome_utility_v1"},
            "metadata_sha256": "ce".repeat(32),
            "source_checkpoint_sha256": checkpoint,
            "onnx_sha256": "df".repeat(32),
            "depth_graph_sha256": {"0": "e0".repeat(32), "2": "df".repeat(32)}
        },
        "catalog": {
            "policy": "exact",
            "identical": true,
            "model_structure_sha256": catalog,
            "catalog_sha256": catalog,
            "new_roots": 0,
            "new_tags": 0,
            "appended_cards": 0,
            "appended_tokens": 0,
            "changed_roots": 0,
            "withdrawn": []
        },
        "rule_refs_left_out": 0
    });
    (model, checkpoint, catalog)
}

#[test]
fn exact_v5_e11_requires_the_independent_checkpoint_and_catalog() -> anyhow::Result<()> {
    let (model, checkpoint, catalog) = fixture();
    check_binding(&model, &checkpoint, &catalog)?;
    let other = "01".repeat(32);
    assert!(check_binding(&model, &other, &catalog).is_err());
    assert!(check_binding(&model, &checkpoint, &other).is_err());
    Ok(())
}

#[test]
fn reject_incompatible_or_incomplete_graph_identity() {
    let (model, checkpoint, catalog) = fixture();
    for (field, wrong) in [
        ("model_family", json!("v4")),
        ("model_version", json!(4)),
        ("encoder_version", json!(10)),
        ("architecture", json!("unknown")),
        ("precision", json!("float16")),
        ("source_checkpoint_sha256", json!("14".repeat(32))),
        ("metadata_sha256", json!("ab".repeat(31))),
        ("onnx_sha256", json!("ab".repeat(32))),
        ("depth_graph_sha256", json!({"0":"e0".repeat(32)})),
        (
            "depth_graph_sha256",
            json!({"0":"e0".repeat(32), "2":"ab".repeat(32)}),
        ),
    ] {
        let mut changed = model.clone();
        changed["identity"][field] = wrong;
        assert!(
            check_binding(&changed, &checkpoint, &catalog).is_err(),
            "{field}"
        );
    }
    let mut invalid = model;
    invalid["identity"]["onnx_sha256"] = json!("x".repeat(64));
    invalid["identity"]["depth_graph_sha256"]["2"] = json!("x".repeat(64));
    assert!(check_binding(&invalid, &checkpoint, &catalog).is_err());
}

#[test]
fn reject_catalog_drift_ablation_and_omissions_independently() {
    let (model, checkpoint, catalog) = fixture();
    for (field, wrong) in [
        ("policy", json!("drift")),
        ("policy", json!("superset")),
        ("identical", json!(false)),
        ("model_structure_sha256", json!("11".repeat(32))),
        ("catalog_sha256", json!("11".repeat(32))),
        ("new_roots", json!(1)),
        ("new_tags", json!(1)),
        ("appended_cards", json!(1)),
        ("appended_tokens", json!(1)),
        ("changed_roots", json!(1)),
        ("withdrawn", json!([{"owner":"card/42","name":"Example"}])),
        ("identity_left_out", json!(true)),
        ("rule_table_ablation", json!({"blind_card_names":true})),
    ] {
        let mut changed = model.clone();
        changed["catalog"][field] = wrong;
        assert!(
            check_binding(&changed, &checkpoint, &catalog).is_err(),
            "{field}"
        );
    }
    let mut omitted = model;
    omitted["rule_refs_left_out"] = json!(1);
    assert!(check_binding(&omitted, &checkpoint, &catalog).is_err());
}
