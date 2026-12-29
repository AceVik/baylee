//! A repeated stack can offer thousands of distinct target IDs. When the
//! menu would overflow, score adjacent identical inputs once, then return
//! scores in exact original order. This changes their multiplicity in the
//! network's global menu statistics. It is not a full-menu parity claim.
use super::{CARD_DSL_WIDTH, EncodedCandidates4, EncodedState4, StepRow};
use crate::features4::{EntityZone4, HeadKind4};
use crate::netplay4::{BatchedNet4, StepOutputs, migraphx};
use anyhow::{Context as _, ensure};
use baylee_engine::choice::PlayerAction;

fn same<T: PartialEq>(values: &[T], width: usize, i: usize) -> bool {
    values[(i - 1) * width..i * width] == values[i * width..(i + 1) * width]
}

fn select<T: Copy>(values: &mut Vec<T>, width: usize, keep: &[usize]) {
    for (out, &i) in keep.iter().enumerate() {
        values.copy_within(i * width..(i + 1) * width, out * width);
    }
    values.truncate(keep.len() * width);
}

pub(in crate::netplay4) fn compact(
    row: &mut StepRow,
    state: &EncodedState4,
    menu: &EncodedCandidates4,
) -> anyhow::Result<Vec<usize>> {
    ensure!(
        row.k_val == 11
            && menu.head == HeadKind4::SingleChoice
            && menu.pairs.is_empty()
            && menu.candidates.len() == row.candidates
            && row.candidates > 0,
        "oversized menu is not a single target choice"
    );
    let rule_stride = 2 * row.rule_widths.context("missing rule columns")?.1;
    let mut keep = Vec::new();
    let mut slots = Vec::with_capacity(row.candidates);
    let mut previous_stack = false;
    for (i, cand) in menu.candidates.iter().enumerate() {
        let stack = matches!(&cand.action,Some(PlayerAction::ChooseTargets{objects,players}) if players.is_empty() && objects.len()==1)
            && usize::try_from(cand.entity_idx).is_ok_and(|idx| {
                state.entity_zone_ids.get(idx) == Some(&(EntityZone4::Stack as u8))
            });
        if !(stack
            && previous_stack
            && same(&row.cand_entity, 1, i)
            && same(&row.cand_seat, 1, i)
            && same(&row.cand_mask, 1, i)
            && same(&row.cand_feat, row.cand_width, i)
            && same(&row.cand_dsl, CARD_DSL_WIDTH, i)
            && same(&row.cand_rules, rule_stride, i))
        {
            keep.push(i);
        }
        slots.push(keep.len() - 1);
        previous_stack = stack;
    }
    ensure!(
        keep.len() <= migraphx::LARGE.candidates,
        "{} distinct target rows exceed the GPU limit",
        keep.len()
    );
    select(&mut row.cand_feat, row.cand_width, &keep);
    select(&mut row.cand_dsl, CARD_DSL_WIDTH, &keep);
    select(&mut row.cand_entity, 1, &keep);
    select(&mut row.cand_seat, 1, &keep);
    select(&mut row.cand_mask, 1, &keep);
    select(&mut row.cand_rules, rule_stride, &keep);
    row.candidates = keep.len();
    Ok(slots)
}

impl BatchedNet4 {
    pub(in crate::netplay4) fn run_menu(
        &self,
        mut row: StepRow,
        state: &EncodedState4,
        menu: &EncodedCandidates4,
    ) -> anyhow::Result<StepOutputs> {
        let max = if self.large_stacks() {
            migraphx::LARGE
        } else {
            migraphx::SHAPE
        };
        if row.candidates <= max.candidates || !self.fixed_rows() {
            return self.run(row);
        }
        let slots = compact(&mut row, state, menu)?;
        let count = row.candidates;
        let mut out = self.run(row)?;
        ensure!(
            out.cand_logits.len() == count,
            "unexpected target output count"
        );
        out.cand_logits = slots.iter().map(|&i| out.cand_logits[i]).collect();
        if let Some(emb) = &mut out.embeddings {
            let d = self.model.d_model;
            ensure!(
                emb.candidates.len() == count * d,
                "unexpected target embeddings"
            );
            let mut expanded = Vec::with_capacity(slots.len() * d);
            for i in slots {
                expanded.extend_from_slice(&emb.candidates[i * d..(i + 1) * d]);
            }
            emb.candidates = expanded;
        }
        Ok(out)
    }
}
