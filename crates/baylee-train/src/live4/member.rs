//! Optional versioned neural choice within an E10-equivalent object group.
use anyhow::{Context as _, ensure};
use baylee_core::ids::PlayerId;
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_seat::DeckList;
use baylee_view::PlayerView;
use ort::{session::Session, value::Tensor};
use sha2::{Digest as _, Sha256};
use std::path::Path;

use crate::features4::{EncodedCandidates4, SeatKnowledge4, TeacherTarget4, encode_executed_action4};

/// A separate member policy bound to a catalog and question-only history.
pub struct MemberHead4 {
    session: Session,
    knowledge: Option<SeatKnowledge4>,
    /// Number of neural member decisions made.
    pub choices: u64,
    /// Number of those decisions with equal maximum neural scores.
    pub ties: u64,
}

impl MemberHead4 {
    /// Loads and checks the graph and its contract before a seat can start.
    ///
    /// # Errors
    /// A wrong catalog, contract, checksum or invalid ONNX graph.
    pub fn load(directory: &Path, catalog: &str) -> anyhow::Result<Self> {
        let meta: serde_json::Value = serde_json::from_slice(&std::fs::read(directory.join("member-head.json"))?)?;
        ensure!(meta["schema"] == "baylee_question_member_head_v2"
            && meta["encoder"] == 10 && meta["row_width"] == 2
            && meta["history"] == "own_answered_question_view_v1"
            && meta["catalog_semantic_sha256"] == catalog, "member head contract or catalog mismatch");
        let bytes = std::fs::read(directory.join("member-wire-head.onnx"))?;
        ensure!(meta["onnx_sha256"].as_str() == Some(&format!("{:x}", Sha256::digest(&bytes))), "member graph checksum mismatch");
        let session = Session::builder(crate::onnx::environment().map_err(|e| anyhow::anyhow!("{e}"))?)
            .map_err(|e| anyhow::anyhow!("{e}"))?
            .with_intra_threads(1).map_err(|e| anyhow::anyhow!("{e}"))?
            .commit_from_memory(&bytes).map_err(|e| anyhow::anyhow!("{e}"))?;
        Ok(Self { session, knowledge: None, choices: 0, ties: 0 })
    }

    pub(super) fn initialize(&mut self, seat: PlayerId, deck: &DeckList, seats: usize) {
        self.knowledge = Some(SeatKnowledge4::from_deck_list(seat, seats, deck));
    }

    pub(super) fn observe_question(&mut self, view: &PlayerView) -> anyhow::Result<()> {
        self.knowledge.as_mut().context("member history is not initialized")?.observe(view);
        Ok(())
    }

    pub(super) fn choose(&mut self, view: &PlayerView, pending: &Pending, cands: &EncodedCandidates4, target: &TeacherTarget4) -> anyhow::Result<PlayerAction> {
        let group = cands.candidates.get(usize::from(target.single_idx)).context("member group missing")?;
        ensure!(group.group_object_ids.len() > 1, "member selection needs a group");
        let knowledge = self.knowledge.as_ref().context("member history is not initialized")?;
        let mut rows = Vec::new();
        let mut actions = Vec::new();
        for &id in &group.group_object_ids {
            ensure!(view.battlefield.iter().any(|object| object.id == id), "member is not visible");
            let mut action = group.action.clone().context("group action missing")?;
            match &mut action {
                PlayerAction::ActivateManaAbility { source } | PlayerAction::ActivateAbility { source, .. } => *source = id,
                PlayerAction::ChooseObjects { objects } if objects.len() == 1 => objects[0] = id,
                PlayerAction::ChooseTargets { objects, players } if objects.len() == 1 && players.is_empty() => objects[0] = id,
                _ => anyhow::bail!("unsupported grouped member action"),
            }
            ensure!(pending.answer_fault(&action).is_none(), "member action is not offered");
            ensure!(encode_executed_action4(cands, pending, &action).is_some_and(|encoded| encoded.single_idx == target.single_idx), "member action does not round-trip to group");
            ensure!(!actions.contains(&action), "duplicate group member action");
            rows.extend([knowledge.permanent_age_turns(id) as f32 / 30.0, f32::from(u8::from(knowledge.entered_battlefield_this_turn(id)))]);
            actions.push(action);
        }
        let input = Tensor::from_array(([actions.len(), 2], rows)).map_err(|e| anyhow::anyhow!("{e}"))?;
        let outputs = self.session.run(ort::inputs!["rows" => input]).map_err(|e| anyhow::anyhow!("{e}"))?;
        let (_, scores) = outputs["score"].try_extract_tensor::<f32>().map_err(|e| anyhow::anyhow!("{e}"))?;
        ensure!(scores.len() == actions.len() && scores.iter().all(|v| v.is_finite()), "invalid member scores");
        let index = scores.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).context("empty member scores")?.0;
        let tied = scores.iter().filter(|score| **score == scores[index]).count() > 1;
        self.choices += 1;
        self.ties += u64::from(tied);
        Ok(actions.swap_remove(index))
    }
}
