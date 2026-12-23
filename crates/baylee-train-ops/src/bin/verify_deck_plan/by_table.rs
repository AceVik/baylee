//! Diagnostic counts only. Seats and lists sharing a table are dependent.
use super::casts::Totals;
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};

/// Called only after checking all trace files, bindings and game counters.
pub(super) fn summarize(trial: &Value, games: usize) -> Result<Vec<Value>> {
    let cmp = &trial["comparison"];
    let format = trial["format"].as_str().context("missing format")?;
    let first = trial["seed"].as_u64().context("missing first seed")?;
    let opponents: Vec<[u8; 32]> = serde_json::from_value(cmp["opponent_digests"].clone())?;
    let tables = cmp["tables"].as_array().context("missing tables")?;
    ensure!(
        cmp["format"] == format && !opponents.is_empty() && opponents.len() <= tables.len(),
        "invalid format or opponent rotation"
    );
    let mut result = Vec::new();
    for (index, table) in tables.iter().enumerate() {
        let seed = first
            .checked_add(u64::try_from(index)?)
            .context("table seed overflow")?;
        let opponent = index % opponents.len();
        ensure!(
            table["seed"] == seed && table["opponent_index"] == opponent,
            "wrong table schedule"
        );
        for arm in ["base", "challenger", "control"] {
            if arm == "control" && cmp.get("control").is_none() {
                continue;
            }
            let pair = table[format!("{arm}_by_seat")]
                .as_array()
                .context("missing pair")?;
            ensure!(pair.len() == 2, "expected two seats");
            let mut totals = Totals::default();
            let mut seats = Vec::new();
            let mut sources = Vec::new();
            let mut hands = Vec::new();
            for game in pair {
                let receipt = &game["plan_probe"]["trace"];
                let rows = serde_json::from_value(receipt["rows"].clone())?;
                let (_, bonus) = totals.add(&receipt["e11_cast_coverage"], rows)?;
                seats.push(bonus.context("missing subtype counters")?);
                if let Some(counts) = receipt["e11_cast_coverage"].get("subtype_sources") {
                    sources.push(counts);
                }
                if let Some(counts) = receipt["e11_cast_coverage"].get("subtype_hand") {
                    hands.push(counts);
                }
            }
            let mut report = json!({
                "format":format, "table":index, "seed":seed, "opponent_index":opponent,
                "arm":arm, "deck_hash":trial["plan_probe"][arm]["deck_hash"],
                "bonus_by_seat":seats, "combined":totals
            });
            if !sources.is_empty() {
                report["sources_by_seat"] = json!(sources);
            }
            if !hands.is_empty() {
                report["hand_by_seat"] = json!(hands);
            }
            result.push(report);
        }
    }
    ensure!(
        result.len().checked_mul(2) == Some(games),
        "missing paired coverage"
    );
    Ok(result)
}

#[test]
fn retain_zero_games_and_reject_switched_tables() -> Result<()> {
    let mut coverage = json!(Totals::default());
    let empty = json!({"unknown_copies":0, "matched_copies":0, "unmatched_copies":0,
        "casts_with_match":0,"menus_with_match":0,"menus_with_contrast":0});
    coverage["mana_cast"] = empty.clone();
    coverage["subtype_bonus"] = empty;
    let game = json!({"plan_probe":{"trace":{"rows":1,"e11_cast_coverage":coverage}}});
    let mut hit = game.clone();
    let counts = &mut hit["plan_probe"]["trace"]["e11_cast_coverage"];
    for field in [
        "priority_menus",
        "menus_with_hand_casts",
        "legal_hand_casts",
        "linked_creatures",
        "partner_copies",
        "unknown_entry_copies",
    ] {
        counts[field] = json!(1);
    }
    counts["mana_cast"]["unknown_copies"] = json!(1);
    for field in ["matched_copies", "casts_with_match", "menus_with_match"] {
        counts["subtype_bonus"][field] = json!(1);
    }
    let table = |i| {
        json!({"seed":40+i, "opponent_index":i, "base_by_seat":[game,hit],
        "challenger_by_seat":[game,game],"control_by_seat":[hit,hit]})
    };
    let mut trial = json!({"seed":40, "format":"highlander",
        "comparison":{"format":"highlander","control":{}, "opponent_digests":vec![[0u8;32],[1u8;32]],
            "tables":[table(0),table(1)]}});
    let pairs = summarize(&trial, 12)?;
    assert_eq!(pairs.len(), 6);
    assert_eq!(pairs[0]["bonus_by_seat"][0]["menus_with_match"], 0);
    assert_eq!(pairs[0]["bonus_by_seat"][1]["menus_with_match"], 1);
    assert_eq!(pairs[1]["combined"]["subtype_bonus"]["menus_with_match"], 0);
    assert_eq!(pairs[2]["combined"]["subtype_bonus"]["menus_with_match"], 2);
    assert_eq!(pairs[3]["seed"], 41);
    assert!(pairs[0].get("sources_by_seat").is_none());
    assert!(pairs[0].get("hand_by_seat").is_none());
    let mut latest = trial.clone();
    for table in latest["comparison"]["tables"].as_array_mut().unwrap() {
        for key in ["base_by_seat", "challenger_by_seat", "control_by_seat"] {
            for entry in table[key].as_array_mut().unwrap() {
                let coverage = &mut entry["plan_probe"]["trace"]["e11_cast_coverage"];
                let count = coverage["priority_menus"].as_u64().unwrap();
                coverage["subtype_sources"] = json!({
                    "menus_with_source":count,"source_copies":count,
                    "menus_with_cast":count,"menus_with_alternatives":0
                });
                coverage["subtype_hand"] = json!({
                    "menus_with_source":count,"source_copies":count,
                    "menus_with_legal":count,"legal_copies":count,
                    "menus_with_candidate":count,"candidate_copies":count
                });
            }
        }
    }
    let pairs = summarize(&latest, 12)?;
    assert_eq!(pairs[0]["sources_by_seat"][0]["menus_with_cast"], 0);
    assert_eq!(pairs[0]["sources_by_seat"][1]["menus_with_cast"], 1);
    assert_eq!(pairs[2]["combined"]["subtype_sources"]["source_copies"], 2);
    assert_eq!(pairs[0]["hand_by_seat"][0]["source_copies"], 0);
    assert_eq!(pairs[0]["hand_by_seat"][1]["legal_copies"], 1);
    assert_eq!(pairs[2]["combined"]["subtype_hand"]["candidate_copies"], 2);
    assert!(summarize(&trial, 10).is_err());
    let last = &mut trial["comparison"]["tables"][1];
    last["seed"] = json!(40);
    assert!(summarize(&trial, 12).is_err());
    trial["comparison"]["tables"][1]["seed"] = json!(41);
    trial["comparison"]["tables"][1]["opponent_index"] = json!(0);
    assert!(summarize(&trial, 12).is_err());
    Ok(())
}
