//! One validated G3 row. Borrow complete input buffers until the synchronous
//! ORT call returns. Only shorter axes need owned storage for padding.

use super::{
    CARD_DSL_WIDTH, Extents, Inputs, MAX_SEATS, RECURRENT_SLOTS, SEAT_FEAT_WIDTH,
    SessionInputValue, StepRow, Tensor, extend_padded, ort_error,
};
use ort::value::{PrimitiveTensorElementType, TensorRef};
use std::fmt::Debug;

fn padded<T: Copy + Debug + PrimitiveTensorElementType + 'static, const N: usize>(
    shape: [usize; N],
    values: &[T],
    used: usize,
    fill: T,
) -> anyhow::Result<SessionInputValue<'_>> {
    let stride: usize = shape[2..].iter().product();
    anyhow::ensure!(
        used <= shape[1] && values.len() == used * stride,
        "invalid MIGraphX column for shape {shape:?}"
    );
    if used == shape[1] {
        return Ok(TensorRef::from_array_view((shape, values))
            .map_err(ort_error)?
            .into());
    }
    // The width is unchanged. All active rows form one contiguous prefix.
    let len = shape[1] * stride;
    let mut buffer = Vec::with_capacity(len);
    buffer.extend_from_slice(values);
    buffer.resize(len, fill);
    Ok(Tensor::from_array((shape, buffer))
        .map_err(ort_error)?
        .into())
}

fn rules(
    shape: [usize; 4],
    values: &[i64],
    used: usize,
    width: usize,
) -> anyhow::Result<SessionInputValue<'_>> {
    if width == shape[2] {
        return padded(shape, values, used, 0);
    }
    // A narrower reference axis needs zero (node, role) pairs *inside*
    // every active row as well as after the final row.
    anyhow::ensure!(
        used <= shape[1] && width < shape[2] && values.len() == used * width * 2,
        "invalid MIGraphX rule column for shape {shape:?}"
    );
    let mut buffer = Vec::with_capacity(shape[1] * shape[2] * 2);
    extend_padded(
        &mut buffer,
        values,
        (used, width * 2),
        (shape[1], shape[2] * 2),
        0,
    );
    Ok(Tensor::from_array((shape, buffer))
        .map_err(ort_error)?
        .into())
}

#[allow(
    clippy::many_single_char_names,
    reason = "The exported graph names its axes E, M, C, P, R and Q"
)]
pub(super) fn inputs(row: &StepRow, d_model: usize, shape: Extents) -> anyhow::Result<Inputs<'_>> {
    let Extents {
        entities: e,
        edges: m,
        candidates: c,
        pairs: p,
        entity_rules: r,
        candidate_rules: q,
    } = shape;
    let (er, cr) = row
        .rule_widths
        .ok_or_else(|| anyhow::anyhow!("missing G3 rule inputs"))?;
    Ok(ort::inputs![
        "entity_feat" => padded([1, e, row.entity_width], &row.entity_feat, row.entities, 0.0)?,
        "entity_dsl" => padded([1, e, CARD_DSL_WIDTH], &row.entity_dsl, row.entities, 0.0)?,
        "entity_mask" => padded([1, e], &row.entity_mask, row.entities, false)?,
        "seat_feat" => TensorRef::from_array_view(([1, MAX_SEATS, SEAT_FEAT_WIDTH], row.seat_feat.as_slice())).map_err(ort_error)?,
        "global_feat" => TensorRef::from_array_view(([1, row.global_width], row.global_feat.as_slice())).map_err(ort_error)?,
        "edge_index" => padded([1, m, 2], &row.edge_index, row.edges, 0)?,
        "edge_type" => padded([1, m], &row.edge_type, row.edges, 0)?,
        "edge_mask" => padded([1, m], &row.edge_mask, row.edges, false)?,
        "cand_feat" => padded([1, c, row.cand_width], &row.cand_feat, row.candidates, 0.0)?,
        "cand_entity_idx" => padded([1, c], &row.cand_entity, row.candidates, -1)?,
        "cand_seat_idx" => padded([1, c], &row.cand_seat, row.candidates, -1)?,
        "cand_mask" => padded([1, c], &row.cand_mask, row.candidates, false)?,
        "pair_index" => padded([1, p, 2], &row.pair_index, row.pairs, 0)?,
        "pair_mask" => padded([1, p], &row.pair_mask, row.pairs, false)?,
        "cand_dsl" => padded([1, c, CARD_DSL_WIDTH], &row.cand_dsl, row.candidates, 0.0)?,
        "h_in" => TensorRef::from_array_view(([1, RECURRENT_SLOTS, d_model], row.h_in.as_slice())).map_err(ort_error)?,
        "thinking_steps" => Tensor::from_array(([1usize], vec![i64::from(row.k_val)])).map_err(ort_error)?,
        "entity_rules" => rules([1, e, r, 2], &row.entity_rules, row.entities, er)?,
        "cand_rules" => rules([1, c, q, 2], &row.cand_rules, row.candidates, cr)?,
    ])
}

#[cfg(test)]
mod tests;
