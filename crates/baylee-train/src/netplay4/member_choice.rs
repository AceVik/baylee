//! A second neural readout inside one selected, represented object group.
use super::NetPlayer4;
use crate::features4::{
    EncodedCandidates4, EncodedState4, TeacherTarget4, encode_executed_action4,
};
use anyhow::{Context as _, ensure};
use baylee_core::ids::ObjectId;
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_view::PlayerView;
use std::collections::BTreeMap;

pub(crate) fn legal_members(
    view: &PlayerView,
    pending: &Pending,
    candidates: &EncodedCandidates4,
    target: &TeacherTarget4,
) -> anyhow::Result<Vec<(ObjectId, PlayerAction)>> {
    let group = candidates
        .candidates
        .get(usize::from(target.single_idx))
        .context("missing group candidate")?;
    ensure!(
        group.group_object_ids.len() > 1,
        "member selection needs a group"
    );
    let mut members = Vec::new();
    for &id in &group.group_object_ids {
        ensure!(
            view.battlefield.iter().any(|object| object.id == id),
            "member is not visible"
        );
        let mut action = group.action.clone().context("group action missing")?;
        match &mut action {
            PlayerAction::ActivateManaAbility { source }
            | PlayerAction::ActivateAbility { source, .. } => *source = id,
            PlayerAction::ChooseObjects { objects } if objects.len() == 1 => objects[0] = id,
            PlayerAction::ChooseTargets { objects, players }
                if objects.len() == 1 && players.is_empty() =>
            {
                objects[0] = id;
            }
            _ => anyhow::bail!("unsupported grouped member action"),
        }
        ensure!(
            pending.answer_fault(&action).is_none(),
            "member action is not offered"
        );
        ensure!(
            encode_executed_action4(candidates, pending, &action)
                .is_some_and(|encoded| encoded.single_idx == target.single_idx),
            "member action does not round-trip to group"
        );
        ensure!(
            !members.iter().any(|(_, known)| known == &action),
            "duplicate group member action"
        );
        members.push((id, action));
    }
    Ok(members)
}

impl NetPlayer4 {
    /// Keep the group the original readout picked. Rescore that readout with
    /// each member's own known battlefield age, at the same memory and depth.
    pub(crate) fn select_strict_member(
        &mut self,
        mut state: EncodedState4,
        candidates: &EncodedCandidates4,
        view: &PlayerView,
        pending: &Pending,
        target: &TeacherTarget4,
    ) -> anyhow::Result<PlayerAction> {
        ensure!(
            matches!(self.encoder_version, 10 | 11) && self.last_depth != 0,
            "member readout requires a deciding E10 or E11 net"
        );
        let members = legal_members(view, pending, candidates, target)?;
        let index = usize::from(target.single_idx);
        let entity = usize::try_from(candidates.candidates[index].entity_idx)
            .context("group without an entity")?;
        let seat = view.seat.get();
        let knowledge = self
            .knowledge
            .get(&seat)
            .context("missing own observation history")?;
        let h_in = self
            .h_states
            .get(&seat)
            .context("missing own recurrent state")?
            .clone();
        let facts: Vec<_> = members
            .iter()
            .map(|(id, _)| {
                (
                    knowledge.permanent_age_turns(*id),
                    knowledge.entered_battlefield_this_turn(*id),
                )
            })
            .collect();
        let mut scores = BTreeMap::new();
        let mut best: Option<(f32, PlayerAction)> = None;
        for ((_, action), fact) in members.into_iter().zip(facts) {
            let score = if let Some(&known) = scores.get(&fact) {
                known
            } else {
                let row = state
                    .entity_feat
                    .get_mut(entity)
                    .context("missing group entity")?;
                #[allow(clippy::cast_precision_loss)] // a permanent's age in turns is small
                {
                    row[125] = fact.0 as f32;
                }
                row[126] = f32::from(u8::from(fact.1));
                let logits = self
                    .run_onnx_step(&state, candidates, &h_in, self.last_depth)?
                    .cand_logits;
                let score = *logits
                    .get(index)
                    .filter(|value| value.is_finite())
                    .context("missing finite member logit")?;
                scores.insert(fact, score);
                score
            };
            if best.as_ref().is_none_or(|(prior, _)| score >= *prior) {
                best = Some((score, action));
            }
        }
        best.map(|(_, action)| action).context("empty member menu")
    }
}
