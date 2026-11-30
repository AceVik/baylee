//! Optional versioned neural choice within an E10-equivalent object group.
use anyhow::{Context as _, ensure};
use baylee_core::ids::PlayerId;
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_seat::DeckList;
use baylee_view::PlayerView;
use ort::{session::Session, value::Tensor};
use std::path::Path;

use crate::features4::{
    EncodedCandidates4, SeatKnowledge4, TeacherTarget4, encode_executed_action4,
};

/// SHA-256 of the member graph admitted by the replay audit.
pub const MEMBER_GRAPH_SHA256: &str =
    "4d77a99e39bbcce8113ab7c8b5586124bf84ab4c7782aff67301e69807b21972";
const CATALOG: &str = "966c767799d8ae394a44aee4cb74a42d39ce7c0ee86c3daa77b9ecfd0d2f398f";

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
    pub(super) fn load(directory: &Path, catalog: &str) -> anyhow::Result<Self> {
        let meta: serde_json::Value =
            serde_json::from_slice(&std::fs::read(directory.join("member-head.json"))?)?;
        ensure!(
            meta["schema"] == "baylee_question_member_head_v2"
                && meta["encoder"] == 10
                && meta["row_width"] == 2
                && meta["history"] == "own_answered_question_view_v1"
                && meta["tie_break"] == "last_maximum_in_menu_order"
                && meta["catalog_semantic_sha256"] == CATALOG
                && catalog == CATALOG,
            "member head contract or catalog mismatch"
        );
        let bytes = std::fs::read(directory.join("member-wire-head.onnx"))?;
        ensure!(
            meta["onnx_sha256"] == MEMBER_GRAPH_SHA256
                && super::audit::digest(&bytes) == MEMBER_GRAPH_SHA256,
            "member graph checksum mismatch"
        );
        let session =
            Session::builder(crate::onnx::environment().map_err(|e| anyhow::anyhow!("{e}"))?)
                .map_err(|e| anyhow::anyhow!("{e}"))?
                .with_intra_threads(1)
                .map_err(|e| anyhow::anyhow!("{e}"))?
                .commit_from_memory(&bytes)
                .map_err(|e| anyhow::anyhow!("{e}"))?;
        Ok(Self {
            session,
            knowledge: None,
            choices: 0,
            ties: 0,
        })
    }

    pub(super) fn initialize(&mut self, seat: PlayerId, deck: &DeckList, seats: usize) {
        self.knowledge = Some(SeatKnowledge4::from_deck_list(seat, seats, deck));
        self.choices = 0;
        self.ties = 0;
    }

    pub(super) fn observe_question(&mut self, view: &PlayerView) -> anyhow::Result<()> {
        self.knowledge
            .as_mut()
            .context("member history is not initialized")?
            .observe(view);
        Ok(())
    }

    pub(super) fn choose(
        &mut self,
        view: &PlayerView,
        pending: &Pending,
        cands: &EncodedCandidates4,
        target: &TeacherTarget4,
    ) -> anyhow::Result<PlayerAction> {
        let group = cands
            .candidates
            .get(usize::from(target.single_idx))
            .context("member group missing")?;
        ensure!(
            group.group_object_ids.len() > 1,
            "member selection needs a group"
        );
        let knowledge = self
            .knowledge
            .as_ref()
            .context("member history is not initialized")?;
        let mut rows = Vec::new();
        let mut actions = Vec::new();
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
                    objects[0] = id
                }
                _ => anyhow::bail!("unsupported grouped member action"),
            }
            ensure!(
                pending.answer_fault(&action).is_none(),
                "member action is not offered"
            );
            ensure!(
                encode_executed_action4(cands, pending, &action)
                    .is_some_and(|encoded| encoded.single_idx == target.single_idx),
                "member action does not round-trip to group"
            );
            ensure!(!actions.contains(&action), "duplicate group member action");
            rows.extend([
                knowledge.permanent_age_turns(id) as f32 / 30.0,
                f32::from(u8::from(knowledge.entered_battlefield_this_turn(id))),
            ]);
            actions.push(action);
        }
        let scores = self.scores(rows, actions.len())?;
        let (index, tied) = greedy_member(&scores)?;
        self.choices += 1;
        self.ties += u64::from(tied);
        Ok(actions.swap_remove(index))
    }

    fn scores(&mut self, rows: Vec<f32>, count: usize) -> anyhow::Result<Vec<f32>> {
        let input = Tensor::from_array(([count, 2], rows)).map_err(|e| anyhow::anyhow!("{e}"))?;
        let outputs = self
            .session
            .run(ort::inputs!["rows" => input])
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        let (shape, scores) = outputs
            .get("score")
            .context("member score missing")?
            .try_extract_tensor::<f32>()
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        ensure!(
            **shape == [i64::try_from(count)?, 1] && scores.iter().all(|v| v.is_finite()),
            "invalid member scores"
        );
        Ok(scores.to_vec())
    }
}

fn greedy_member(scores: &[f32]) -> anyhow::Result<(usize, bool)> {
    let index = scores
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(b.1))
        .context("empty member scores")?
        .0;
    let tied = scores
        .iter()
        .filter(|score| **score == scores[index])
        .count()
        > 1;
    Ok((index, tied))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_maxima_use_last_menu_position() {
        assert_eq!(greedy_member(&[2., 1., 2.]).unwrap(), (2, true));
        assert_eq!(greedy_member(&[2., 1.]).unwrap(), (0, false));
    }

    #[test]
    #[ignore = "requires the sealed member audit and graph in BAYLEE_MEMBER_AUDIT"]
    fn archived_member_scores_permute_with_rows() -> anyhow::Result<()> {
        let root = std::path::PathBuf::from(
            std::env::var_os("BAYLEE_MEMBER_AUDIT").context("missing audited data")?,
        );
        assert!(MemberHead4::load(&root.join("head"), "incompatible").is_err());
        let mut head = MemberHead4::load(&root.join("head"), CATALOG)?;
        for (split, expected, expected_ties) in [("fit", 338, 3), ("control", 105, 0)] {
            let mut counts = (0, 0);
            let dir = root.join(split);
            let report: serde_json::Value =
                serde_json::from_slice(&std::fs::read(dir.join("report.json"))?)?;
            for game in report["exported"].as_array().unwrap() {
                let bytes = std::fs::read(dir.join(game["artifact"].as_str().unwrap()))?;
                assert_eq!(super::super::audit::digest(&bytes), game["sha256"]);
                let data: serde_json::Value = serde_json::from_slice(&bytes)?;
                for row in data["numeric_rows"].as_array().unwrap() {
                    let features: Vec<[f32; 2]> = serde_json::from_value(row["members"].clone())?;
                    let rows: Vec<_> = features
                        .iter()
                        .map(|[age, entered]| [age / 30., *entered])
                        .collect();
                    let scores =
                        head.scores(rows.iter().flatten().copied().collect(), rows.len())?;
                    let reverse =
                        head.scores(rows.iter().rev().flatten().copied().collect(), rows.len())?;
                    assert!(
                        scores
                            .iter()
                            .zip(reverse.iter().rev())
                            .all(|(a, b)| (a - b).abs() < 1e-6)
                    );
                    let (chosen, tied) = greedy_member(&scores)?;
                    if !tied {
                        assert_eq!(greedy_member(&reverse)?.0, rows.len() - 1 - chosen);
                    }
                    counts.0 += 1;
                    counts.1 += usize::from(tied);
                }
            }
            assert_eq!(counts, (expected, expected_ties));
        }
        Ok(())
    }
}
