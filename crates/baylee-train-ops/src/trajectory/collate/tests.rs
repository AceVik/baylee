// Test tables count rows in floats; lanes are built as the requests hold them.
#![allow(clippy::cast_precision_loss, clippy::unnecessary_wraps)]
use super::*;
use crate::trajectory::packing;
use flate2::{Compression, write::ZlibEncoder};
use serde_json::json;
use std::collections::BTreeMap;

const UNKNOWN: u32 = u32::MAX;
const DSL: usize = 4;

/// A dataset directory: cards 10 and 20, then the unknown card, with distinct
/// front and back rows, and three token rows.
fn tables(root: &Path) -> Result<()> {
    std::fs::write(
        root.join("meta.json"),
        serde_json::to_vec(&json!({"cards": [10, 20, UNKNOWN]}))?,
    )?;
    let rows = |base: f32, count: usize| -> Vec<u8> {
        (0..count * DSL)
            .flat_map(|i| (base + i as f32).to_le_bytes())
            .collect()
    };
    std::fs::write(root.join("card_dsl.bin"), rows(100.0, 3))?;
    std::fs::write(root.join("card_dsl_back.bin"), rows(200.0, 3))?;
    std::fs::write(root.join("token_dsl.bin"), rows(300.0, 3))?;
    Ok(())
}

fn config(segment0: Vec<[u64; 2]>, mixture: bool) -> Config {
    Config {
        unroll: 3,
        mixture,
        max_entities: 1024,
        max_edges: 8192,
        max_cands: 65535,
        max_pairs: 65535,
        recurrent_slots: 9,
        entity_width: 2,
        cand_width: 2,
        dsl_width: DSL,
        unknown_card: UNKNOWN,
        segment0,
        parts: Vec::new(),
        compact: false,
    }
}

/// A decision frame: two entities (card 10 front, card 20 back face), the
/// given menu and pairs.
fn step(head: u32, cands: usize, rule_columns: usize) -> Value {
    let refs: Vec<Value> = (0..rule_columns)
        .map(|_| json!({"key": "a", "role": 1}))
        .collect();
    json!({"game_id": 1, "seat": 0, "step_cursor": 0, "head": head, "is_decision": true, "is_terminal": false,
        "outcome": 1.0,
        "provenance": {"source": "Net", "has_logprob": true, "thinking_steps": 2, "temperature": 0.7,
                       "behavior_logprob": -0.5},
        "state": {"entity_feat": [[1.0, 2.0], [3.0, 4.0]], "entity_card_ids": [10, 20], "entity_face_ids": [0, 1],
                  "entity_token_ids": [0, 0], "entity_rule_refs": [refs.clone(), refs],
                  "seat_feat": vec![vec![0.5, 0.25]; 8], "global_feat": [0.125], "edges": [[9, 10, 1], [0, 40, 2], [10, 9, 3]]},
        "cand_feat": vec![vec![5.0, 6.0]; cands], "cand_entity_idx": vec![1; cands],
        "cand_rel_seat_idx": vec![-1; cands], "cand_rule_refs": vec![Vec::<Value>::new(); cands],
        "pairs": [], "target": {"single_idx": 0, "scalar_norm": 0.0}})
}

struct Store {
    _dir: tempfile::TempDir,
    root: PathBuf,
    frames: Vec<u8>,
}

impl Store {
    fn new() -> Result<Self> {
        let dir = tempfile::tempdir()?;
        let root = dir.path().to_path_buf();
        tables(&root)?;
        Ok(Self {
            _dir: dir,
            root,
            frames: Vec::new(),
        })
    }

    /// Append a frame packed from `step`, after `edit` of its bytes.
    fn add(&mut self, step: &Value, edit: impl FnOnce(&mut Vec<u8>)) -> Result<[u64; 2]> {
        let mut raw = packing::pack_step(step, &BTreeMap::from([("a".into(), 3)]))?;
        edit(&mut raw);
        self.add_raw(&raw)
    }

    fn add_raw(&mut self, raw: &[u8]) -> Result<[u64; 2]> {
        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::fast());
        encoder.write_all(raw)?;
        let blob = encoder.finish()?;
        let at = [self.frames.len() as u64, blob.len() as u64];
        self.frames.extend(blob);
        Ok(at)
    }

    fn collate(&self, config: Config, lanes: Vec<Option<Lane>>) -> Result<Batch> {
        let path = self.root.join("frames.bin");
        std::fs::write(&path, &self.frames)?;
        let tables = Tables::load(&self.root, config.dsl_width)?;
        let collator = Collator::over(vec![(File::open(&path)?, tables)], config, 2)?;
        let out = self
            .root
            .join(format!("batch-{}.bin", uuid::Uuid::now_v7()));
        let descriptor = collator.collate(&Request { batch: 0, lanes }, &out)?;
        Ok(Batch {
            bytes: std::fs::read(&out)?,
            descriptor,
        })
    }
}

fn lane(index: i64, new: bool, frames: Vec<[u64; 2]>) -> Option<Lane> {
    Some(Lane {
        part: 0,
        index,
        new,
        frames,
    })
}

struct Batch {
    bytes: Vec<u8>,
    descriptor: Value,
}

impl Batch {
    fn array(&self, name: &str) -> (Vec<usize>, &[u8], String) {
        let array = self.descriptor["arrays"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["name"] == name)
            .unwrap_or_else(|| panic!("no array {name}"));
        let shape: Vec<usize> = serde_json::from_value(array["shape"].clone()).unwrap();
        let dtype = array["dtype"].as_str().unwrap().to_owned();
        let width = match dtype.as_str() {
            "float32" => 4,
            "int64" => 8,
            _ => 1,
        };
        let offset = usize::try_from(array["offset"].as_u64().unwrap()).unwrap();
        let size = shape.iter().product::<usize>() * width;
        (shape, &self.bytes[offset..offset + size], dtype)
    }
    fn ints(&self, name: &str) -> (Vec<usize>, Vec<i64>) {
        let (shape, bytes, dtype) = self.array(name);
        assert_eq!(dtype, "int64", "{name}");
        (
            shape,
            bytes
                .chunks(8)
                .map(|c| i64::from_le_bytes(c.try_into().unwrap()))
                .collect(),
        )
    }
    fn floats(&self, name: &str) -> (Vec<usize>, Vec<f32>) {
        let (shape, bytes, dtype) = self.array(name);
        assert_eq!(dtype, "float32", "{name}");
        (
            shape,
            bytes
                .chunks(4)
                .map(|c| f32::from_le_bytes(c.try_into().unwrap()))
                .collect(),
        )
    }
    fn flags(&self, name: &str) -> (Vec<usize>, Vec<u8>) {
        let (shape, bytes, dtype) = self.array(name);
        assert_eq!(dtype, "bool", "{name}");
        (shape, bytes.to_vec())
    }
}

#[test]
fn a_short_segment_and_an_exhausted_lane_pad_like_the_python_path() -> Result<()> {
    let mut store = Store::new()?;
    // Segment 0 has three rule columns; the batch's own frames one.
    let first = store.add(&step(0, 2, 3), |_| {})?;
    let a = store.add(&step(0, 2, 1), |_| {})?;
    let b = store.add(&step(0, 1, 1), |_| {})?;
    let batch = store.collate(
        config(vec![first], false),
        vec![lane(4, true, vec![a, b]), None],
    )?;
    assert_eq!(batch.flags("step_valid").1, [1, 1, 0, 0, 0, 0]);
    assert_eq!(batch.flags("is_new_traj").1, [1, 1]);
    assert_eq!(batch.ints("segment_index").1, [4, -1]);
    // The exhausted lane widens the rule columns to segment 0's three.
    assert_eq!(batch.ints("entity_rules").0, [2, 3, 2, 3, 2]);
    assert_eq!(batch.ints("cand_rules").0, [2, 3, 2, 1, 2]);
    // The tail frame and the exhausted lane hold only their first candidate and pair slot.
    assert_eq!(
        batch.flags("cand_mask").1,
        [1, 1, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0]
    );
    assert_eq!(batch.flags("pair_mask").1, [1, 1, 1, 1, 1, 1]);
    // Zeros pad the menus: an entity reference past a frame's menu is 0, not -1.
    assert_eq!(
        batch.ints("cand_entity_idx").1,
        [1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0]
    );
    // Edges to tokens outside the slots and entities are dropped.
    assert_eq!(batch.ints("edge_index").1[..4], [9, 10, 10, 9]);
    assert_eq!(batch.ints("edge_type").1[..2], [1, 3]);
    // Without an exhausted lane only the batch's own widths count.
    let alone = store.collate(config(vec![first], false), vec![lane(4, true, vec![a, b])])?;
    assert_eq!(alone.ints("entity_rules").0, [1, 3, 2, 1, 2]);
    Ok(())
}

#[test]
fn an_empty_menu_holds_minus_one_in_its_one_slot() -> Result<()> {
    let mut store = Store::new()?;
    let full = store.add(&step(0, 2, 1), |_| {})?;
    let mut passive = step(0, 0, 1);
    passive["is_decision"] = json!(false);
    let empty = store.add(&passive, |_| {})?;
    let batch = store.collate(
        config(vec![full], false),
        vec![lane(0, true, vec![full, empty])],
    )?;
    assert_eq!(batch.ints("cand_entity_idx").1, [1, 1, -1, 0, 0, 0]);
    assert_eq!(batch.ints("cand_seat_idx").1, [-1, -1, -1, 0, 0, 0]);
    assert_eq!(batch.flags("cand_mask").1, [1, 1, 1, 0, 1, 0]);
    Ok(())
}

#[test]
fn pair_answers_follow_the_pairs_they_keep() -> Result<()> {
    let mut store = Store::new()?;
    let mut blocks = step(2, 1, 1);
    blocks["pairs"] = json!([[0, 1], [5, 0], [1, 0]]);
    blocks["target"]["multi_mask"] = json!([1, 0, 1]);
    blocks["target"]["free_mask"] = json!([0, 1]);
    let at = store.add(&blocks, |_| {})?;
    let batch = store.collate(config(vec![at], false), vec![lane(0, true, vec![at])])?;
    assert_eq!(batch.ints("pair_index").1[..4], [0, 1, 1, 0]);
    assert_eq!(batch.flags("pair_mask").1[..2], [1, 1]);
    assert_eq!(batch.floats("pair_target_mask").1[..2], [1.0, 1.0]);
    // The third pair has no free entry recorded: it is free.
    assert_eq!(batch.floats("pair_free_mask").1[..2], [0.0, 1.0]);
    Ok(())
}

#[test]
fn a_subset_without_its_free_mask_frees_every_entry() -> Result<()> {
    let mut store = Store::new()?;
    let mut attack = step(1, 3, 1);
    attack["target"]["multi_mask"] = json!([1, 0, 1]);
    attack["target"]["free_mask"] = json!([1]);
    let at = store.add(&attack, |_| {})?;
    let batch = store.collate(config(vec![at], false), vec![lane(0, true, vec![at])])?;
    assert_eq!(batch.floats("cand_target_mask").1[..3], [1.0, 0.0, 1.0]);
    assert_eq!(batch.floats("cand_free_mask").1[..3], [1.0, 1.0, 1.0]);
    Ok(())
}

#[test]
fn dsl_rows_come_from_faces_tokens_and_entities() -> Result<()> {
    let mut store = Store::new()?;
    let mut frame = step(0, 4, 1);
    frame["state"]["entity_card_ids"] = json!([20, UNKNOWN]);
    frame["state"]["entity_face_ids"] = json!([1, 0]);
    frame["state"]["entity_token_ids"] = json!([0, 2]);
    frame["cand_entity_idx"] = json!([1, -1, 0, 0]);
    frame["cand_card_id"] = json!([10, 10, 20, UNKNOWN]);
    frame["cand_face_id"] = json!([255, 255, 1, 0]);
    let at = store.add(&frame, |_| {})?;
    let batch = store.collate(config(vec![at], false), vec![lane(0, true, vec![at])])?;
    let row = |table: f32, row: usize| -> Vec<f32> {
        (0..DSL).map(|i| table + (row * DSL + i) as f32).collect()
    };
    let entity = batch.floats("entity_dsl").1;
    // Card 20's back face; the unknown card's token 2.
    assert_eq!(entity[..DSL], row(200.0, 1)[..]);
    assert_eq!(entity[DSL..2 * DSL], row(300.0, 2)[..]);
    let cand = batch.floats("cand_dsl").1;
    // The entity's own row; card 10's front; a named back face; a named unknown card: zeros.
    assert_eq!(cand[..DSL], row(300.0, 2)[..]);
    assert_eq!(cand[DSL..2 * DSL], row(100.0, 0)[..]);
    assert_eq!(cand[2 * DSL..3 * DSL], row(200.0, 1)[..]);
    assert_eq!(cand[3 * DSL..4 * DSL], [0.0; DSL]);
    Ok(())
}

#[test]
fn an_explored_decision_carries_its_mixture_where_the_dataset_declares_it() -> Result<()> {
    let mut store = Store::new()?;
    let mixture = (-0.25f32).to_bits();
    let explored = store.add(&step(0, 2, 1), |raw| {
        let flags = word(raw, 24) | MIXTURE_FLAG;
        raw[24..28].copy_from_slice(&flags.to_le_bytes());
        raw[40..44].copy_from_slice(&mixture.to_le_bytes());
    })?;
    let plain = store.add(&step(0, 2, 1), |_| {})?;
    let batch = store.collate(
        config(vec![plain], true),
        vec![lane(0, true, vec![explored, plain])],
    )?;
    assert_eq!(
        batch.floats("behavior_mixture_logprob").1,
        [-0.25, -0.5, 0.0]
    );
    assert_eq!(batch.flags("has_behavior_mixture").1, [1, 0, 0]);
    let undeclared = store.collate(config(vec![plain], false), vec![lane(0, true, vec![plain])])?;
    assert!(
        undeclared.descriptor["arrays"]
            .as_array()
            .unwrap()
            .iter()
            .all(|a| a["name"] != "has_behavior_mixture")
    );
    let error = store
        .collate(
            config(vec![plain], false),
            vec![lane(0, true, vec![explored])],
        )
        .err()
        .unwrap();
    assert!(format!("{error:#}").contains("declares none"), "{error:#}");
    Ok(())
}

#[test]
fn frames_the_python_path_refuses_are_refused() -> Result<()> {
    let mut store = Store::new()?;
    let plain = store.add(&step(0, 2, 1), |_| {})?;
    let mut outside = step(0, 2, 1);
    outside["target"]["single_idx"] = json!(2);
    let cases = [
        (
            store.add(&outside, |_| {})?,
            "outside the represented candidate set",
        ),
        (
            store.add(&step(0, 2, 1), |raw| {
                raw[40..44].copy_from_slice(&1u32.to_le_bytes());
            })?,
            "without the mixture flag",
        ),
        (
            store.add(&step(0, 2, 1), |raw| {
                raw.extend(b"BSA1\x01\0\0\0\0\0\0\0\0\0\0\0");
            })?,
            "search-advantage twins",
        ),
        (store.add_raw(br#"{"state": {}}"#)?, "BST4 frames only"),
        (
            {
                let mut stranger = step(0, 2, 1);
                stranger["state"]["entity_card_ids"] = json!([10, 99]);
                store.add(&stranger, |_| {})?
            },
            "not in the dataset's card list",
        ),
    ];
    for (at, message) in cases {
        let error = store
            .collate(config(vec![plain], false), vec![lane(0, true, vec![at])])
            .err()
            .unwrap_or_else(|| panic!("accepted a frame that should fail with {message}"));
        assert!(format!("{error:#}").contains(message), "{error:#}");
    }
    Ok(())
}

#[test]
fn every_chunk_of_lanes_gets_its_slab_of_every_array() -> Result<()> {
    // Five lanes in chunks of two; the second array is empty (no rule columns), the last holds
    // rows: one, two, none, three and one entity a lane.
    let array = |field, offset, unit, axis| Array {
        field,
        shape: Vec::new(),
        offset,
        unit,
        axis,
    };
    let layout = Layout {
        arrays: vec![
            array(Field::EntityFeat, 0, 3, None),
            array(Field::EntityRules, 64, 0, None),
            array(Field::EntityMask, 64, 2, None),
            array(Field::EntityDsl, 128, 1, Some(Axis::Entity)),
        ],
        bytes: 135,
    };
    let mut bytes = vec![0u8; 135];
    let rows = [[1, 9], [2, 9], [0, 9], [3, 9], [1, 9]];
    let slabs = lane_slabs(&mut bytes, &layout, &rows, 2)?;
    let lengths: Vec<Vec<usize>> = slabs
        .iter()
        .map(|part| part.iter().map(|s| s.len()).collect())
        .collect();
    assert_eq!(lengths, [[6, 0, 4, 3], [6, 0, 4, 3], [3, 0, 2, 1]]);
    for (part, slabs) in slabs.into_iter().enumerate() {
        for slab in slabs {
            slab.fill(part as u8 + 1);
        }
    }
    let mut expected = vec![0u8; 135];
    expected[..15].copy_from_slice(&[1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 3, 3, 3]);
    expected[64..74].copy_from_slice(&[1, 1, 1, 1, 2, 2, 2, 2, 3, 3]);
    expected[128..].copy_from_slice(&[1, 1, 1, 2, 2, 2, 3]);
    assert_eq!(bytes, expected);
    Ok(())
}

/// The padded array `name` of a compact batch: its rows written to each
/// frame's first slots, as the trainer pads them on the device.
fn padded(compact: &Batch, dense: &Batch, name: &str, counts: &str) -> Vec<u8> {
    let (shape, rows, _) = compact.array(name);
    let (full, expected, _) = dense.array(name);
    let (_, counts) = compact.ints(counts);
    assert_eq!(shape[1..], full[3..], "{name}");
    let slots = full[2];
    let width = expected.len() / (full[0] * full[1] * slots);
    let mut out = vec![0u8; expected.len()];
    let mut at = 0;
    for (frame, &count) in counts.iter().enumerate() {
        let count = usize::try_from(count).unwrap();
        out[frame * slots * width..(frame * slots + count) * width]
            .copy_from_slice(&rows[at..at + count * width]);
        at += count * width;
    }
    assert_eq!(at, rows.len(), "{name}");
    out
}

#[test]
fn a_compact_batch_holds_the_rows_of_the_padded_one() -> Result<()> {
    let mut store = Store::new()?;
    let first = store.add(&step(0, 2, 3), |_| {})?;
    let a = store.add(&step(0, 5, 2), |_| {})?;
    let b = store.add(&step(0, 1, 1), |_| {})?;
    let mut empty = step(0, 0, 0);
    empty["is_decision"] = json!(false);
    let c = store.add(&empty, |_| {})?;
    let d = store.add(&step(1, 3, 1), |_| {})?;
    let lanes = || {
        vec![
            lane(4, true, vec![a, b]),
            None,
            lane(7, false, vec![c, d, a]),
            lane(9, true, vec![d]),
        ]
    };
    let dense = store.collate(config(vec![first], false), lanes())?;
    let mut settings = config(vec![first], false);
    settings.compact = true;
    let compact = store.collate(settings, lanes())?;
    assert_eq!(
        compact.ints("entity_count").1,
        [2, 2, 0, 0, 0, 0, 2, 2, 2, 2, 0, 0]
    );
    assert_eq!(
        compact.ints("cand_count").1,
        [5, 1, 0, 0, 0, 0, 0, 3, 5, 3, 0, 0]
    );
    assert_eq!(compact.floats("cand_dsl").0, [17, DSL]);
    assert_eq!(compact.ints("entity_rules").0, [12, 3, 2]);
    assert_eq!(compact.floats("entity_feat").0, [12, 2]);
    for (name, counts) in [
        ("entity_feat", "entity_count"),
        ("entity_dsl", "entity_count"),
        ("entity_rules", "entity_count"),
        ("cand_feat", "cand_count"),
        ("cand_dsl", "cand_count"),
        ("cand_rules", "cand_count"),
    ] {
        assert_eq!(
            padded(&compact, &dense, name, counts),
            dense.array(name).1,
            "{name}"
        );
    }
    // Every other array is the padded batch's.
    for array in dense.descriptor["arrays"].as_array().unwrap() {
        let name = array["name"].as_str().unwrap();
        if !name.ends_with("_feat") && !name.ends_with("_dsl") && !name.ends_with("_rules")
            || name == "seat_feat"
            || name == "global_feat"
        {
            assert_eq!(compact.array(name), dense.array(name), "{name}");
        }
    }
    assert!(compact.bytes.len() < dense.bytes.len());
    Ok(())
}

#[test]
fn lanes_read_the_frames_and_tables_of_their_own_dataset() -> Result<()> {
    let (mut one, mut two) = (Store::new()?, Store::new()?);
    // The second dataset lists the cards in another order.
    std::fs::write(
        two.root.join("meta.json"),
        serde_json::to_vec(&json!({"cards": [20, 10, UNKNOWN]}))?,
    )?;
    let first = one.add(&step(0, 2, 3), |_| {})?;
    let a = one.add(&step(0, 2, 1), |_| {})?;
    let b = two.add(&step(0, 1, 1), |_| {})?;
    let parts = [&one, &two]
        .into_iter()
        .map(|store| {
            let path = store.root.join("frames.bin");
            std::fs::write(&path, &store.frames)?;
            Ok(Part {
                data_dir: store.root.clone(),
                frames: path,
                source: None,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let mut settings = config(vec![first], false);
    settings.parts = parts;
    let collator = Collator::new(settings, 2)?;
    let out = one.root.join("batch.bin");
    let lanes = vec![
        lane(4, true, vec![a]),
        Some(Lane {
            part: 1,
            index: 0,
            new: true,
            frames: vec![b],
        }),
        None,
    ];
    let descriptor = collator.collate(&Request { batch: 0, lanes }, &out)?;
    let batch = Batch {
        bytes: std::fs::read(&out)?,
        descriptor,
    };
    assert_eq!(batch.ints("segment_index").1, [4, 0, -1]);
    let (shape, rows) = batch.floats("entity_dsl");
    assert_eq!(shape, [3, 3, 2, DSL]);
    // Entity 0 is card 10 by its front face: row 0 of the first dataset's table, row 1 of the second's.
    assert_eq!(rows[..DSL], [100.0, 101.0, 102.0, 103.0]);
    assert_eq!(
        rows[3 * 2 * DSL..3 * 2 * DSL + DSL],
        [104.0, 105.0, 106.0, 107.0]
    );
    // A lane of a dataset the service does not have is refused.
    let unknown = vec![Some(Lane {
        part: 2,
        index: 0,
        new: true,
        frames: vec![a],
    })];
    let error = collator
        .collate(
            &Request {
                batch: 1,
                lanes: unknown,
            },
            &one.root.join("none.bin"),
        )
        .expect_err("a lane of an unknown dataset");
    assert!(
        format!("{error:#}").contains("names dataset 2"),
        "{error:#}"
    );
    Ok(())
}

#[test]
fn a_replay_of_a_recording_collates_the_same_batches() -> Result<()> {
    let mut store = Store::new()?;
    let a = store.add(&step(0, 2, 1), |_| {})?;
    let path = store.root.join("frames.bin");
    std::fs::write(&path, &store.frames)?;
    let mut settings = config(vec![a], false);
    settings.parts = vec![Part {
        data_dir: store.root.clone(),
        frames: PathBuf::from("/nonexistent/descriptor"),
        source: Some(path.clone()),
    }];
    let record = store.root.join("requests.jsonl");
    let request = json!({"batch": 3, "lanes": [{"index": 0, "new": true, "frames": [a]}, null]});
    // The recording names the frame file itself, so a replay opens it.
    let mut named = settings.clone();
    named.parts[0].frames = path;
    let input = format!("{}\n{request}\n", serde_json::to_string(&named)?);
    let mut answers = Vec::new();
    serve(
        &store.root,
        &Options {
            threads: 1,
            discard: false,
            record: Some(&record),
        },
        input.as_bytes(),
        &mut answers,
    )?;
    let descriptor: Value = serde_json::from_slice(&answers)?;
    assert_eq!(descriptor["frames"], 1);
    // The service ended with its batch unread: it took the file with it.
    assert!(!store.root.join("batch-00000003.bin").exists());
    let recorded = std::fs::read_to_string(&record)?;
    let mut totals = Vec::new();
    serve(
        &store.root,
        &Options {
            threads: 1,
            discard: true,
            record: None,
        },
        recorded.as_bytes(),
        &mut totals,
    )?;
    let totals: Value = serde_json::from_slice(&totals)?;
    assert_eq!(
        (totals["batches"].as_u64(), totals["frames"].as_u64()),
        (Some(1), Some(1))
    );
    assert!(!store.root.join("batch-00000003.bin").exists());
    // A recording of a service started on a descriptor names the frame file.
    let mut sourced = settings;
    sourced.parts[0].frames = named.parts[0].frames.clone();
    let again = store.root.join("again.jsonl");
    serve(
        &store.root,
        &Options {
            threads: 1,
            discard: true,
            record: Some(&again),
        },
        format!("{}\n", serde_json::to_string(&sourced)?).as_bytes(),
        &mut Vec::new(),
    )?;
    let line: Config =
        serde_json::from_str(std::fs::read_to_string(&again)?.lines().next().unwrap())?;
    assert_eq!(line.parts[0].frames, named.parts[0].frames);
    assert!(line.parts[0].source.is_none());
    Ok(())
}

#[test]
fn a_refused_batch_is_answered_with_its_error_and_the_service_goes_on() -> Result<()> {
    let mut store = Store::new()?;
    let good = store.add(&step(0, 2, 1), |_| {})?;
    let mut outside = step(0, 2, 1);
    outside["target"]["single_idx"] = json!(2);
    let bad = store.add(&outside, |_| {})?;
    let path = store.root.join("frames.bin");
    std::fs::write(&path, &store.frames)?;
    let mut settings = config(vec![good], false);
    settings.parts = vec![Part {
        data_dir: store.root.clone(),
        frames: path,
        source: None,
    }];
    let request = |batch: u64, at: [u64; 2]| json!({"batch": batch, "lanes": [{"index": 0, "new": true, "frames": [at]}]});
    let input = format!(
        "{}\n{}\n{}\n{}\n",
        serde_json::to_string(&settings)?,
        request(0, good),
        request(1, bad),
        request(2, good)
    );
    let mut answers = Vec::new();
    serve(
        &store.root,
        &Options {
            threads: 2,
            discard: false,
            record: None,
        },
        input.as_bytes(),
        &mut answers,
    )?;
    let lines: Vec<Value> = std::str::from_utf8(&answers)?
        .lines()
        .map(serde_json::from_str)
        .collect::<Result<_, _>>()?;
    assert_eq!(lines.len(), 3);
    assert_eq!(
        (lines[0]["batch"].as_u64(), lines[0]["frames"].as_u64()),
        (Some(0), Some(1))
    );
    assert_eq!(lines[1]["batch"], 1);
    let error = lines[1]["error"].as_str().unwrap_or_default();
    assert!(
        error.contains("outside the represented candidate set"),
        "{error}"
    );
    assert!(!store.root.join("batch-00000001.bin").exists());
    assert_eq!(
        (lines[2]["batch"].as_u64(), lines[2]["frames"].as_u64()),
        (Some(2), Some(1))
    );
    // A replay of the same requests stops at the refused one.
    let replay = serve(
        &store.root,
        &Options {
            threads: 1,
            discard: true,
            record: None,
        },
        input.as_bytes(),
        &mut Vec::new(),
    );
    assert!(
        format!(
            "{:#}",
            replay.err().context("a replay served a refused batch")?
        )
        .contains("batch 1")
    );
    Ok(())
}
