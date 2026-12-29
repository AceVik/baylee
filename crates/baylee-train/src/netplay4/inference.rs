//! Packed model inputs of one step and the call that runs one or many.
//!
//! A step is packed once into a [`StepRow`], whoever runs it. [`run_rows`]
//! stacks rows into one call: every row is padded to the call's longest
//! entity, edge, candidate, pair and rule-reference axes with the padding a
//! single step already carries (masked entities, edges, candidates and
//! pairs, candidate references `-1`, zero rule references). Rows never mix
//! in the graph. One row alone is packed exactly as a step always was.

use std::borrow::Cow;

use anyhow::Context as _;
use baylee_driver::rowdump::{DumpTensor, TensorData};
use ort::session::{Session, SessionInputValue};
use ort::value::Tensor;

use super::{RECURRENT_SLOTS, StepEmbeddings4, StepOutputs, abi, ort_error, structure};
use crate::carddsl::CARD_DSL_WIDTH;
use crate::features4::{EncodedCandidates4, EncodedState4, MAX_SEATS, SEAT_FEAT_WIDTH};

mod fixed;
mod probe;
pub(super) mod repeated;

type Inputs<'a> = Vec<(Cow<'a, str>, SessionInputValue<'a>)>;

/// One step's model inputs at its own extents.
#[cfg_attr(test, derive(Clone, Default))]
pub(super) struct StepRow {
    /// Rule references left out because the model's catalog does not
    /// know them.
    pub(super) rules_left_out: u64,
    /// Thinking steps `K`; `0` is an observation update.
    pub(super) k_val: u8,
    entities: usize,
    entity_width: usize,
    cand_width: usize,
    global_width: usize,
    edges: usize,
    candidates: usize,
    pairs: usize,
    /// Rule references per entity and per candidate; `None` for graphs
    /// without the card-structure inputs.
    rule_widths: Option<(usize, usize)>,
    entity_feat: Vec<f32>,
    entity_dsl: Vec<f32>,
    entity_mask: Vec<bool>,
    seat_feat: Vec<f32>,
    global_feat: Vec<f32>,
    edge_index: Vec<i64>,
    edge_type: Vec<i64>,
    edge_mask: Vec<bool>,
    cand_feat: Vec<f32>,
    cand_dsl: Vec<f32>,
    cand_entity: Vec<i64>,
    cand_seat: Vec<i64>,
    cand_mask: Vec<bool>,
    pair_index: Vec<i64>,
    pair_mask: Vec<bool>,
    entity_rules: Vec<i64>,
    cand_rules: Vec<i64>,
    h_in: Vec<f32>,
}

/// Packed rule references: entity and candidate widths, their values, and
/// how many references the model's catalog left out.
type RuleInputs = (Option<(usize, usize)>, Vec<i64>, Vec<i64>, u64);

/// The rule references of a step's entities and candidates, packed against
/// the model's bound catalog.
fn rule_inputs(
    state: &EncodedState4,
    cands: &EncodedCandidates4,
    entities: usize,
    candidates: usize,
    roots: &structure::RuleRoots,
) -> anyhow::Result<RuleInputs> {
    let (er, entity_rules, entity_left_out) =
        structure::pack(&state.entity_rule_refs, entities, roots)?;
    let refs = cands
        .candidates
        .iter()
        .map(|c| crate::cardstructure::refs::candidate_refs(c, state))
        .collect::<Vec<_>>();
    let (cr, cand_rules, cand_left_out) = structure::pack(&refs, candidates, roots)?;
    Ok((
        Some((er, cr)),
        entity_rules,
        cand_rules,
        entity_left_out + cand_left_out,
    ))
}

impl StepRow {
    /// Packs one step. Every axis keeps at least one (masked) slot.
    ///
    /// # Errors
    /// When a rule reference is not in the exported card structure.
    pub(super) fn pack(
        state: &EncodedState4,
        cands: &EncodedCandidates4,
        h_in: &[f32],
        k_val: u8,
        encoder_version: u32,
        rule_roots: Option<&structure::RuleRoots>,
    ) -> anyhow::Result<Self> {
        let entities = state.entity_feat.len().max(1);
        let (default_entity_width, default_global_width) = abi::widths(encoder_version);
        let cand_width = cands
            .candidates
            .first()
            .map_or(abi::cand_width(encoder_version), |c| c.feat.len());
        let entity_width = state
            .entity_feat
            .first()
            .map_or(default_entity_width, Vec::len);
        let mut entity_feat = vec![0.0_f32; entities * entity_width];
        let mut entity_dsl = vec![0.0_f32; entities * CARD_DSL_WIDTH];
        let mut entity_mask = vec![false; entities];
        for i in 0..state.entity_feat.len() {
            entity_feat[i * entity_width..(i + 1) * entity_width]
                .copy_from_slice(&state.entity_feat[i]);
            let dsl = state.entity_dsl_summary(i);
            entity_dsl[i * CARD_DSL_WIDTH..(i + 1) * CARD_DSL_WIDTH].copy_from_slice(&dsl);
            entity_mask[i] = true;
        }

        let mut seat_feat = vec![0.0_f32; MAX_SEATS * SEAT_FEAT_WIDTH];
        for s in 0..MAX_SEATS {
            seat_feat[s * SEAT_FEAT_WIDTH..(s + 1) * SEAT_FEAT_WIDTH]
                .copy_from_slice(&state.seat_feat[s]);
        }
        let global_width = if state.global_feat.is_empty() {
            default_global_width
        } else {
            state.global_feat.len()
        };

        let edges = state.edges.len().max(1);
        let mut edge_index = vec![0_i64; edges * 2];
        let mut edge_type = vec![0_i64; edges];
        let mut edge_mask = vec![false; edges];
        for (i, &[src, dst, rel]) in state.edges.iter().enumerate() {
            edge_index[i * 2] = i64::from(src);
            edge_index[i * 2 + 1] = i64::from(dst);
            edge_type[i] = i64::from(rel);
            edge_mask[i] = true;
        }

        let candidates = cands.candidates.len().max(1);
        let mut cand_feat = vec![0.0_f32; candidates * cand_width];
        let mut cand_dsl = vec![0.0_f32; candidates * CARD_DSL_WIDTH];
        let mut cand_entity = vec![-1_i64; candidates];
        let mut cand_seat = vec![-1_i64; candidates];
        let mut cand_mask = vec![false; candidates];
        for (i, c) in cands.candidates.iter().enumerate() {
            cand_feat[i * cand_width..(i + 1) * cand_width].copy_from_slice(&c.feat);
            cand_dsl[i * CARD_DSL_WIDTH..(i + 1) * CARD_DSL_WIDTH]
                .copy_from_slice(&c.dsl_summary(state));
            cand_entity[i] = i64::from(c.entity_idx);
            cand_seat[i] = i64::from(c.rel_seat_idx);
            cand_mask[i] = true;
        }

        let pairs = cands.pairs.len().max(1);
        let mut pair_index = vec![0_i64; pairs * 2];
        let mut pair_mask = vec![false; pairs];
        for (i, &[b_idx, a_idx]) in cands.pairs.iter().enumerate() {
            pair_index[i * 2] = i64::from(b_idx.max(0));
            pair_index[i * 2 + 1] = i64::from(a_idx.max(0));
            pair_mask[i] = b_idx >= 0 && a_idx >= 0;
        }

        let (rule_widths, entity_rules, cand_rules, rules_left_out) = match rule_roots {
            Some(roots) => rule_inputs(state, cands, entities, candidates, roots)?,
            None => (None, Vec::new(), Vec::new(), 0),
        };

        Ok(Self {
            rules_left_out,
            k_val,
            entities,
            entity_width,
            cand_width,
            global_width,
            edges,
            candidates,
            pairs,
            rule_widths,
            entity_feat,
            entity_dsl,
            entity_mask,
            seat_feat,
            global_feat: state.global_feat.clone(),
            edge_index,
            edge_type,
            edge_mask,
            cand_feat,
            cand_dsl,
            cand_entity,
            cand_seat,
            cand_mask,
            pair_index,
            pair_mask,
            entity_rules,
            cand_rules,
            h_in: h_in.to_vec(),
        })
    }

    /// Attention tokens this row costs at its own size.
    pub(super) const fn tokens(&self) -> usize {
        self.entities + self.candidates
    }

    pub(super) fn validate_g3(&self) -> anyhow::Result<()> {
        anyhow::ensure!(
            super::thinking::G3_GRAPHS.contains(&self.k_val)
                && (self.entity_width, self.global_width) == abi::widths(11)
                && self.cand_width == abi::cand_width(11)
                && self.rule_widths.is_some(),
            "expected a G3 Encoder 11 observation or decision"
        );
        Ok(())
    }

    /// Only the dimensions used to select a fixed lane. The call still
    /// checks depth, feature widths and recurrent state before packing.
    pub(super) fn fits(&self, shape: Extents) -> bool {
        self.entities <= shape.entities
            && self.edges <= shape.edges
            && self.candidates <= shape.candidates
            && self.pairs <= shape.pairs
            && self
                .rule_widths
                .is_some_and(|(er, cr)| er <= shape.entity_rules && cr <= shape.candidate_rules)
    }

    /// This row's graph inputs as named tensors with a batch axis of one,
    /// exactly as [`run_rows`] feeds a call of one row (`hw_capture4`).
    ///
    /// # Errors
    /// When a tensor's elements disagree with its extents.
    #[allow(
        clippy::many_single_char_names,
        reason = "e, m, c and p are the graph's own axis names, as in run_rows"
    )]
    pub(super) fn dump_tensors(&self, d_model: usize) -> anyhow::Result<Vec<DumpTensor>> {
        let (e, m, c, p) = (self.entities, self.edges, self.candidates, self.pairs);
        let f = |name: &str, dims: Vec<usize>, v: &[f32]| {
            DumpTensor::new(name, dims, TensorData::F32(v.to_vec()))
        };
        let i = |name: &str, dims: Vec<usize>, v: &[i64]| {
            DumpTensor::new(name, dims, TensorData::I64(v.to_vec()))
        };
        let b = |name: &str, dims: Vec<usize>, v: &[bool]| {
            DumpTensor::new(name, dims, TensorData::Bool(v.to_vec()))
        };
        let mut out = vec![
            f(
                "entity_feat",
                vec![1, e, self.entity_width],
                &self.entity_feat,
            )?,
            f("entity_dsl", vec![1, e, CARD_DSL_WIDTH], &self.entity_dsl)?,
            b("entity_mask", vec![1, e], &self.entity_mask)?,
            f(
                "seat_feat",
                vec![1, MAX_SEATS, SEAT_FEAT_WIDTH],
                &self.seat_feat,
            )?,
            f("global_feat", vec![1, self.global_width], &self.global_feat)?,
            i("edge_index", vec![1, m, 2], &self.edge_index)?,
            i("edge_type", vec![1, m], &self.edge_type)?,
            b("edge_mask", vec![1, m], &self.edge_mask)?,
            f("cand_feat", vec![1, c, self.cand_width], &self.cand_feat)?,
            i("cand_entity_idx", vec![1, c], &self.cand_entity)?,
            i("cand_seat_idx", vec![1, c], &self.cand_seat)?,
            b("cand_mask", vec![1, c], &self.cand_mask)?,
            i("pair_index", vec![1, p, 2], &self.pair_index)?,
            b("pair_mask", vec![1, p], &self.pair_mask)?,
            f("cand_dsl", vec![1, c, CARD_DSL_WIDTH], &self.cand_dsl)?,
            f("h_in", vec![1, RECURRENT_SLOTS, d_model], &self.h_in)?,
            i("thinking_steps", vec![1], &[i64::from(self.k_val)])?,
        ];
        if let Some((er, cr)) = self.rule_widths {
            out.push(i("entity_rules", vec![1, e, er, 2], &self.entity_rules)?);
            out.push(i("cand_rules", vec![1, c, cr, 2], &self.cand_rules)?);
        }
        Ok(out)
    }
}

/// Appends `src`, `rows` rows of `width`, as `target_rows` rows of
/// `target_width`, filling the new cells with `fill`.
fn extend_padded<T: Copy>(
    out: &mut Vec<T>,
    src: &[T],
    (rows, width): (usize, usize),
    (target_rows, target_width): (usize, usize),
    fill: T,
) {
    for row in 0..rows {
        out.extend_from_slice(&src[row * width..(row + 1) * width]);
        out.extend(std::iter::repeat_n(fill, target_width - width));
    }
    out.extend(std::iter::repeat_n(
        fill,
        (target_rows - rows) * target_width,
    ));
}

/// Non-batch axes of one graph call. A fixed call must fit its entire row
/// before any padding is attempted, including both rule-reference widths.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Extents {
    pub(super) entities: usize,
    pub(super) edges: usize,
    pub(super) candidates: usize,
    pub(super) pairs: usize,
    pub(super) entity_rules: usize,
    pub(super) candidate_rules: usize,
}

impl Extents {
    pub(super) fn for_call(rows: &[&StepRow], fixed: Option<Self>) -> anyhow::Result<Self> {
        let used = Self {
            entities: rows.iter().map(|r| r.entities).max().unwrap_or(1),
            edges: rows.iter().map(|r| r.edges).max().unwrap_or(1),
            candidates: rows.iter().map(|r| r.candidates).max().unwrap_or(1),
            pairs: rows.iter().map(|r| r.pairs).max().unwrap_or(1),
            entity_rules: rows
                .iter()
                .filter_map(|r| r.rule_widths.map(|w| w.0))
                .max()
                .unwrap_or(1),
            candidate_rules: rows
                .iter()
                .filter_map(|r| r.rule_widths.map(|w| w.1))
                .max()
                .unwrap_or(1),
        };
        let Some(limit) = fixed else { return Ok(used) };
        let [row] = rows else {
            anyhow::bail!("a fixed G3 call requires exactly one row")
        };
        row.validate_g3()?;
        anyhow::ensure!(
            row.fits(limit),
            "G3 row {used:?} exceeds fixed dimensions {limit:?}"
        );
        Ok(limit)
    }
}

/// One vector per step, such as a mask or candidate reference.
fn padded_column<T: Copy>(
    rows: &[&StepRow],
    extent: usize,
    column: impl Fn(&StepRow) -> &[T],
    fill: T,
) -> Vec<T> {
    let mut out = Vec::with_capacity(rows.len() * extent);
    for row in rows {
        let values = column(row);
        extend_padded(&mut out, values, (values.len(), 1), (extent, 1), fill);
    }
    out
}

/// A row of logits or embeddings with only its real entries.
fn output_row(values: &[f32], index: usize, stride: usize, keep: usize) -> Vec<f32> {
    let start = index * stride;
    values[start..start + keep].to_vec()
}

/// Stacks `rows` into one call of `session` and splits its outputs back per
/// row, each at its own candidate and pair count.
///
/// # Errors
/// When the rows disagree on widths, depth or rule inputs, or the call fails.
pub(super) fn run_rows(
    session: &mut Session,
    rows: &[&StepRow],
    d_model: usize,
) -> anyhow::Result<Vec<StepOutputs>> {
    run_rows_with_shape(session, rows, d_model, None)
}

#[allow(
    clippy::too_many_lines,
    clippy::many_single_char_names,
    reason = "Explicit model ABI with the graph's own axis names"
)]
fn stacked_inputs(
    rows: &[&StepRow],
    d_model: usize,
    shape: Extents,
) -> anyhow::Result<Inputs<'static>> {
    let first = rows[0];
    let b = rows.len();
    let Extents {
        entities: e,
        edges: m,
        candidates: c,
        pairs: p,
        entity_rules: er,
        candidate_rules: cr,
    } = shape;
    let ew = first.entity_width;
    let cw = first.cand_width;

    let mut entity_feat = Vec::with_capacity(b * e * ew);
    let mut entity_dsl = Vec::with_capacity(b * e * CARD_DSL_WIDTH);
    let entity_mask = padded_column(rows, e, |r| &r.entity_mask, false);
    let mut seat_feat = Vec::with_capacity(b * MAX_SEATS * SEAT_FEAT_WIDTH);
    let mut global_feat = Vec::with_capacity(b * first.global_width);
    let mut edge_index = Vec::with_capacity(b * m * 2);
    let mut edge_type = Vec::with_capacity(b * m);
    let edge_mask = padded_column(rows, m, |r| &r.edge_mask, false);
    let mut cand_feat = Vec::with_capacity(b * c * cw);
    let mut cand_dsl = Vec::with_capacity(b * c * CARD_DSL_WIDTH);
    let cand_entity = padded_column(rows, c, |r| &r.cand_entity, -1);
    let cand_seat = padded_column(rows, c, |r| &r.cand_seat, -1);
    let cand_mask = padded_column(rows, c, |r| &r.cand_mask, false);
    let mut pair_index = Vec::with_capacity(b * p * 2);
    let pair_mask = padded_column(rows, p, |r| &r.pair_mask, false);
    let mut h_in = Vec::with_capacity(b * RECURRENT_SLOTS * d_model);
    for r in rows {
        extend_padded(
            &mut entity_feat,
            &r.entity_feat,
            (r.entities, ew),
            (e, ew),
            0.0,
        );
        extend_padded(
            &mut entity_dsl,
            &r.entity_dsl,
            (r.entities, CARD_DSL_WIDTH),
            (e, CARD_DSL_WIDTH),
            0.0,
        );
        seat_feat.extend_from_slice(&r.seat_feat);
        global_feat.extend_from_slice(&r.global_feat);
        extend_padded(&mut edge_index, &r.edge_index, (r.edges, 2), (m, 2), 0);
        extend_padded(&mut edge_type, &r.edge_type, (r.edges, 1), (m, 1), 0);
        extend_padded(
            &mut cand_feat,
            &r.cand_feat,
            (r.candidates, cw),
            (c, cw),
            0.0,
        );
        extend_padded(
            &mut cand_dsl,
            &r.cand_dsl,
            (r.candidates, CARD_DSL_WIDTH),
            (c, CARD_DSL_WIDTH),
            0.0,
        );
        extend_padded(&mut pair_index, &r.pair_index, (r.pairs, 2), (p, 2), 0);
        h_in.extend_from_slice(&r.h_in);
    }

    let mut inputs = ort::inputs![
        "entity_feat" => Tensor::from_array(([b, e, ew], entity_feat)).map_err(ort_error)?,
        "entity_dsl" => Tensor::from_array(([b, e, CARD_DSL_WIDTH], entity_dsl)).map_err(ort_error)?,
        "entity_mask" => Tensor::from_array(([b, e], entity_mask)).map_err(ort_error)?,
        "seat_feat" => Tensor::from_array(([b, MAX_SEATS, SEAT_FEAT_WIDTH], seat_feat)).map_err(ort_error)?,
        "global_feat" => Tensor::from_array(([b, first.global_width], global_feat)).map_err(ort_error)?,
        "edge_index" => Tensor::from_array(([b, m, 2], edge_index)).map_err(ort_error)?,
        "edge_type" => Tensor::from_array(([b, m], edge_type)).map_err(ort_error)?,
        "edge_mask" => Tensor::from_array(([b, m], edge_mask)).map_err(ort_error)?,
        "cand_feat" => Tensor::from_array(([b, c, cw], cand_feat)).map_err(ort_error)?,
        "cand_entity_idx" => Tensor::from_array(([b, c], cand_entity)).map_err(ort_error)?,
        "cand_seat_idx" => Tensor::from_array(([b, c], cand_seat)).map_err(ort_error)?,
        "cand_mask" => Tensor::from_array(([b, c], cand_mask)).map_err(ort_error)?,
        "pair_index" => Tensor::from_array(([b, p, 2], pair_index)).map_err(ort_error)?,
        "pair_mask" => Tensor::from_array(([b, p], pair_mask)).map_err(ort_error)?,
        "cand_dsl" => Tensor::from_array(([b, c, CARD_DSL_WIDTH], cand_dsl)).map_err(ort_error)?,
        "h_in" => Tensor::from_array(([b, RECURRENT_SLOTS, d_model], h_in)).map_err(ort_error)?,
        "thinking_steps" => Tensor::from_array(([b], vec![i64::from(first.k_val); b])).map_err(ort_error)?,
    ];

    if first.rule_widths.is_some() {
        let mut entity_rules = Vec::with_capacity(b * e * er * 2);
        let mut cand_rules = Vec::with_capacity(b * c * cr * 2);
        for r in rows {
            let (row_er, row_cr) = r.rule_widths.unwrap_or((er, cr));
            // A rule reference is a (node, role) pair; role 0 is padding.
            extend_padded(
                &mut entity_rules,
                &r.entity_rules,
                (r.entities, row_er * 2),
                (e, er * 2),
                0,
            );
            extend_padded(
                &mut cand_rules,
                &r.cand_rules,
                (r.candidates, row_cr * 2),
                (c, cr * 2),
                0,
            );
        }
        inputs.extend(ort::inputs![
            "entity_rules" => Tensor::from_array(([b, e, er, 2], entity_rules)).map_err(ort_error)?,
            "cand_rules" => Tensor::from_array(([b, c, cr, 2], cand_rules)).map_err(ort_error)?,
        ]);
    }

    Ok(inputs)
}

#[allow(
    clippy::too_many_lines,
    reason = "Explicit validation and extraction of all model outputs"
)]
pub(super) fn run_rows_with_shape(
    session: &mut Session,
    rows: &[&StepRow],
    d_model: usize,
    fixed: Option<Extents>,
) -> anyhow::Result<Vec<StepOutputs>> {
    let first = rows
        .first()
        .ok_or_else(|| anyhow::anyhow!("an empty call"))?;
    for row in rows {
        anyhow::ensure!(
            row.k_val == first.k_val
                && row.entity_width == first.entity_width
                && row.cand_width == first.cand_width
                && row.global_width == first.global_width
                && row.rule_widths.is_some() == first.rule_widths.is_some()
                && row.h_in.len() == RECURRENT_SLOTS * d_model,
            "rows of one call differ in depth, widths or rule inputs"
        );
    }
    let shape = Extents::for_call(rows, fixed)?;
    let b = rows.len();
    let c = shape.candidates;
    let p = shape.pairs;
    let inputs = if fixed.is_some() {
        fixed::inputs(first, d_model, shape)?
    } else {
        stacked_inputs(rows, d_model, shape)?
    };
    let outputs = session.run(inputs).map_err(ort_error)?;
    let (_, h_out) = outputs
        .get("h_out")
        .context("missing h_out")?
        .try_extract_tensor::<f32>()
        .map_err(ort_error)?;
    let (_, cand_logits) = outputs
        .get("cand_logits")
        .context("missing cand_logits")?
        .try_extract_tensor::<f32>()
        .map_err(ort_error)?;
    let (_, pair_logits) = outputs
        .get("pair_logits")
        .context("missing pair_logits")?
        .try_extract_tensor::<f32>()
        .map_err(ort_error)?;
    let (_, scalar_pred) = outputs
        .get("scalar_pred")
        .context("missing scalar_pred")?
        .try_extract_tensor::<f32>()
        .map_err(ort_error)?;
    let (_, value) = outputs
        .get("value")
        .context("missing value")?
        .try_extract_tensor::<f32>()
        .map_err(ort_error)?;
    let slots = RECURRENT_SLOTS * d_model;
    anyhow::ensure!(
        h_out.len() == b * slots
            && cand_logits.len() == b * c
            && pair_logits.len() == b * p
            && scalar_pred.len() == b
            && value.len() == b,
        "the graph answered a call of {b} rows in other shapes"
    );
    let embeddings = match (
        outputs.get("state_emb"),
        outputs.get("cand_emb"),
        outputs.get("pair_emb"),
    ) {
        (Some(state), Some(cands), Some(pairs)) => {
            let (_, state) = state.try_extract_tensor::<f32>().map_err(ort_error)?;
            let (_, cands) = cands.try_extract_tensor::<f32>().map_err(ort_error)?;
            let (_, pairs) = pairs.try_extract_tensor::<f32>().map_err(ort_error)?;
            anyhow::ensure!(
                state.len() == b * d_model
                    && cands.len() == b * c * d_model
                    && pairs.len() == b * p * d_model,
                "the graph's embeddings answered a call of {b} rows in other shapes"
            );
            Some((state, cands, pairs))
        }
        (None, None, None) => None,
        _ => anyhow::bail!("a graph outputs all three embeddings or none"),
    };
    let confidence = match outputs.get("think_confidence") {
        Some(stated) => {
            let (_, stated) = stated.try_extract_tensor::<f32>().map_err(ort_error)?;
            anyhow::ensure!(
                stated.len() == b,
                "the graph's confidence answered a call of {b} rows in another shape"
            );
            Some(stated)
        }
        None => None,
    };
    Ok(rows
        .iter()
        .enumerate()
        .map(|(i, r)| StepOutputs {
            h_out: h_out[i * slots..(i + 1) * slots].to_vec(),
            cand_logits: output_row(cand_logits, i, c, r.candidates),
            pair_logits: output_row(pair_logits, i, p, r.pairs),
            scalar_pred: scalar_pred[i],
            value: value[i],
            embeddings: embeddings.map(|(state, cands, pairs)| StepEmbeddings4 {
                state: state[i * d_model..(i + 1) * d_model].to_vec(),
                candidates: output_row(cands, i, c * d_model, r.candidates * d_model),
                pairs: output_row(pairs, i, p * d_model, r.pairs * d_model),
            }),
            confidence: confidence.map(|stated| stated[i]),
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::{Extents, StepRow, abi, extend_padded, output_row, padded_column};
    use crate::netplay4::migraphx::SHAPE;

    fn g3_row() -> StepRow {
        let (entity_width, global_width) = abi::widths(11);
        StepRow {
            k_val: 11,
            entities: 2,
            edges: 1,
            candidates: 2,
            pairs: 1,
            entity_width,
            global_width,
            cand_width: abi::cand_width(11),
            rule_widths: Some((2, 1)),
            entity_mask: vec![true, true],
            edge_mask: vec![false],
            cand_mask: vec![true, true],
            pair_mask: vec![true],
            cand_entity: vec![0, 1],
            cand_seat: vec![-1, 0],
            ..StepRow::default()
        }
    }

    #[test]
    fn fixed_call_rejects_overflow_on_every_axis_and_wrong_rows() {
        let mut row = g3_row();
        let check = |row: &StepRow| Extents::for_call(&[row], Some(SHAPE));
        assert!(row.fits(SHAPE));
        assert_eq!(check(&row).unwrap(), SHAPE);
        assert!(Extents::for_call(&[&row, &row], Some(SHAPE)).is_err());
        for depth in [0, 3, 5, 7, 11] {
            row.k_val = depth;
            assert_eq!(check(&row).unwrap(), SHAPE);
        }
        row.k_val = 4;
        assert!(row.fits(SHAPE));
        assert!(check(&row).is_err());
        let cases = [
            StepRow {
                entities: SHAPE.entities + 1,
                ..g3_row()
            },
            StepRow {
                edges: SHAPE.edges + 1,
                ..g3_row()
            },
            StepRow {
                candidates: SHAPE.candidates + 1,
                ..g3_row()
            },
            StepRow {
                pairs: SHAPE.pairs + 1,
                ..g3_row()
            },
            StepRow {
                rule_widths: Some((SHAPE.entity_rules + 1, 1)),
                ..g3_row()
            },
            StepRow {
                rule_widths: Some((1, SHAPE.candidate_rules + 1)),
                ..g3_row()
            },
            StepRow {
                rule_widths: None,
                ..g3_row()
            },
        ];
        for case in &cases {
            assert!(!case.fits(SHAPE));
            assert!(check(case).is_err());
            assert!(Extents::for_call(&[case], None).is_ok());
        }
    }

    #[test]
    fn fixed_masks_and_references_preserve_real_slots_and_hide_padding() {
        let row = g3_row();
        let rows = [&row];
        let shape = Extents::for_call(&rows, Some(SHAPE)).unwrap();
        let entities = padded_column(&rows, shape.entities, |r| &r.entity_mask, false);
        let edges = padded_column(&rows, shape.edges, |r| &r.edge_mask, false);
        let candidates = padded_column(&rows, shape.candidates, |r| &r.cand_mask, false);
        let pairs = padded_column(&rows, shape.pairs, |r| &r.pair_mask, false);
        for (mask, length, kept) in [
            (entities, SHAPE.entities, 2),
            (edges, SHAPE.edges, 0),
            (candidates, SHAPE.candidates, 2),
            (pairs, SHAPE.pairs, 1),
        ] {
            assert_eq!(mask.len(), length);
            assert!(
                mask.iter()
                    .enumerate()
                    .all(|(i, &visible)| visible == (i < kept))
            );
        }
        let entity = padded_column(&rows, shape.candidates, |r| &r.cand_entity, -1);
        let seat = padded_column(&rows, shape.candidates, |r| &r.cand_seat, -1);
        assert_eq!(entity[..2], [0, 1]);
        assert_eq!(seat[..2], [-1, 0]);
        assert!(entity[2..].iter().chain(&seat[2..]).all(|&id| id == -1));
        let mut rules = Vec::new();
        let stride = SHAPE.entity_rules * 2;
        extend_padded(
            &mut rules,
            &[7, 1, 9, 2],
            (2, 2),
            (shape.entities, stride),
            0,
        );
        assert_eq!(rules[..2], [7, 1]);
        assert!(rules[2..stride].iter().all(|&value| value == 0));
        assert_eq!(rules[stride..stride + 2], [9, 2]);
        assert!(rules[stride + 2..].iter().all(|&value| value == 0));
    }

    #[test]
    fn logits_and_embeddings_exclude_padding_for_each_row() {
        for stride in [
            SHAPE.candidates,
            SHAPE.pairs,
            SHAPE.candidates * 640,
            SHAPE.pairs * 640,
        ] {
            let mut values = vec![f32::NAN; 2 * stride];
            values[..2].copy_from_slice(&[1.0, 2.0]);
            values[stride] = 3.0;
            assert_eq!(output_row(&values, 0, stride, 2), [1.0, 2.0]);
            assert_eq!(output_row(&values, 1, stride, 1), [3.0]);
        }
    }

    #[test]
    fn padding_keeps_rows_in_place_and_fills_the_rest() {
        let mut out = Vec::new();
        extend_padded(&mut out, &[1, 2, 3, 4], (2, 2), (3, 3), 0);
        assert_eq!(out, [1, 2, 0, 3, 4, 0, 0, 0, 0]);
        let mut same = Vec::new();
        extend_padded(&mut same, &[5, 6], (1, 2), (1, 2), -1);
        assert_eq!(same, [5, 6]);
    }
}
