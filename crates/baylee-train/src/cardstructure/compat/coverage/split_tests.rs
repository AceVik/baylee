use crate::cardstructure::{
    Forest,
    compat::{Compared, superset},
    digest, digest_bytes,
};
use serde_json::{Value, json};

fn fixture() -> anyhow::Result<(Compared, Value)> {
    let model = Forest::new();
    let mut compiled = Forest::new();
    let common = compiled.node("shared", &[], vec![]);
    let held = compiled.node("held", &[], vec![common]);
    let other = compiled.node("outside", &[], vec![]);
    let mut faces = Vec::new();
    for (card, face, node) in [
        (3, 0, common),
        (10, 0, held),
        (3, 1, common),
        (10, 1, common),
        (4, 0, 0),
    ] {
        let root = format!("c/{card}/{face}");
        compiled.roots.insert(root.clone(), node);
        faces.push(json!({"root":root,"card":card,"face":face}));
    }
    for root in ["a/3/0/0", "t/10", "ta/10/0", "q/1"] {
        compiled.roots.insert(root.into(), other);
    }
    let labels = json!({"version":1,"catalog_sha256":digest(&compiled)?,"faces":faces});
    let report = superset(&model, &compiled);
    let compared = Compared {
        model,
        compiled,
        report,
    };
    Ok((compared, labels))
}

#[test]
fn split_by_card_counts_faces_and_excludes_other_roots() -> anyhow::Result<()> {
    let (compared, labels) = fixture()?;
    let bytes = serde_json::to_vec(&labels)?;
    let result = serde_json::to_value(compared.card_stage_coverage(&bytes, 10)?)?;
    assert_eq!(result["holdout_every"], 10);
    assert_eq!(result["train_faces"], 3);
    assert_eq!(result["validation_faces"], 2);
    assert_eq!(result["both"], json!(["shared"]));
    assert_eq!(result["train_only"], json!([]));
    assert_eq!(result["validation_only"], json!(["held"]));
    assert_eq!(result["neither"], json!(["outside"]));
    assert_eq!(result["train_tag_faces"], json!([0, 1, 2, 3]));
    assert_eq!(result["validation_only_tag_faces"], json!([1]));
    assert_eq!(result["train_single_card_tag_faces"], json!([0, 2]));
    assert_eq!(result["train_repeated_node_faces"], json!([]));
    let alternate = serde_json::to_value(compared.card_stage_coverage(&bytes, 3)?)?;
    assert_eq!(alternate["train_only"], json!(["held"]));
    assert_eq!(alternate["validation_only"], json!([]));
    assert_eq!(alternate["validation_only_tag_faces"], json!([]));
    for split in ["train", "validation"] {
        let counts = &result[split];
        assert_eq!(counts["any_new_tag"]["roots"], 2);
        assert_eq!(counts["any_new_tag"]["cards"], 1);
        assert_eq!(counts["by_tag"]["shared"], counts["any_new_tag"]);
        assert_eq!(counts["by_tag"]["outside"]["roots"], 0);
        assert_eq!(counts["by_tag"]["outside"]["cards"], 0);
    }
    assert_eq!(result["train"]["by_tag"]["held"]["roots"], 0);
    assert_eq!(result["validation"]["by_tag"]["held"]["roots"], 1);
    assert_eq!(result["validation"]["by_tag"]["held"]["cards"], 1);
    Ok(())
}

#[test]
fn shared_paths_count_nodes_not_tag_names_and_exclude_validation() -> anyhow::Result<()> {
    let (mut compared, mut labels) = fixture()?;
    let f = &mut compared.compiled;
    let leaf = f.roots["c/3/0"];
    let other_leaf = f.node("shared", &[1], vec![]);
    let known = f.node("Unknown", &[], vec![leaf]);
    let repeated = f.node("Unknown", &[], vec![known, known]);
    let distinct = f.node("Unknown", &[], vec![leaf, other_leaf]);
    f.roots.insert("c/3/0".into(), repeated);
    f.roots.insert("c/10/1".into(), repeated);
    f.roots.insert("c/4/0".into(), distinct);
    labels["catalog_sha256"] = json!(digest(f)?);
    compared.report = superset(&compared.model, f);
    let bytes = serde_json::to_vec(&labels)?;
    let result = serde_json::to_value(compared.card_stage_coverage(&bytes, 10)?)?;
    assert_eq!(result["train_repeated_node_faces"], json!([0]));
    assert_eq!(result["train_single_card_tag_faces"], json!([]));
    assert_eq!(result["train"]["by_tag"]["shared"]["cards"], 2);
    Ok(())
}

#[test]
fn face_masks_bind_to_label_order_even_for_shared_nodes() -> anyhow::Result<()> {
    let (compared, mut labels) = fixture()?;
    let before = serde_json::to_vec(&labels)?;
    labels["faces"].as_array_mut().unwrap().swap(1, 4);
    let bytes = serde_json::to_vec(&labels)?;
    let result = serde_json::to_value(compared.card_stage_coverage(&bytes, 10)?)?;
    assert_eq!(result["labels_sha256"], digest_bytes(&bytes));
    assert_ne!(result["labels_sha256"], digest_bytes(&before));
    assert_eq!(result["train_tag_faces"], json!([0, 2, 3, 4]));
    assert_eq!(result["validation_only_tag_faces"], json!([4]));
    Ok(())
}

#[test]
fn split_requires_complete_unique_faces_of_this_catalog() -> anyhow::Result<()> {
    let (compared, labels) = fixture()?;
    let bytes = serde_json::to_vec(&labels)?;
    for every in [0, 1, 11] {
        assert!(compared.card_stage_coverage(&bytes, every).is_err());
    }
    let mut missing = labels.clone();
    missing["faces"].as_array_mut().unwrap().pop();
    let mut duplicate = labels.clone();
    let extra = labels["faces"][0].clone();
    duplicate["faces"].as_array_mut().unwrap().push(extra);
    for bad in [missing, duplicate] {
        let bytes = serde_json::to_vec(&bad)?;
        assert!(compared.card_stage_coverage(&bytes, 10).is_err());
    }
    for (path, value) in [
        ("/version", json!(2)),
        ("/catalog_sha256", json!("ab".repeat(32))),
        ("/faces/0/root", json!("c/99/0")),
        ("/faces/0/root", json!("t/10")),
        ("/faces/0/card", json!(10)),
        ("/faces/0/face", json!(1)),
    ] {
        let mut bad = labels.clone();
        *bad.pointer_mut(path).unwrap() = value;
        let bytes = serde_json::to_vec(&bad)?;
        assert!(compared.card_stage_coverage(&bytes, 10).is_err(), "{path}");
    }
    Ok(())
}
