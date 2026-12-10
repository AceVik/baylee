use super::*;
use crate::files;
use crate::search_advantage::{
    AFTERSTATE_FRAMES_SPLIT, AFTERSTATE_SHARDS_KEY, MENUS_SHARDS_KEY, MENUS_SPLIT,
};
use anyhow::Result;
use flate2::{
    Compression,
    read::ZlibDecoder,
    write::{GzEncoder, ZlibEncoder},
};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs::File,
    io::{Read, Write},
};
fn frame() -> Value {
    json!({"game_id":7,"seat":1,"step_cursor":0,"turn":2,"head":1,"pending_kind":3,"is_decision":true,"is_terminal":false,"loss_weight":0.75,"outcome":0.5,
    "provenance":{"source":"External","has_logprob":true,"thinking_steps":2,"temperature":0.7,"behavior_logprob":-1.0},
    "state":{"entity_feat":[[0.25,-0.5]],"entity_card_ids":[17],"entity_face_ids":[1],"entity_token_ids":[256],"entity_rule_refs":[[{"key":"public","role":7}]],"seat_feat":vec![vec![1.0,0.0];8],"global_feat":[0.25,0.5],"edges":[[0,0,2]]},
    "cand_feat":[[1.0,2.0],[3.0,4.0]],"cand_entity_idx":[0,-1],"cand_rel_seat_idx":[-1,1],"cand_card_id":[17,18],"cand_face_id":[0,255],"cand_rule_refs":[[],[{"key":"public","role":1}]],"pairs":[[0,1]],"target":{"single_idx":1,"scalar_norm":0.25,"multi_mask":[1,0],"free_mask":[1,1]}})
}
#[test]
fn encoder9_metadata_cannot_relabel_legacy_tensor_rows() -> Result<()> {
    let directory = tempfile::tempdir()?;
    let root = directory.path();
    std::fs::create_dir(root.join("train"))?;
    let meta = json!({"encoder_version":9,"global_feat_width":82,"train_shards":["e9.gz"],"val_shards":[]});
    for width in [80, 82] {
        let mut step = frame();
        step["state"]["global_feat"] = json!(vec![0.0; width]);
        let packed = packing::pack_step(&step, &BTreeMap::from([("public".into(), 11)]))?;
        assert_eq!(packing::metadata(&packed)?["global_feat_width"], width);
        let mut stream = GzEncoder::new(
            File::create(root.join("train/e9.gz"))?,
            Compression::default(),
        );
        serde_json::to_writer(&mut stream, &step)?;
        stream.write_all(b"\n")?;
        stream.finish()?;
        assert_eq!(
            contracts::validate_encoder_rows(root, &meta).is_ok(),
            width == 82
        );
    }
    let mut missing = meta.clone();
    missing.as_object_mut().unwrap().remove("global_feat_width");
    assert!(contracts::validate_encoder_rows(root, &missing).is_err());
    let legacy = json!({"encoder_version":8,"train_shards":["e9.gz"]});
    assert!(contracts::validate_encoder_rows(root, &legacy).is_err());
    files::atomic_json(&root.join("meta.json"), &meta)?;
    files::atomic_json(
        &root.join("card_structure.json"),
        &json!({"roots":{"public":11}}),
    )?;
    let receipt = cache::build(root, "train", &["e9.gz".into()])?;
    let data = std::fs::read(receipt.data_path)?;
    let mut binary = b"BS4S\x01\x00\x00\x00".to_vec();
    binary.extend_from_slice(&data);
    binary.extend_from_slice(&std::fs::read(receipt.index_path)?);
    binary.extend_from_slice(&(8 + data.len() as u64).to_le_bytes());
    binary.extend_from_slice(&1u64.to_le_bytes());
    binary.extend_from_slice(b"BS4S_END");
    std::fs::write(root.join("train/e9.bst4"), binary)?;
    let mut packed_meta = meta.clone();
    packed_meta["train_shards"] = json!(["e9.bst4"]);
    contracts::validate_encoder_rows(root, &packed_meta)?;
    packed_meta["encoder_version"] = json!(8);
    packed_meta
        .as_object_mut()
        .unwrap()
        .remove("global_feat_width");
    assert!(contracts::validate_encoder_rows(root, &packed_meta).is_err());
    Ok(())
}
#[test]
fn bst4_layout_and_admission_metadata_match_the_fixed_python_abi() -> Result<()> {
    let raw = packing::pack_step(&frame(), &BTreeMap::from([("public".into(), 11)]))?;
    assert_eq!(raw.len(), 299);
    assert_eq!(&raw[..8], b"BST4\x01\x00\x00\x00");
    assert_eq!(&raw[136..144], &[0, 0, 128, 62, 0, 0, 0, 191]);
    assert_eq!(&raw[144..151], &[17, 0, 0, 0, 1, 0, 1]);
    let meta = packing::metadata(&raw)?;
    assert_eq!(meta["game_id"], 7);
    assert_eq!(meta["seat"], 1);
    assert_eq!(meta["provenance"]["source"], "External");
    assert_eq!(meta["provenance"]["has_logprob"], true);
    assert_eq!(meta["target"]["multi_mask"], json!([1, 0]));
    assert_eq!(meta["target"]["free_mask"], json!([1, 1]));
    assert_eq!(meta["cand_feat"].as_array().unwrap().len(), 2);
    for broken in [&raw[..135], &raw[..298]] {
        assert!(packing::metadata(broken).is_err());
    }
    // A distillation dataset's frame: the payload, then exactly one block.
    // Its masks are the payload's; any other trailing bytes are refused.
    let mut distilled = raw.clone();
    distilled.extend_from_slice(&crate::tactician_labels::distill_block(2, 1 << 8));
    assert_eq!(packing::metadata(&distilled)?, meta);
    // A search-advantage twin: the payload, then exactly one BSA1 block that
    // names the frame's own cursor. It is a frame of its own split only, and
    // no other frame is one of that split.
    let cursor = u32::try_from(meta["step_cursor"].as_u64().unwrap())?;
    let mut twin = raw.clone();
    twin.extend_from_slice(&crate::search_advantage::twin_block(cursor));
    assert_eq!(packing::twin_metadata(&twin)?, meta);
    assert!(packing::metadata(&twin).is_err());
    for plain in [&raw, &distilled] {
        assert!(packing::twin_metadata(plain).is_err());
    }
    let mut two = twin.clone();
    two.extend_from_slice(&crate::search_advantage::twin_block(cursor));
    let mut other = raw.clone();
    other.extend_from_slice(&crate::search_advantage::twin_block(cursor + 1));
    for wrong in [&two, &other] {
        assert!(packing::twin_metadata(wrong).is_err());
        assert!(packing::metadata(wrong).is_err());
    }
    for trailing in [
        &b"BDX1"[..],
        &[0; 16][..],
        &b"BDX2\x02\0\0\0\0\x01\0\0\0\0\0\0"[..],
        &b"BSA1\x02\0\0\0\x29\0\0\0\0\0\0\0"[..],
        &b"BSA1\x01\0\0\0\x29\0\0\0\0\0\0\x01"[..],
    ] {
        let mut wrong = raw.clone();
        wrong.extend_from_slice(trailing);
        assert!(packing::metadata(&wrong).is_err());
        assert!(packing::twin_metadata(&wrong).is_err());
    }
    let mut invalid = raw;
    invalid[88..92].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(packing::metadata(&invalid).is_err());
    Ok(())
}
#[test]
fn empty_cache_is_atomic_reusable_and_has_the_archived_metadata_fingerprint() -> Result<()> {
    let directory = tempfile::tempdir()?;
    std::fs::write(directory.path().join("meta.json"), b"{}")?;
    let a = cache::build(directory.path(), "train", &[])?;
    assert_eq!(
        a.fingerprint,
        "44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a"
    );
    assert_eq!(a.records, 0);
    assert_ne!(a.data_path, a.index_path);
    let before = a.data_path.metadata()?.modified()?;
    let b = cache::build(directory.path(), "train", &[])?;
    assert_eq!(a.fingerprint, b.fingerprint);
    assert_eq!(before, b.data_path.metadata()?.modified()?);
    Ok(())
}
#[test]
fn gzip_and_binary_shards_share_one_native_reader_and_cache_abi() -> Result<()> {
    let directory = tempfile::tempdir()?;
    let root = directory.path();
    std::fs::create_dir(root.join("train"))?;
    std::fs::write(root.join("meta.json"), b"{}")?;
    files::atomic_json(
        &root.join("card_structure.json"),
        &json!({"roots":{"public":11}}),
    )?;
    let step = frame();
    let roots = BTreeMap::from([("public".into(), 11)]);
    let packed = packing::pack_step(&step, &roots)?;
    let mut gz = GzEncoder::new(
        File::create(root.join("train/a.gz"))?,
        Compression::default(),
    );
    serde_json::to_writer(&mut gz, &step)?;
    gz.write_all(b"\n")?;
    gz.finish()?;
    let mut seen = Vec::new();
    assert_eq!(
        read_shard(&root.join("train/a.gz"), |v| {
            seen.push(v);
            Ok(())
        })?,
        1
    );
    assert_eq!(seen, [step]);
    let mut compressed = ZlibEncoder::new(Vec::new(), Compression::fast());
    compressed.write_all(&packed)?;
    let compressed = compressed.finish()?;
    let mut binary = b"BS4S\x01\x00\x00\x00".to_vec();
    binary.extend_from_slice(&compressed);
    let mut index = Vec::new();
    index.extend_from_slice(&7u32.to_le_bytes());
    index.extend_from_slice(&1u32.to_le_bytes());
    index.extend_from_slice(&0u64.to_le_bytes());
    index.extend_from_slice(&0u64.to_le_bytes());
    index.extend_from_slice(&u32::try_from(compressed.len())?.to_le_bytes());
    index.extend_from_slice(&1u32.to_le_bytes());
    binary.extend_from_slice(&index);
    binary.extend_from_slice(&(8 + compressed.len() as u64).to_le_bytes());
    binary.extend_from_slice(&1u64.to_le_bytes());
    binary.extend_from_slice(b"BS4S_END");
    std::fs::write(root.join("train/b.bst4"), &binary)?;
    let mut seen = Vec::new();
    assert_eq!(
        read_shard(&root.join("train/b.bst4"), |v| {
            seen.push(v);
            Ok(())
        })?,
        1
    );
    assert_eq!(seen[0], packing::metadata(&packed)?);
    let receipt = cache::build(root, "train", &["a.gz".into(), "b.bst4".into()])?;
    assert_eq!(receipt.records, 2);
    let idx = std::fs::read(&receipt.index_path)?;
    let data = std::fs::read(&receipt.data_path)?;
    for row in idx.as_chunks::<32>().0 {
        let offset = usize::try_from(u64::from_le_bytes(row[16..24].try_into()?))?;
        let length = u32::from_le_bytes(row[24..28].try_into()?) as usize;
        let mut raw = Vec::new();
        ZlibDecoder::new(&data[offset..offset + length]).read_to_end(&mut raw)?;
        assert_eq!(raw, packed);
    }
    binary[8 + compressed.len()..12 + compressed.len()].copy_from_slice(&999u32.to_le_bytes());
    std::fs::write(root.join("train/b.bst4"), binary)?;
    assert!(read_shard(&root.join("train/b.bst4"), |_| Ok(())).is_err());
    Ok(())
}
#[test]
fn cache_content_seals_rebuild_layout_valid_outcome_action_and_index_tampering() -> Result<()> {
    let directory = tempfile::tempdir()?;
    let root = directory.path();
    std::fs::create_dir(root.join("train"))?;
    std::fs::write(root.join("meta.json"), b"{}")?;
    let roots = BTreeMap::from([("public".to_owned(), 11)]);
    files::atomic_json(&root.join("card_structure.json"), &json!({"roots":roots}))?;
    let source = root.join("train/a.gz");
    let original = frame();
    let mut gzip = GzEncoder::new(File::create(&source)?, Compression::default());
    serde_json::to_writer(&mut gzip, &original)?;
    gzip.write_all(b"\n")?;
    gzip.finish()?;
    let shards = ["a.gz".into()];
    let receipt = cache::build(root, "train", &shards)?;
    let data = std::fs::read(&receipt.data_path)?;
    let index = std::fs::read(&receipt.index_path)?;
    for (key, value) in [
        ("outcome", json!(-0.5)),
        (
            "target",
            json!({"single_idx":0,"scalar_norm":0.75,"multi_mask":[0,1],"free_mask":[1,1]}),
        ),
    ] {
        let mut tampered = original.clone();
        tampered[key] = value;
        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::fast());
        let packed = packing::pack_step(&tampered, &roots)?;
        packing::metadata(&packed)?;
        encoder.write_all(&packed)?;
        let bytes = encoder.finish()?;
        let mut changed_index = index.clone();
        changed_index[24..28].copy_from_slice(&u32::try_from(bytes.len())?.to_le_bytes());
        std::fs::write(&receipt.data_path, bytes)?;
        std::fs::write(&receipt.index_path, changed_index)?;
        let rebuilt = cache::build(root, "train", &shards)?;
        assert_eq!(std::fs::read(rebuilt.data_path)?, data);
        assert_eq!(std::fs::read(rebuilt.index_path)?, index);
    }
    let mut changed_index = index.clone();
    changed_index[..4].copy_from_slice(&99u32.to_le_bytes());
    std::fs::write(&receipt.index_path, changed_index)?;
    cache::build(root, "train", &shards)?;
    assert_eq!(std::fs::read(&receipt.index_path)?, index);
    let marker = receipt.data_path.with_extension("json");
    let mut legacy = files::read_json(&marker)?;
    legacy.as_object_mut().unwrap().remove("data_sha256");
    files::atomic_json(&marker, &legacy)?;
    cache::build(root, "train", &shards)?;
    let sealed = files::read_json(&marker)?;
    assert_eq!(sealed["data_sha256"], files::sha256(&receipt.data_path)?);
    assert_eq!(sealed["index_sha256"], files::sha256(&receipt.index_path)?);
    assert_eq!(
        // Keyed by canonical path; a temporary directory is a symlink on macOS.
        sealed["source_sha256"][source.canonicalize()?.to_str().unwrap()],
        files::sha256(&source)?
    );
    Ok(())
}
#[test]
fn teacher_markers_are_refused_before_ppo_and_incomplete_contracts_never_build() -> Result<()> {
    let root = tempfile::tempdir()?;
    for value in [
        json!({"shadow_bc_version":1}),
        json!({"llm_bc_version":1}),
        json!({"ppo_eligible":false}),
    ] {
        assert!(contracts::reject_policy_gradient(&value).is_err());
    }
    for value in [json!({"shadow_bc_version":1}), json!({"llm_bc_version":1})] {
        files::atomic_json(&root.path().join("meta.json"), &value)?;
        assert!(cache::build(root.path(), "train", &[]).is_err());
        assert!(!root.path().join(".trajectory-cache-v2").exists());
    }
    contracts::reject_policy_gradient(&json!({"policy_provenance_version":2}))?;
    Ok(())
}

/// A BS4S shard holding one frame of [`frame`]'s key, `payload` its bytes.
#[cfg(target_os = "linux")]
#[test]
#[allow(clippy::too_many_lines)] // one pack planned, written and read back, top to bottom
fn a_pack_holds_the_planned_frames_under_the_whole_index_and_fingerprint_of_its_set() -> Result<()>
{
    let directory = tempfile::tempdir()?;
    let root = directory.path().join("set");
    std::fs::create_dir_all(root.join("train"))?;
    std::fs::create_dir_all(root.join("ready"))?;
    std::fs::write(root.join("meta.json"), br#"{"train_shards":["a.gz"]}"#)?;
    std::fs::write(root.join("ready/game-000007.json"), b"{}")?;
    files::atomic_json(
        &root.join("card_structure.json"),
        &json!({"roots":{"public":11}}),
    )?;
    let mut gz = GzEncoder::new(
        File::create(root.join("train/a.gz"))?,
        Compression::default(),
    );
    for cursor in 0..3 {
        let mut step = frame();
        step["step_cursor"] = json!(cursor);
        step["turn"] = json!(cursor + 2);
        serde_json::to_writer(&mut gz, &step)?;
        gz.write_all(b"\n")?;
    }
    gz.finish()?;
    let full = cache::build(&root, "train", &[])?;
    let rows: Vec<u8> = [0u64, 2].iter().flat_map(|row| row.to_le_bytes()).collect();
    std::fs::write(directory.path().join("plan.set.rows"), rows)?;
    std::fs::write(directory.path().join("kept.json"), b"{}")?;
    let plan = directory.path().join("plan.json");
    let write_plan = |fingerprint: &str| {
        files::atomic_json(
            &plan,
            &json!({"kind":"critic5_plan_v1","run":{"steps":1},"cache":[directory.path().join("kept.json")],
                    "sets":[{"name":"set","path":root,"fingerprint":fingerprint,"rows":"plan.set.rows"}]}),
        )
    };
    write_plan("another")?;
    let out = directory.path().join("pack");
    assert!(pack::pack(&plan, &out).is_err());
    assert_eq!(
        std::fs::read_dir(directory.path())?.count(),
        4,
        "a failed pack leaves nothing"
    );
    write_plan(&full.fingerprint)?;
    let manifest = pack::pack(&plan, &out)?;
    assert_eq!(manifest["sets"][0]["kept"], 2);
    assert_eq!(manifest["run"]["steps"], 1);
    assert!(
        pack::pack(&plan, &out).is_err(),
        "a pack is never written over"
    );
    let packed = out.join("sets/set");
    // The set's own small files are the pack's; its shards and their cache are not.
    assert_eq!(
        std::fs::read(packed.join("meta.json"))?,
        std::fs::read(root.join("meta.json"))?
    );
    assert!(
        packed.join("ready/game-000007.json").is_file() && out.join("cache/kept.json").is_file()
    );
    assert!(!packed.join("train").exists() && !packed.join(".trajectory-cache-v2").exists());
    let receipt = cache::build(&packed, "train", &[])?;
    assert!(receipt.packed && !full.packed);
    assert_eq!(
        (receipt.fingerprint.as_str(), receipt.records),
        (full.fingerprint.as_str(), 3)
    );
    let (index, theirs) = (
        std::fs::read(&receipt.index_path)?,
        std::fs::read(&full.index_path)?,
    );
    let (data, frames) = (
        std::fs::read(&receipt.data_path)?,
        std::fs::read(&full.data_path)?,
    );
    for (row, (record, other)) in index
        .as_chunks::<32>()
        .0
        .iter()
        .zip(theirs.as_chunks::<32>().0)
        .enumerate()
    {
        assert_eq!((&record[..16], &record[24..]), (&other[..16], &other[24..]));
        let offset = u64::from_le_bytes(record[16..24].try_into()?);
        if row == 1 {
            assert_eq!(offset, pack::ABSENT);
            continue;
        }
        let (at, from) = (
            usize::try_from(offset)?,
            usize::try_from(u64::from_le_bytes(other[16..24].try_into()?))?,
        );
        let length = u32::from_le_bytes(record[24..28].try_into()?) as usize;
        assert_eq!(data[at..at + length], frames[from..from + length]);
    }
    // Everything small is in one archive, for stores that move many files slowly.
    let mut names = Vec::new();
    for entry in tar::Archive::new(File::open(out.join("small.tar"))?).entries()? {
        names.push(entry?.path()?.to_string_lossy().into_owned());
    }
    names.sort();
    assert_eq!(
        names,
        [
            "cache/kept.json",
            "pack.json",
            "plan.json",
            "sets/set/card_structure.json",
            "sets/set/meta.json",
            "sets/set/pack.json",
            "sets/set/ready/game-000007.json"
        ]
    );
    assert_eq!(pack::verify(&out, true)?["verified"][0]["kept"], 2);
    let mut broken = data.clone();
    broken[3] ^= 1;
    std::fs::write(&receipt.data_path, broken)?;
    assert!(pack::verify(&out, false).is_err());
    std::fs::write(&receipt.data_path, &data[1..])?;
    assert!(
        cache::build(&packed, "train", &[]).is_err(),
        "an unfinished copy does not open"
    );
    Ok(())
}
fn shard(payload: &[u8]) -> Result<Vec<u8>> {
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::fast());
    encoder.write_all(payload)?;
    let blob = encoder.finish()?;
    let mut row = [0_u8; 32];
    row[0..4].copy_from_slice(&7_u32.to_le_bytes());
    row[4..8].copy_from_slice(&1_u32.to_le_bytes());
    row[24..28].copy_from_slice(&u32::try_from(blob.len())?.to_le_bytes());
    row[28..32].copy_from_slice(&1_u32.to_le_bytes());
    let mut out = b"BS4S\x01\x00\x00\x00".to_vec();
    out.extend_from_slice(&blob);
    out.extend_from_slice(&row);
    out.extend_from_slice(&(8 + blob.len() as u64).to_le_bytes());
    out.extend_from_slice(&1_u64.to_le_bytes());
    out.extend_from_slice(b"BS4S_END");
    Ok(out)
}

/// A search-advantage dataset of one frame, its twin and an afterstate frame,
/// each split's frame ending as `plain`, `twin` and `after` say.
fn search_dataset(root: &std::path::Path, plain: bool, twin: bool, after: bool) -> Result<Value> {
    let raw = packing::pack_step(&frame(), &BTreeMap::from([("public".into(), 11)]))?;
    for (split, ends_in_block) in [
        ("train", plain),
        (MENUS_SPLIT, twin),
        (AFTERSTATE_FRAMES_SPLIT, after),
    ] {
        std::fs::create_dir_all(root.join(split))?;
        let mut payload = raw.clone();
        if ends_in_block {
            payload.extend_from_slice(&crate::search_advantage::twin_block(0));
        }
        std::fs::write(root.join(split).join("game.bst4"), shard(&payload)?)?;
    }
    let mut meta = json!({"encoder_version":10,"global_feat_width":80,"val_shards":[]});
    for key in ["train_shards", MENUS_SHARDS_KEY, AFTERSTATE_SHARDS_KEY] {
        meta[key] = json!(["game.bst4"]);
    }
    files::atomic_json(&root.join("meta.json"), &meta)?;
    Ok(meta)
}

#[test]
fn a_twin_is_a_frame_of_its_own_split_and_of_no_other() -> Result<()> {
    for (plain, twin, after, valid) in [
        (false, true, false, true),
        // A twin among the training frames or the afterstates, and a frame
        // of the twins' split that is none.
        (true, true, false, false),
        (false, true, true, false),
        (false, false, false, false),
    ] {
        let directory = tempfile::tempdir()?;
        let meta = search_dataset(directory.path(), plain, twin, after)?;
        assert_eq!(
            contracts::validate_encoder_rows(directory.path(), &meta).is_ok(),
            valid,
            "train {plain}, twins {twin}, afterstates {after}"
        );
    }
    Ok(())
}

#[test]
fn a_build_that_names_no_shard_takes_those_the_metadata_lists() -> Result<()> {
    let directory = tempfile::tempdir()?;
    let root = directory.path();
    let mut meta = search_dataset(root, false, true, false)?;
    for (split, records) in [
        ("train", 1),
        ("val", 0),
        (MENUS_SPLIT, 1),
        (AFTERSTATE_FRAMES_SPLIT, 1),
    ] {
        let receipt = cache::build(root, split, &[])?;
        assert_eq!(receipt.records, records, "{split}");
        let named = cache::build(root, "train", &["game.bst4".into()])?;
        assert_eq!(named.records, 1);
    }
    // A search-advantage split takes only shards the metadata lists, and a
    // dataset without the split has none to build.
    assert!(cache::build(root, MENUS_SPLIT, &["other.bst4".into()]).is_err());
    meta.as_object_mut().unwrap().remove(MENUS_SHARDS_KEY);
    files::atomic_json(&root.join("meta.json"), &meta)?;
    for shards in [vec![], vec!["game.bst4".to_owned()]] {
        let error = cache::build(root, MENUS_SPLIT, &shards).err().unwrap();
        assert!(error.to_string().contains(MENUS_SHARDS_KEY), "{error}");
    }
    assert!(cache::build(root, "test", &[]).is_err());
    Ok(())
}
