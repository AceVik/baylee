//! Bind the replay evidence to its decision, including the absence of evidence.
//! Equal candidate indices in different decisions are not interchangeable.
use anyhow::{Context as _, Result, bail};
use serde::Deserialize as _;
use serde_json::Value;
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

#[test]
fn matches_the_trainer_vector() {
    use serde_json::json;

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
    let actual = digest(&"e".repeat(64), &rows).unwrap();
    assert_eq!(
        super::hex(&actual),
        "da09260757e6e08076617c615da326796d10ce1fde245dca5ff6c23816baa019"
    );
}
