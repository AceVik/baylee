//! A G3 model with every symbolic axis bound before provider compilation.

use super::{RECURRENT_SLOTS, abi, inference::Extents};
use crate::carddsl::CARD_DSL_WIDTH;
use crate::features4::{MAX_SEATS, SEAT_FEAT_WIDTH};
use anyhow::{Context as _, ensure};
use baylee_driver::HardwareConfig;
use ort::session::Session;
use std::path::Path;

/// Names in the G3 exporter's `dynamic_axes`. Both rule-reference
/// widths vary independently of the entity and candidate counts.
fn overrides(shape: Extents) -> anyhow::Result<[(&'static str, i64); 7]> {
    Ok([
        ("B", 1),
        ("E", shape.entities.try_into()?),
        ("M", shape.edges.try_into()?),
        ("C", shape.candidates.try_into()?),
        ("P", shape.pairs.try_into()?),
        ("R", shape.entity_rules.try_into()?),
        ("Q", shape.candidate_rules.try_into()?),
    ])
}

pub(super) fn open(
    path: &Path,
    hw: &HardwareConfig,
    depth: u8,
    d_model: usize,
    shape: Extents,
    verify: impl FnOnce() -> anyhow::Result<()>,
) -> anyhow::Result<Session> {
    let dimensions = overrides(shape)?;
    #[allow(
        clippy::result_large_err,
        reason = "ort returns the session builder with its error"
    )]
    baylee_driver::ort_env::build_checked_session_with(
        path,
        hw,
        1,
        |mut builder| {
            for (name, value) in dimensions {
                builder = builder.with_dimension_override(name, value)?;
            }
            Ok(builder)
        },
        |session| {
            check_shapes(session, depth, d_model, shape)?;
            abi::validate(session, 11)?;
            verify()
        },
    )
}

fn check_shapes(
    session: &Session,
    depth: u8,
    d_model: usize,
    shape: Extents,
) -> anyhow::Result<()> {
    // Unknown override names can be ignored by a runtime. Verify the
    // actual committed inputs before this session can receive any row.
    let inputs = expected_inputs(d_model, shape);
    ensure!(
        session.inputs().len() == inputs.len(),
        "unexpected G3 input count"
    );
    for (name, expected) in inputs {
        let actual = session
            .inputs()
            .iter()
            .find(|input| input.name() == name)
            .and_then(|input| input.dtype().tensor_shape())
            .with_context(|| format!("K{depth} lacks tensor input {name}"))?;
        ensure!(
            actual
                .iter()
                .map(|&axis| usize::try_from(axis).ok())
                .eq(expected.iter().copied().map(Some)),
            "K{depth} {name} requires fixed dimensions {expected:?}, got {actual:?}"
        );
    }
    Ok(())
}

fn expected_inputs(d_model: usize, shape: Extents) -> [(&'static str, Vec<usize>); 19] {
    let (entity_width, global_width) = abi::widths(11);
    let entity = shape.entities;
    let edge = shape.edges;
    let candidate = shape.candidates;
    let pair = shape.pairs;
    [
        ("entity_feat", vec![1, entity, entity_width]),
        ("entity_dsl", vec![1, entity, CARD_DSL_WIDTH]),
        ("entity_mask", vec![1, entity]),
        ("seat_feat", vec![1, MAX_SEATS, SEAT_FEAT_WIDTH]),
        ("global_feat", vec![1, global_width]),
        ("edge_index", vec![1, edge, 2]),
        ("edge_type", vec![1, edge]),
        ("edge_mask", vec![1, edge]),
        ("cand_feat", vec![1, candidate, abi::cand_width(11)]),
        ("cand_entity_idx", vec![1, candidate]),
        ("cand_seat_idx", vec![1, candidate]),
        ("cand_mask", vec![1, candidate]),
        ("pair_index", vec![1, pair, 2]),
        ("pair_mask", vec![1, pair]),
        ("cand_dsl", vec![1, candidate, CARD_DSL_WIDTH]),
        ("h_in", vec![1, RECURRENT_SLOTS, d_model]),
        ("thinking_steps", vec![1]),
        ("entity_rules", vec![1, entity, shape.entity_rules, 2]),
        ("cand_rules", vec![1, candidate, shape.candidate_rules, 2]),
    ]
}
