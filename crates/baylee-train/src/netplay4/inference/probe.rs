//! A deterministic G3 observation and decision through the normal inference lanes.

use super::{
    CARD_DSL_WIDTH, MAX_SEATS, RECURRENT_SLOTS, SEAT_FEAT_WIDTH, StepOutputs, StepRow, abi,
};
use crate::features4::{ENTITY_TOKEN_OFFSET, EdgeRel4, EntityZone4, SEAT_TOKEN_OFFSET};
use crate::netplay4::BatchedNet4;
use anyhow::{Context as _, ensure};

const ENTITIES: usize = 32;
const EDGES: usize = 16;
const CANDIDATES: usize = 8;
const PAIRS: usize = 4;

impl BatchedNet4 {
    /// Run K0 and one G3 decision on synthetic public features. Return the
    /// highest-scoring offered candidate, using the greedy policy's tie break.
    ///
    /// # Errors
    /// Rejects other model contracts, unsupported depths and invalid outputs.
    pub fn probe_g3_pair(&self, depth: u8) -> anyhow::Result<usize> {
        ensure!(
            self.model.encoder_version == 11 && self.model.identity.uses_g3_depths(),
            "probe requires a G3 encoder 11 export"
        );
        self.model.identity.validate_thinking_steps(depth)?;
        probe_pair(self.model.d_model, depth, |step| self.run(step))
    }

    pub(in crate::netplay4) fn probe_wide_g3_pair(
        &self,
        shape: super::Extents,
    ) -> anyhow::Result<()> {
        probe_pair(self.model.d_model, self.model.thinking_steps, |mut step| {
            widen(&mut step, shape);
            self.run(step)
        })?;
        Ok(())
    }
}

// The probe has no card rules. Add only empty (node, role) pairs to force
// the dynamic path in both lanes without changing its legal actions or H.
fn widen(step: &mut StepRow, shape: super::Extents) {
    let columns = shape.entity_rules + 1;
    step.rule_widths = Some((columns, 1));
    step.entity_rules.resize(2 * step.entities * columns, 0);
}

fn probe_pair(
    width: usize,
    depth: u8,
    mut run: impl FnMut(StepRow) -> anyhow::Result<StepOutputs>,
) -> anyhow::Result<usize> {
    ensure!((1..=8192).contains(&width), "invalid G3 memory width");
    let observed = run(row(0, vec![0.0; RECURRENT_SLOTS * width]))?;
    validate(&observed, width).context("invalid G3 observation")?;
    let decision = row(depth, observed.h_out);
    let legal = decision.cand_mask.clone();
    let answer = run(decision)?;
    validate(&answer, width).context("invalid G3 decision")?;
    answer
        .cand_logits
        .iter()
        .enumerate()
        .filter(|&(i, _)| legal[i])
        .max_by(|a, b| a.1.total_cmp(b.1))
        .map(|(i, _)| i)
        .context("G3 probe has no legal candidate")
}

fn validate(output: &StepOutputs, width: usize) -> anyhow::Result<()> {
    let valid = |xs: &[f32], len| xs.len() == len && xs.iter().all(|v| v.is_finite());
    ensure!(
        valid(&output.h_out, RECURRENT_SLOTS * width)
            && valid(&output.cand_logits, CANDIDATES)
            && valid(&output.pair_logits, PAIRS)
            && output.value.is_finite()
            && output.scalar_pred.is_finite()
            && output.confidence.is_some_and(|p| (0.0..=1.0).contains(&p)),
        "invalid recurrent tensor, policy heads, value or confidence"
    );
    if let Some(emb) = &output.embeddings {
        ensure!(
            valid(&emb.state, width)
                && valid(&emb.candidates, CANDIDATES * width)
                && valid(&emb.pairs, PAIRS * width),
            "invalid G3 embeddings"
        );
    }
    Ok(())
}

fn row(k_val: u8, h_in: Vec<f32>) -> StepRow {
    let decision = k_val != 0;
    let (entity_width, global_width) = abi::widths(11);
    let cand_width = abi::cand_width(11);
    let mut entity_feat = vec![0.0; ENTITIES * entity_width];
    let mut edge_index = Vec::with_capacity(2 * EDGES);
    for (i, feat) in entity_feat.chunks_exact_mut(entity_width).enumerate() {
        let own = i.is_multiple_of(2);
        let zone = if i < EDGES {
            edge_index.extend([
                i64::from(ENTITY_TOKEN_OFFSET) + i64::try_from(i).expect("16 board slots"),
                i64::from(SEAT_TOKEN_OFFSET) + i64::from(!own),
            ]);
            EntityZone4::Battlefield
        } else {
            EntityZone4::Graveyard
        };
        feat[zone as usize] = 1.0;
        feat[12] = f32::from(u8::from(own));
        feat[14] = feat[12];
        feat[30] = f32::from(u8::from(decision && i < CANDIDATES - 1));
        feat[46] = 1.0;
        feat[47] = f32::from(u8::try_from(i % 8 + 1).expect("power in 1..=8")) / 12.0;
        feat[48] = 0.25;
        feat[56] = 1.0;
        feat[122] = 1.0;
    }
    let mut seat_feat = vec![0.0; MAX_SEATS * SEAT_FEAT_WIDTH];
    for (i, seat) in seat_feat
        .as_chunks_mut::<SEAT_FEAT_WIDTH>()
        .0
        .iter_mut()
        .take(2)
        .enumerate()
    {
        seat[0] = 1.0;
        seat[1 + 2 * i] = 1.0;
        seat[11] = [0.45, 0.35][i];
        seat[21] = 0.8;
    }
    let mut global_feat = vec![0.0; global_width];
    global_feat[0] = 0.4;
    global_feat[18..20].fill(0.25);
    let mut cand_feat = vec![0.0; CANDIDATES * cand_width];
    let mut cand_entity = vec![-1; CANDIDATES];
    let mut cand_mask = vec![false; CANDIDATES];
    // Keep one padded slot even on the decision to exercise the legal mask.
    if decision {
        for i in 0..CANDIDATES - 1 {
            cand_feat[i * cand_width + 6] = 1.0;
            cand_entity[i] = i64::try_from(i).expect("eight candidate slots");
            cand_mask[i] = true;
        }
    }
    StepRow {
        rules_left_out: 0,
        k_val,
        entities: ENTITIES,
        entity_width,
        cand_width,
        global_width,
        edges: EDGES,
        candidates: CANDIDATES,
        pairs: PAIRS,
        rule_widths: Some((1, 1)),
        entity_feat,
        entity_dsl: vec![0.0; ENTITIES * CARD_DSL_WIDTH],
        entity_mask: vec![true; ENTITIES],
        seat_feat,
        global_feat,
        edge_index,
        edge_type: vec![EdgeRel4::Controller as i64; EDGES],
        edge_mask: vec![true; EDGES],
        cand_feat,
        cand_dsl: vec![0.0; CANDIDATES * CARD_DSL_WIDTH],
        cand_entity,
        cand_seat: vec![-1; CANDIDATES],
        cand_mask,
        pair_index: vec![0, 1, 2, 3, 4, 5, 6, 7],
        pair_mask: vec![decision; PAIRS],
        entity_rules: vec![0; ENTITIES * 2],
        cand_rules: vec![0; CANDIDATES * 2],
        h_in,
    }
}

#[cfg(test)]
mod parity;

#[cfg(test)]
mod tests {
    use super::{CANDIDATES, PAIRS, RECURRENT_SLOTS, StepOutputs, probe_pair, validate};
    use crate::netplay4::migraphx::SHAPE;

    fn output() -> StepOutputs {
        StepOutputs {
            h_out: vec![0.25; RECURRENT_SLOTS * 4],
            cand_logits: vec![0.0; CANDIDATES],
            pair_logits: vec![0.0; PAIRS],
            value: 0.5,
            scalar_pred: 0.0,
            confidence: Some(0.8),
            embeddings: None,
        }
    }

    #[test]
    fn g3_warmup_forces_dynamic_sessions_for_both_graphs() -> anyhow::Result<()> {
        let mut depths = Vec::new();
        probe_pair(4, 11, |mut row| {
            assert!(row.fits(SHAPE));
            let legal = row.cand_mask.clone();
            let memory = row.h_in.clone();
            super::widen(&mut row, SHAPE);
            assert!(!row.fits(SHAPE));
            assert_eq!(row.cand_mask, legal);
            assert_eq!(row.h_in, memory);
            assert_eq!(row.dump_tensors(4)?.len(), 19);
            depths.push(row.k_val);
            Ok(output())
        })?;
        assert_eq!(depths, [0, 11]);
        Ok(())
    }

    #[test]
    fn g3_probe_passes_observed_memory_and_ignores_padding() -> anyhow::Result<()> {
        let mut calls = Vec::new();
        let best = probe_pair(4, 11, |row| {
            assert!(row.fits(SHAPE));
            assert_eq!(row.dump_tensors(4)?.len(), 19);
            assert_eq!(
                row.h_in,
                vec![if calls.is_empty() { 0.0 } else { 0.25 }; RECURRENT_SLOTS * 4]
            );
            assert_eq!(row.cand_mask.iter().any(|&v| v), !calls.is_empty());
            calls.push(row.k_val);
            let mut answer = output();
            answer.cand_logits[3] = 1.0;
            answer.cand_logits[CANDIDATES - 1] = 2.0;
            Ok(answer)
        })?;
        assert_eq!(calls, [0, 11]);
        assert_eq!(best, 3);
        Ok(())
    }

    #[test]
    fn g3_probe_rejects_bad_heads_before_reusing_memory() {
        let mut calls = 0;
        assert!(
            probe_pair(4, 3, |_| {
                calls += 1;
                let mut out = output();
                out.h_out[0] = f32::NAN;
                Ok(out)
            })
            .is_err()
        );
        assert_eq!(calls, 1);
        for bad in [None, Some(-0.1), Some(1.1), Some(f32::NAN)] {
            let mut out = output();
            out.confidence = bad;
            assert!(validate(&out, 4).is_err());
        }
        let mut out = output();
        out.pair_logits.pop();
        assert!(validate(&out, 4).is_err());
        assert!(validate(&output(), 3).is_err());
    }
}
