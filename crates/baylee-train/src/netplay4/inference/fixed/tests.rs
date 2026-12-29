use super::*;
use crate::netplay4::abi;
use crate::netplay4::inference::stacked_inputs;
use crate::netplay4::migraphx::{LARGE, SHAPE};
use ort::value::TensorElementType;
use std::hint::black_box;
use std::time::Instant;

const D_MODEL: usize = 640;
const SMALL: Extents = Extents {
    entities: 12,
    edges: 5,
    candidates: 7,
    pairs: 3,
    entity_rules: 3,
    candidate_rules: 2,
};
const OVER_SMALL: Extents = Extents {
    entities: SHAPE.entities + 1,
    ..SMALL
};

fn row(used: Extents, k_val: u8) -> StepRow {
    let (entity_width, global_width) = abi::widths(11);
    let cand_width = abi::cand_width(11);
    let floats = |n| {
        (0..n)
            .map(|i| match i % 17 {
                0 => -0.0,
                1 => f32::from_bits(0x7fc0_0001),
                v => f32::from(u8::try_from(v).unwrap()),
            })
            .collect()
    };
    let ids = |n| (0..n).map(|i| i64::try_from(i).unwrap() - 1).collect();
    let mask = |n| (0..n).map(|i| i % 3 != 1).collect();
    StepRow {
        rules_left_out: 0,
        k_val,
        entities: used.entities,
        edges: used.edges,
        candidates: used.candidates,
        pairs: used.pairs,
        entity_width,
        global_width,
        cand_width,
        rule_widths: Some((used.entity_rules, used.candidate_rules)),
        entity_feat: floats(used.entities * entity_width),
        entity_dsl: floats(used.entities * CARD_DSL_WIDTH),
        entity_mask: mask(used.entities),
        seat_feat: floats(MAX_SEATS * SEAT_FEAT_WIDTH),
        global_feat: floats(global_width),
        edge_index: ids(used.edges * 2),
        edge_type: ids(used.edges),
        edge_mask: mask(used.edges),
        cand_feat: floats(used.candidates * cand_width),
        cand_dsl: floats(used.candidates * CARD_DSL_WIDTH),
        cand_entity: ids(used.candidates),
        cand_seat: ids(used.candidates),
        cand_mask: mask(used.candidates),
        pair_index: ids(used.pairs * 2),
        pair_mask: mask(used.pairs),
        entity_rules: ids(used.entities * used.entity_rules * 2),
        cand_rules: ids(used.candidates * used.candidate_rules * 2),
        h_in: floats(RECURRENT_SLOTS * D_MODEL),
    }
}

fn compare(row: &StepRow, shape: Extents) -> anyhow::Result<usize> {
    let shape = Extents::for_call(&[row], Some(shape))?;
    let old = stacked_inputs(&[row], D_MODEL, shape)?;
    let new = inputs(row, D_MODEL, shape)?;
    assert_eq!(new.len(), 19);
    assert_eq!(new.len(), old.len());
    for ((name, value), (expected_name, expected)) in new.iter().zip(&old) {
        assert_eq!(name, expected_name);
        assert_eq!(value.dtype(), expected.dtype(), "{name}");
        let equal = match value.dtype().tensor_type().unwrap() {
            TensorElementType::Float32 => value
                .try_extract_tensor::<f32>()?
                .1
                .iter()
                .copied()
                .map(f32::to_bits)
                .eq(expected
                    .try_extract_tensor::<f32>()?
                    .1
                    .iter()
                    .copied()
                    .map(f32::to_bits)),
            TensorElementType::Int64 => {
                value.try_extract_tensor::<i64>()?.1 == expected.try_extract_tensor::<i64>()?.1
            }
            TensorElementType::Bool => {
                value.try_extract_tensor::<bool>()?.1 == expected.try_extract_tensor::<bool>()?.1
            }
            other => panic!("unexpected {name} element type {other:?}"),
        };
        assert!(equal, "{name}");
    }
    Ok(new
        .iter()
        .filter(|(_, v)| matches!(v, SessionInputValue::View(_)))
        .count())
}

#[test]
fn all_fixed_tensors_match_the_stacked_path_bit_for_bit() -> anyhow::Result<()> {
    let oversize = row(OVER_SMALL, 11);
    assert!(!oversize.fits(SHAPE));
    assert!(oversize.fits(LARGE));
    compare(&oversize, LARGE)?;
    for shape in [SHAPE, LARGE] {
        for depth in [0, 11] {
            assert_eq!(compare(&row(SMALL, depth), shape)?, 3);
            assert_eq!(compare(&row(shape, depth), shape)?, 18);
        }
        let mixed = Extents {
            entities: shape.entities,
            candidate_rules: shape.candidate_rules,
            ..SMALL
        };
        compare(&row(mixed, 11), shape)?;
    }
    Ok(())
}

#[test]
fn mismatched_storage_is_never_silently_truncated() {
    let mut bad = row(SMALL, 11);
    bad.entity_feat.pop().unwrap();
    assert!(inputs(&bad, D_MODEL, SHAPE).is_err());
    let mut bad = row(SMALL, 11);
    bad.cand_rules.push(3);
    assert!(inputs(&bad, D_MODEL, SHAPE).is_err());
}

// Include allocation, ORT tensor construction and drop on both sides. No
// model, device transfer or inference. Alternate order to limit warmup bias.
fn ns_per_pack<T>(iterations: u32, mut pack: impl FnMut() -> T) -> u128 {
    let start = Instant::now();
    for _ in 0..iterations {
        drop(black_box(pack()));
    }
    start.elapsed().as_nanos() / u128::from(iterations)
}

#[test]
#[ignore = "release microbenchmark for G3 input packing, no model required"]
fn g3_migraphx_input_packing() -> anyhow::Result<()> {
    for (used, limit) in [
        (SMALL, SHAPE),
        (SHAPE, SHAPE),
        (OVER_SMALL, LARGE),
        (LARGE, LARGE),
    ] {
        let data = row(used, 11);
        let borrowed = compare(&data, limit)?;
        let stacked = || stacked_inputs(&[black_box(&data)], D_MODEL, black_box(limit)).unwrap();
        let fixed = || inputs(black_box(&data), D_MODEL, black_box(limit)).unwrap();
        let iterations = if limit.entities > SHAPE.entities {
            64
        } else {
            256
        };
        ns_per_pack(8, stacked);
        ns_per_pack(8, fixed);
        let mut old = [0; 11];
        let mut new = [0; 11];
        for round in 0..old.len() {
            if round % 2 == 0 {
                old[round] = ns_per_pack(iterations, stacked);
                new[round] = ns_per_pack(iterations, fixed);
            } else {
                new[round] = ns_per_pack(iterations, fixed);
                old[round] = ns_per_pack(iterations, stacked);
            }
        }
        old.sort_unstable();
        new.sort_unstable();
        eprintln!(
            "G3 B1 pack used={used:?} fixed={limit:?} borrowed={borrowed}/19 rounds=11 iterations={iterations} median_ns stacked={} fixed={}",
            old[5], new[5]
        );
    }
    Ok(())
}
