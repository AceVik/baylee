use super::*;
use baylee_core::generated::index::{
    BREYA_ETHERIUM_SHAPER as BREYA, COUNTERSPELL, FOREST, ISLAND, LIGHTNING_BOLT as BOLT, MOUNTAIN,
    SHOCK, TAYAM_LUMINOUS_ENIGMA as TAYAM,
};
use baylee_train_ops::files::read_json;
use std::fs;

fn catalog(rows: Value) -> Value {
    json!({"existing_decks": rows, "manifest_rejected": []})
}

fn list(key: &str, cards: &[(CardIndex, u32)], leaders: &[CardIndex]) -> Value {
    let main = cards.iter().copied().collect::<Copies>();
    let format = if leaders.is_empty() {
        "standard"
    } else {
        "commander"
    };
    json!({"id": key, "split": "train", "format": format, "main": main, "commanders": leaders})
}

fn args(folder: &std::path::Path, old: &Value, new: &Value) -> Result<Args> {
    let prior = folder.join("prior.json");
    let candidates = folder.join("candidates.json");
    atomic_json(&prior, old)?;
    atomic_json(&candidates, new)?;
    Ok(Args {
        history: vec![prior],
        candidates,
        split: None,
        history_split: None,
        deck_root: folder.to_owned(),
        near: 0.8,
        out: folder.join("audit"),
    })
}

#[test]
fn basic_swaps_do_not_dilute_copy_overlap_or_inflate_disjoint_strategies() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let old = list("old", &[(BOLT, 4), (SHOCK, 4), (MOUNTAIN, 52)], &[]);
    let candidates = json!([
        list("same core", &[(BOLT, 4), (SHOCK, 4), (FOREST, 52)], &[]),
        list(
            "boundary",
            &[(BOLT, 4), (SHOCK, 4), (COUNTERSPELL, 2), (ISLAND, 50)],
            &[]
        ),
        list("new", &[(COUNTERSPELL, 8), (MOUNTAIN, 52)], &[]),
        list("copies", &[(BOLT, 1), (SHOCK, 2), (MOUNTAIN, 57)], &[])
    ]);
    let args = args(dir.path(), &catalog(json!([old])), &catalog(candidates))?;
    run(&args)?;
    let rows = &read_json(&args.out.join("audit.json"))?["decks"];
    assert_eq!(rows[0]["nearest_nonbasic_copies"]["jaccard"], 1.0);
    assert!(rows[0]["same_cards"].is_null());
    assert_eq!(rows[1]["nearest_nonbasic_copies"]["jaccard"], 0.8);
    assert_eq!(rows[2]["nearest_nonbasic_copies"]["jaccard"], 0.0);
    assert_eq!(rows[3]["nearest_nonbasic_copies"]["jaccard"], 0.375);
    assert_eq!(rows[3]["nearest_distinct"]["jaccard"], 1.0);
    assert_eq!(
        read_json(&args.out.join("clean-keys.json"))?,
        json!(["new"])
    );
    assert!(run(&args).is_err());
    Ok(())
}

#[test]
fn commanders_are_unordered_and_flat_history_cannot_claim_leader_roles() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let old = list("prior", &[(BOLT, 2)], &[TAYAM, BREYA]);
    let candidates = json!([
        list("same", &[(BOLT, 2)], &[BREYA, TAYAM]),
        list("same leaders", &[(SHOCK, 2)], &[BREYA, TAYAM]),
        list("flat", &[(COUNTERSPELL, 1)], &[BREYA]),
        list("swapped", &[(BOLT, 2), (TAYAM, 1)], &[BREYA])
    ]);
    let mut args = args(dir.path(), &catalog(json!([old])), &catalog(candidates))?;
    let flat = dir.path().join("run.json");
    atomic_json(
        &flat,
        &json!({"decks":[{"key":"flat-key","cards":[BREYA, COUNTERSPELL]}]}),
    )?;
    args.history.push(flat);
    run(&args)?;
    let rows = &read_json(&args.out.join("audit.json"))?["decks"];
    assert_eq!(rows[0]["exact_main_and_commanders"]["id"], "prior");
    assert_eq!(rows[1]["same_commanders"]["id"], "prior");
    assert_eq!(rows[1]["clean"], true);
    assert_eq!(rows[2]["same_cards"]["history_index"], 1);
    assert!(rows[2]["exact_main_and_commanders"].is_null());
    assert!(rows[2]["same_commanders"].is_null());
    assert_eq!(rows[3]["same_cards"]["id"], "prior");
    assert!(rows[3]["exact_main_and_commanders"].is_null());
    assert_eq!(rows[3]["clean"], false);
    Ok(())
}

#[test]
fn selected_manifest_keeps_order_and_metadata_and_checks_all_history_formats() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let mut decks = Vec::new();
    for (id, split, card) in [
        ("train", "train", "Lightning Bolt"),
        ("copy", "test", "Lightning Bolt"),
        ("z", "test", "Shock"),
        ("pilot", "test", "Giant Growth"),
        ("a", "test", "Counterspell"),
    ] {
        fs::write(
            root.join(id),
            format!("[deck:Example]\n1 {card}\n[sideboard]\n1 Mountain\n"),
        )?;
        let format = if id == "train" {
            "highlander"
        } else {
            "constructed"
        };
        decks.push(json!({"id":id,"path":id,"format":format,"split":split,"extra":42}));
    }
    let mut pilot = list("pilot", &[(FOREST, 5), (BOLT, 1)], &[]);
    pilot["split"] = json!("val");
    let mut args = args(root, &catalog(json!([pilot])), &json!({"decks":decks}))?;
    args.history.push(args.candidates.clone());
    args.split = Some("test".into());
    args.history_split = Some("train".into());
    run(&args)?;
    let report = read_json(&args.out.join("audit.json"))?;
    assert_eq!(report["total"], 4);
    assert_eq!(report["by_format"]["constructed"]["clean"], 2);
    assert_eq!(report["decks"][2]["same_key"]["id"], "pilot");
    let manifest = read_json(&args.out.join("clean-manifest.json"))?;
    assert_eq!(manifest["decks"], json!([decks[2], decks[4]]));
    Ok(())
}

#[test]
fn matching_keys_do_not_mask_exact_matches_in_a_later_history() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let old = list("reused", &[(BOLT, 2)], &[]);
    let new = list("reused", &[(SHOCK, 2)], &[]);
    let mut args = args(dir.path(), &catalog(json!([old])), &catalog(json!([new])))?;
    let later = dir.path().join("later.json");
    let renamed = list("renamed", &[(SHOCK, 2)], &[]);
    atomic_json(&later, &catalog(json!([renamed])))?;
    args.history.push(later);
    run(&args)?;
    let row = &read_json(&args.out.join("audit.json"))?["decks"][0];
    assert_eq!(row["same_key"]["id"], "reused");
    assert_eq!(row["exact_main_and_commanders"]["id"], "renamed");
    assert_eq!(row["nearest_nonbasic_copies"]["deck"]["history_index"], 1);
    Ok(())
}

#[test]
fn missing_partial_or_malformed_input_never_publishes_clean_decks() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let valid = catalog(json!([list("a", &[(BOLT, 1)], &[])]));
    let mut args = args(dir.path(), &valid, &valid)?;
    let bad = dir.path().join("bad.json");
    args.history.push(bad.clone());
    assert!(run(&args).is_err());
    fs::write(
        dir.path().join("skipped"),
        "1 Lightning Bolt\nbad card row\n",
    )?;
    fs::write(
        dir.path().join("changed"),
        "[deck:Test]\n1 Lightning Bolt\n",
    )?;
    for data in [
        json!({}),
        json!({"decks":[]}),
        catalog(json!([])),
        json!({"existing_decks":valid["existing_decks"],"manifest_rejected":[{}]}),
        json!({"decks":[{"key":"x","cards":[BOLT,null]}]}),
        json!({"decks":[{"key":"x","cards":[]}]}),
        json!({"decks":[{"key":"x","cards":[BOLT]}],"accepted_deck_count":2}),
        json!({"decks":[{"key":"x","cards":[BOLT]}],"accepted_deck_keys":["y"]}),
        json!({"decks":[{"id":"x","format":"constructed","split":"train","path":"missing"}]}),
        json!({"decks":[{"id":"x","format":"constructed","split":"train","path":"skipped"}]}),
        json!({"decks":[{"id":"x","format":"constructed","split":"train","path":"changed","sha256":"mismatch"}]}),
        catalog(json!([list("x", &[(BOLT, 0)], &[])])),
        catalog(json!([list("x", &[(CardIndex::new(u32::MAX), 1)], &[])])),
        catalog(
            json!([{"id":"x","main":{"1":1},"split":"train","commanders":[],"format":"commander"}]),
        ),
    ] {
        atomic_json(&bad, &data)?;
        assert!(run(&args).is_err(), "accepted {data}");
    }
    args.history.pop();
    let duplicated = &valid["existing_decks"][0];
    atomic_json(&args.candidates, &catalog(json!([duplicated, duplicated])))?;
    assert!(run(&args).is_err());
    atomic_json(&args.candidates, &valid)?;
    args.split = Some("missing".into());
    assert!(run(&args).is_err());
    args.split = None;
    for near in [0.0, 1.1, f64::NAN] {
        args.near = near;
        assert!(run(&args).is_err());
    }
    assert!(!args.out.exists());
    Ok(())
}
