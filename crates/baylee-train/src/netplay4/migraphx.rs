//! A single static G3 row for the `MIGraphX` provider. Its compiler cannot
//! safely run this export at varying shapes, even when the batch stays one.

use super::{RECURRENT_SLOTS, abi, inference::Extents};
use crate::carddsl::CARD_DSL_WIDTH;
use crate::features4::{MAX_SEATS, SEAT_FEAT_WIDTH};
use anyhow::{Context as _, ensure};
use baylee_driver::HardwareConfig;
use ort::session::Session;
use std::path::Path;

#[cfg(test)]
mod load_tests;
#[cfg(test)]
mod stack_tests;

pub(super) const SHAPE: Extents = Extents {
    entities: 128,
    edges: 96,
    candidates: 64,
    pairs: 256,
    entity_rules: 16,
    candidate_rules: 16,
};

// Keep a separate compiled session. Changing shapes on a running session
// has produced invalid device accesses on the 780M.
pub(super) const LARGE: Extents = Extents {
    entities: 1024,
    edges: 4096,
    candidates: 1024,
    pairs: 1024,
    ..SHAPE
};

pub(super) fn workers(large: bool) -> anyhow::Result<usize> {
    match std::env::var("BAYLEE_MIGRAPHX_WORKERS").as_deref() {
        Err(std::env::VarError::NotPresent) | Ok("1") => Ok(1),
        Ok("2") if !large => Ok(2),
        _ => anyhow::bail!("MIGraphX needs 1 worker for large rows, otherwise 1 or 2"),
    }
}

pub(super) fn large_enabled() -> anyhow::Result<bool> {
    match std::env::var("BAYLEE_MIGRAPHX_LARGE").as_deref() {
        Err(std::env::VarError::NotPresent) | Ok("0") => Ok(false),
        Ok("1") => Ok(true),
        _ => anyhow::bail!("BAYLEE_MIGRAPHX_LARGE must be 0 or 1"),
    }
}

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
) -> anyhow::Result<Session> {
    ensure!(
        matches!(depth, 0 | 11),
        "MIGraphX has no G3 lane at K{depth}"
    );
    let dimensions = overrides(shape)?;
    #[allow(
        clippy::result_large_err,
        reason = "ort returns the session builder with its error"
    )]
    let session = baylee_driver::ort_env::build_session_with(path, hw, 1, |mut builder| {
        for (name, value) in dimensions {
            builder = builder.with_dimension_override(name, value)?;
        }
        Ok(builder)
    })?;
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
    Ok(session)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encoder_contract::{Encoder, P0, Seat, Table};
    use crate::features4::{EncodedCandidates4, EncodedState4, HeadKind4, PendingKind4};
    use crate::features11::{encode_candidates11, encode_state11};
    use crate::netplay4::{BatchedNet4, CatalogPolicy4, StepRow};
    use baylee_driver::{AcceleratorKind, GraphPrecision};
    use std::time::Instant;

    #[test]
    fn compact_runs_keep_every_legal_target_and_separate_the_top() -> anyhow::Result<()> {
        for triggered in [false, true] {
            let (view, pending) = super::stack_tests::huge_stack(triggered);
            let start = Instant::now();
            let state =
                crate::features11::encode_stack11(&view, Some(&pending), None, &[None, None])?;
            let menu = encode_candidates11(&state, &view, &pending);
            eprintln!(
                "compact triggers={triggered} E={} M={} C={} {:?}",
                state.entity_feat.len(),
                state.edges.len(),
                menu.candidates.len(),
                start.elapsed()
            );
            assert_eq!(menu.candidates.len(), 5000);
            assert_eq!(
                state
                    .entity_group_members
                    .iter()
                    .map(Vec::len)
                    .sum::<usize>(),
                view.battlefield.len() + view.stack.len()
            );
            let top = view.top_of_stack().unwrap();
            assert_eq!(
                state.entity_group_members[state.find_entity(top.id).unwrap()].len(),
                1
            );
            for (obj, candidate) in view.stack.iter().zip(&menu.candidates) {
                let slot = usize::try_from(candidate.entity_idx)?;
                assert_eq!(state.find_entity(obj.id), Some(slot));
                assert!(
                    matches!(&candidate.action, Some(baylee_engine::choice::PlayerAction::ChooseTargets{ objects,players }) if objects.as_slice()==[obj.id] && players.is_empty())
                );
            }
        }
        Ok(())
    }

    fn forward(
        net: &BatchedNet4,
        state: &EncodedState4,
        menu: &EncodedCandidates4,
        memory: &[f32],
        depth: u8,
    ) -> anyhow::Result<Vec<f32>> {
        let row = StepRow::pack(
            state,
            menu,
            memory,
            depth,
            11,
            net.model.rule_roots.as_deref(),
        )?;
        let started = Instant::now();
        let out = net.run_menu(row, state, menu)?;
        eprintln!(
            "MIGraphX K{depth} entities={} candidates={} pairs={} elapsed={:?}",
            state.entity_feat.len(),
            menu.candidates.len(),
            menu.pairs.len(),
            started.elapsed()
        );
        assert_eq!(out.h_out.len(), RECURRENT_SLOTS * net.model.d_model);
        assert_eq!(out.cand_logits.len(), menu.candidates.len().max(1));
        assert_eq!(out.pair_logits.len(), menu.pairs.len().max(1));
        assert!(out.h_out.iter().all(|v| v.is_finite()));
        assert!(
            out.cand_logits[..menu.candidates.len()]
                .iter()
                .all(|v| v.is_finite())
        );
        assert!(
            out.pair_logits[..menu.pairs.len()]
                .iter()
                .all(|v| v.is_finite())
        );
        assert!(out.value.is_finite() && out.scalar_pred.is_finite());
        assert!(out.confidence.is_some_and(f32::is_finite));
        Ok(out.h_out)
    }

    #[test]
    #[ignore = "requires native AMD MIGraphX and BAYLEE_G3_MIGRAPHX_MODEL"]
    fn g3_migraphx_fixed_rows() -> anyhow::Result<()> {
        let path = std::env::var_os("BAYLEE_G3_MIGRAPHX_MODEL")
            .context("set BAYLEE_G3_MIGRAPHX_MODEL to the G3 export")?;
        let hw = HardwareConfig {
            accelerator: AcceleratorKind::MiGraphX,
            precision: GraphPrecision::Fp32,
            graceful_cpu_fallback: false,
            ..HardwareConfig::default()
        };
        let started = Instant::now();
        let net = BatchedNet4::load_migraphx_g3(Path::new(&path), CatalogPolicy4::Exact, &hw, 11)?;
        eprintln!("MIGraphX G3 K0 + K11 opened in {:?}", started.elapsed());
        let empty = EncodedCandidates4 {
            head: HeadKind4::SingleChoice,
            pending_kind: PendingKind4::Priority,
            min_choices: 0,
            max_choices: 0,
            candidates: vec![],
            pairs: vec![],
            pair_objects: vec![],
        };
        let mut sizes = Vec::new();
        let lands = ["Forest", "Mountain", "Island", "Swamp"];
        for battlefield in [&lands[..1], &lands[..]] {
            let mut table = Table::new(
                3,
                "Plains",
                [
                    Seat {
                        hand: &["Plains"],
                        battlefield,
                    },
                    Seat {
                        hand: &[],
                        battlefield: &[],
                    },
                ],
            );
            table.reach_main(P0);
            let seen = Encoder::V11.observe(&table.session, P0);
            let observation = encode_state11(&seen, None, None, &[None, None]);
            let initial = vec![0.0; RECURRENT_SLOTS * net.model.d_model];
            let memory = forward(&net, &observation, &empty, &initial, 0)?;
            let (pending, view) = Encoder::V11.view_for(&table.session, P0);
            let state = encode_state11(&view, Some(&pending), None, &[None, None]);
            let menu = encode_candidates11(&state, &view, &pending);
            assert!(!menu.candidates.is_empty());
            sizes.push((
                observation.entity_feat.len(),
                state.entity_feat.len(),
                menu.candidates.len(),
            ));
            forward(&net, &state, &menu, &memory, 11)?;
        }
        assert!(sizes[0].0 < sizes[1].0 && sizes[0].1 < sizes[1].1 && sizes[0].2 < sizes[1].2);
        let lanes = net.by_depth();
        assert_eq!(lanes.keys().copied().collect::<Vec<_>>(), [0, 11]);
        for stats in lanes.values() {
            assert_eq!(
                (stats.calls, stats.rows, stats.rows_per_call.max),
                (2, 2, 1)
            );
        }
        for triggered in [false, true] {
            let (view, pending) = super::stack_tests::huge_stack(triggered);
            let encoded = crate::features11::encode_stack11(&view, None, None, &[None, None])?;
            let initial = vec![0.0; RECURRENT_SLOTS * net.model.d_model];
            let memory = forward(&net, &encoded, &empty, &initial, 0)?;
            let state =
                crate::features11::encode_stack11(&view, Some(&pending), None, &[None, None])?;
            let menu = encode_candidates11(&state, &view, &pending);
            assert_eq!(menu.candidates.len(), 5000);
            forward(&net, &state, &menu, &memory, 11)?;
        }
        #[cfg(feature = "live-seat")]
        crate::live4::tests::alternate_gpu_seats(&net)?;
        if large_enabled()? {
            // Exercise both large sessions, too.
            let (view, pending) = super::stack_tests::spell_stack(512);
            let state = encode_state11(&view, None, None, &[None, None]);
            let initial = vec![0.0; RECURRENT_SLOTS * net.model.d_model];
            let memory = forward(&net, &state, &empty, &initial, 0)?;
            let state = encode_state11(&view, Some(&pending), None, &[None, None]);
            let menu = encode_candidates11(&state, &view, &pending);
            forward(&net, &state, &menu, &memory, 11)?;
        }
        Ok(())
    }
}
