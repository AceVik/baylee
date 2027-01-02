//! Bind the replay evidence to its decision, including the absence of evidence.
//! Equal candidate indices in different decisions are not interchangeable.
use anyhow::{Context as _, Result, bail};
use serde::Deserialize as _;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

// The decision ID uses Rust JSON spelling. For a cross-language check of the
// actual inputs use the captured scalar types in little-endian order instead.
fn inputs_digest(tensors: &Value) -> Result<[u8; 32]> {
    let tensors = tensors.as_object().context("missing captured tensors")?;
    let mut names: Vec<_> = tensors.keys().collect();
    names.sort_unstable();
    let mut hash = Sha256::new();
    for name in names {
        let tensor = &tensors[name];
        let values = tensor["data"].as_array().context("missing tensor data")?;
        let dtype = tensor["dtype"].as_str().context("missing tensor type")?;
        hash.update(serde_json::to_vec(&(
            name,
            dtype,
            &tensor["dims"],
            values.len(),
        ))?);
        match dtype {
            "f32" => {
                for v in values {
                    hash.update(f32::deserialize(v)?.to_le_bytes());
                }
            }
            "i64" => {
                for v in values {
                    hash.update(i64::deserialize(v)?.to_le_bytes());
                }
            }
            "bool" => {
                for v in values {
                    hash.update([u8::from(bool::deserialize(v)?)]);
                }
            }
            _ => bail!("unknown tensor type {dtype}"),
        }
    }
    Ok(hash.finalize().into())
}

pub(super) fn digest(source: &str, rows: &[Value]) -> Result<[u8; 32]> {
    let mut bindings = Vec::with_capacity(rows.len());
    for row in rows {
        let proof = row
            .get("mana_waste")
            .map(|m| [&m["turn"], &m["units"], &m["milli"]]);
        bindings.push((
            &row["position_sha256"],
            &row["decision_sha256"],
            &row["prefix_len"],
            &row["split"],
            &row["preferred"],
            &row["rejected"],
            &row["baseline"],
            proof,
            inputs_digest(&row["tensors"])?,
        ));
    }
    let bytes = serde_json::to_vec(&(source, bindings))?;
    Ok(Sha256::digest(bytes).into())
}

const TAP_CONTRACT: &str = "sol_choice_tap_v2";

// Keep the v1 binding intact. Its commitment to every decision and every
// charge (including absent charges) also anchors the ordered tap aliases.
pub(super) fn bind(
    output: &mut Value,
    source: &str,
    rows: &[Value],
    verify_mana: bool,
) -> Result<()> {
    let has_alias = rows.iter().any(|row| row.get("tap_alias").is_some());
    if !has_alias && !verify_mana {
        return Ok(());
    }
    let base = super::hex(&digest(source, rows)?);
    if verify_mana {
        output["mana_contract"] = json!("sol_expired_tap_v1");
        output["mana_binding_sha256"] = json!(base);
    }
    if has_alias {
        let aliases: Vec<_> = rows.iter().map(|row| row.get("tap_alias")).collect();
        let bytes = serde_json::to_vec(&(TAP_CONTRACT, base, aliases))?;
        output["contract"] = json!(TAP_CONTRACT);
        output["tap_binding_sha256"] = json!(super::hex(&Sha256::digest(bytes)));
    }
    Ok(())
}

#[cfg(test)]
fn trainer_rows() -> Vec<Value> {
    // Shared with test_puzzle5_mana_binding.py. Two equal index pairs,
    // only one witness, then an independent row in the other split.
    let mut rows = Vec::new();
    for (n, tag) in ["a", "b", "c"].into_iter().enumerate() {
        rows.push(json!({
            "position_sha256": if n < 2 { "d" } else { "f" }.repeat(64),
            "decision_sha256": tag.repeat(64),
            "split": if n < 2 { "fit" } else { "dev" },
            "prefix_len": if n == 0 { 7 } else { 0 },
            "preferred": 1, "rejected": 0, "baseline": 2, "kind": "Priority",
            "tensors": {
                "cand_scalar": {"dtype": "f32", "dims": [1,3], "data": [0.1_f32,-0.0_f32,1.0e-9_f32]},
                "cand_mask": {"dtype": "bool", "dims": [1,3], "data": [true,true,true]},
                "cand_entity_idx": {"dtype": "i64", "dims": [1,3], "data": [n,-1,4]}
            }
        }));
    }
    rows[0]["mana_waste"] = json!({"turn": 2, "units": 1, "tap": 0, "pass": 1, "milli": 2});
    rows
}

#[test]
fn matches_the_trainer_vector() {
    let rows = trainer_rows();
    let actual = digest(&"e".repeat(64), &rows).unwrap();
    assert_eq!(
        super::hex(&actual),
        "da09260757e6e08076617c615da326796d10ce1fde245dca5ff6c23816baa019"
    );
}

#[test]
fn aliases_bind_the_ordered_trainer_vector() {
    // Hash fixture only. The first row deliberately uses the old vector's
    // non-opening prefix and carries no tap alias.
    let mut rows = trainer_rows();
    let source = "e".repeat(64);
    let mut output = json!({"contract":"sol_choice_v1"});
    bind(&mut output, &source, &rows, true).unwrap();
    assert_eq!(output["contract"], "sol_choice_v1");
    assert!(output.get("tap_binding_sha256").is_none());
    let original = output["mana_binding_sha256"].clone();
    rows[1]["tap_alias"] = json!([1, 0, 2]);
    rows[2]["tap_alias"] = json!([1, 0, 2]);
    bind(&mut output, &source, &rows, true).unwrap();
    assert_eq!(output["contract"], TAP_CONTRACT);
    assert_eq!(output["mana_binding_sha256"], original);
    assert_eq!(
        output["tap_binding_sha256"],
        "34f24a3e88f970a239f08a66e9cec2198c6871386f2c9fc2e67f53020e599481"
    );
    rows[0].as_object_mut().unwrap().remove("mana_waste");
    let mut uncharged = json!({});
    bind(&mut uncharged, &source, &rows, false).unwrap();
    assert!(uncharged.get("mana_binding_sha256").is_none());
    assert!(uncharged.get("mana_contract").is_none());
    assert_ne!(
        uncharged["tap_binding_sha256"],
        output["tap_binding_sha256"]
    );
    rows[2]["tap_alias"] = json!([1, 2, 0]);
    bind(&mut output, &source, &rows, false).unwrap();
    assert_ne!(
        uncharged["tap_binding_sha256"],
        output["tap_binding_sha256"]
    );
}
