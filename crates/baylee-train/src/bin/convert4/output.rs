use super::{
    Arc, BufWriter, Compression, File, GameRef, Path, PathBuf, Step4, UNKNOWN_CARD, fs, json,
};
use anyhow::Context as _;
use baylee_train::features4::SourceKind4;
use baylee_train_ops::exploration::frame::FrameMixture;
use baylee_train_ops::tactician_labels::distill_block;
use flate2::write::ZlibEncoder;
use std::io::Write as _;

const BS4S_HEADER: &[u8; 8] = b"BS4S\x01\x00\x00\x00";
const BS4S_FOOTER_MAGIC: &[u8; 8] = b"BS4S_END";

/// One private per-game binary stream (`BS4S` v1). Its final filename is the commit marker.
pub(super) struct GameWriter {
    partial: PathBuf,
    final_path: PathBuf,
    writer: BufWriter<File>,
    data_offset: u64,
    records: u64,
    index_buf: Vec<u8>,
    bst4_buf: Vec<u8>,
    zlib_buf: Vec<u8>,
    roots: Arc<std::collections::BTreeMap<String, u32>>,
    /// The dataset's proposer table (`meta.json` `behavior_mixture.proposers`);
    /// empty without exploration.
    proposers: Arc<Vec<String>>,
}

impl GameWriter {
    pub fn new(
        root: &Path,
        validation: bool,
        id: u32,
        roots: Arc<std::collections::BTreeMap<String, u32>>,
    ) -> anyhow::Result<Self> {
        Self::in_split(root, if validation { "val" } else { "train" }, id, roots)
    }

    /// A game's stream in the dataset's split `split` (`train`, `val`, or a
    /// search-advantage dataset's twins).
    pub fn in_split(
        root: &Path,
        split: &str,
        id: u32,
        roots: Arc<std::collections::BTreeMap<String, u32>>,
    ) -> anyhow::Result<Self> {
        let dir = root.join(split);
        fs::create_dir_all(&dir)?;
        let final_path = dir.join(format!("game-{id:06}.bst4"));
        let partial = final_path.with_extension("bst4.partial");
        let mut writer = BufWriter::new(File::create(&partial)?);
        writer.write_all(BS4S_HEADER)?;

        Ok(Self {
            partial,
            final_path,
            writer,
            data_offset: 0,
            records: 0,
            index_buf: Vec::with_capacity(4096 * 32),
            bst4_buf: Vec::with_capacity(32 * 1024),
            zlib_buf: Vec::with_capacity(16 * 1024),
            roots,
            proposers: Arc::default(),
        })
    }

    /// Frames index this proposer table (`meta.json` `behavior_mixture.proposers`):
    /// a dataset of exploration records.
    #[must_use]
    pub fn with_proposers(mut self, proposers: Arc<Vec<String>>) -> Self {
        self.proposers = proposers;
        self
    }

    #[allow(
        clippy::too_many_lines,
        reason = "Contiguous little-endian BST4 binary frame layout"
    )]
    fn pack_bst4(&mut self, step: &Step4) -> anyhow::Result<()> {
        let state = &step.state;
        let n_ent = state.entity_feat.len();
        let ent_width = state.entity_feat.first().map_or(0, Vec::len);
        let ent_rule_cols = state
            .entity_rule_refs
            .iter()
            .map(Vec::len)
            .max()
            .unwrap_or(0)
            .max(1);
        let seat_width = state.seat_feat.first().map_or(0, Vec::len);
        let global_width = state.global_feat.len();
        let n_edg = state.edges.len();
        let n_cand = step.cand_feat.len();
        let cand_width = step.cand_feat.first().map_or(0, Vec::len);
        let cand_rule_cols = step
            .cand_rule_refs
            .iter()
            .map(Vec::len)
            .max()
            .unwrap_or(0)
            .max(1);
        let n_pair = step.pairs.len();
        let n_mm = step.target.multi_mask.len();
        let n_fm = step.target.free_mask.len();

        let distill = step.distill.as_ref();
        // An explored decision adds the mixture's flag bits and puts ln μ in
        // the reserved word; every other frame keeps both as they were.
        let mixture = step
            .behavior_mixture
            .as_ref()
            .map(|explored| {
                let proposer = self
                    .proposers
                    .iter()
                    .position(|name| *name == explored.proposer)
                    .with_context(|| {
                        format!("proposer {} outside the dataset's table", explored.proposer)
                    })?;
                anyhow::Ok(FrameMixture {
                    mixture_logprob: explored.mixture_logprob,
                    rule: explored.rule,
                    played: explored.played,
                    proposer: u8::try_from(proposer)?,
                })
            })
            .transpose()?;
        let flags = u32::from(step.is_decision)
            | (u32::from(step.is_terminal) << 1)
            | (u32::from(step.provenance.has_logprob) << 2)
            // Bundle distillation: the net's own answer differs from the label.
            | (u32::from(
                distill
                    .and_then(|d| d.label.as_ref())
                    .is_some_and(|label| label.n_ne_r),
            ) << 7)
            | mixture.as_ref().map_or(0, FrameMixture::flags);
        let reserved = mixture.as_ref().map_or(0, FrameMixture::word);
        let src_kind: u32 = match step.provenance.source {
            SourceKind4::Net => 0,
            SourceKind4::House => 1,
            SourceKind4::Forced => 2,
            SourceKind4::Search => 3,
            SourceKind4::External => 4,
        };

        self.bst4_buf.clear();
        self.bst4_buf.extend_from_slice(b"BST4");
        for v in [
            1_u32,
            step.game_id,
            u32::from(step.seat),
            step.step_cursor,
            u32::from(step.turn),
            flags,
            u32::from(step.head),
            u32::from(step.pending_kind),
            src_kind,
            reserved,
        ] {
            self.bst4_buf.extend_from_slice(&v.to_le_bytes());
        }
        self.bst4_buf
            .extend_from_slice(&i32::from(step.provenance.thinking_steps).to_le_bytes());
        self.bst4_buf
            .extend_from_slice(&i32::from(step.target.single_idx).to_le_bytes());
        for v in [
            step.loss_weight,
            step.target.scalar_norm,
            step.outcome,
            step.aux.turns_remaining_norm,
            step.aux.my_final_life_norm,
            step.aux.opp_min_final_life_norm,
            step.aux.next_life_delta_norm,
            step.provenance.behavior_logprob,
            step.provenance.temperature,
        ] {
            self.bst4_buf.extend_from_slice(&v.to_le_bytes());
        }
        for v in [
            n_ent as u32,
            ent_width as u32,
            ent_rule_cols as u32,
            seat_width as u32,
            global_width as u32,
            n_edg as u32,
            n_cand as u32,
            cand_width as u32,
            cand_rule_cols as u32,
            n_pair as u32,
            n_mm as u32,
            n_fm as u32,
        ] {
            self.bst4_buf.extend_from_slice(&v.to_le_bytes());
        }

        for row in &state.entity_feat {
            for &x in row {
                self.bst4_buf.extend_from_slice(&x.to_le_bytes());
            }
        }
        for i in 0..n_ent {
            let cid = state
                .entity_card_ids
                .get(i)
                .copied()
                .unwrap_or(UNKNOWN_CARD);
            self.bst4_buf.extend_from_slice(&cid.to_le_bytes());
        }
        for i in 0..n_ent {
            self.bst4_buf
                .push(state.entity_face_ids.get(i).copied().unwrap_or(0));
        }
        for i in 0..n_ent {
            let tid = state.entity_token_ids.get(i).copied().unwrap_or(0);
            self.bst4_buf.extend_from_slice(&tid.to_le_bytes());
        }
        for refs in &state.entity_rule_refs[..n_ent] {
            for col in 0..ent_rule_cols {
                if let Some(reference) = refs.get(col) {
                    let Some(&root_id) = self.roots.get(&reference.key) else {
                        anyhow::bail!(
                            "unrepresented rule {} in game {} cursor {}",
                            reference.key,
                            step.game_id,
                            step.step_cursor
                        );
                    };
                    self.bst4_buf.extend_from_slice(&root_id.to_le_bytes());
                    self.bst4_buf
                        .extend_from_slice(&u32::from(reference.role).to_le_bytes());
                } else {
                    self.bst4_buf.extend_from_slice(&0_u64.to_le_bytes());
                }
            }
        }
        for row in &state.seat_feat {
            for &x in row {
                self.bst4_buf.extend_from_slice(&x.to_le_bytes());
            }
        }
        for &x in &state.global_feat {
            self.bst4_buf.extend_from_slice(&x.to_le_bytes());
        }
        for &[src, dst, rel] in &state.edges {
            self.bst4_buf
                .extend_from_slice(&i32::from(src).to_le_bytes());
            self.bst4_buf
                .extend_from_slice(&i32::from(dst).to_le_bytes());
            self.bst4_buf
                .extend_from_slice(&i32::from(rel).to_le_bytes());
        }
        for row in &step.cand_feat {
            for &x in row {
                self.bst4_buf.extend_from_slice(&x.to_le_bytes());
            }
        }
        for i in 0..n_cand {
            let ce = step.cand_entity_idx.get(i).copied().unwrap_or(-1);
            self.bst4_buf.extend_from_slice(&ce.to_le_bytes());
        }
        for i in 0..n_cand {
            let cs = step.cand_rel_seat_idx.get(i).copied().unwrap_or(-1);
            self.bst4_buf.extend_from_slice(&cs.to_le_bytes());
        }
        for i in 0..n_cand {
            let ccid = step.cand_card_id.get(i).copied().unwrap_or(UNKNOWN_CARD);
            self.bst4_buf.extend_from_slice(&ccid.to_le_bytes());
        }
        for i in 0..n_cand {
            self.bst4_buf
                .push(step.cand_face_id.get(i).copied().unwrap_or(255));
        }
        for refs in &step.cand_rule_refs[..n_cand] {
            for col in 0..cand_rule_cols {
                if let Some(reference) = refs.get(col) {
                    let Some(&root_id) = self.roots.get(&reference.key) else {
                        anyhow::bail!(
                            "unrepresented rule {} in game {} cursor {}",
                            reference.key,
                            step.game_id,
                            step.step_cursor
                        );
                    };
                    self.bst4_buf.extend_from_slice(&root_id.to_le_bytes());
                    self.bst4_buf
                        .extend_from_slice(&u32::from(reference.role).to_le_bytes());
                } else {
                    self.bst4_buf.extend_from_slice(&0_u64.to_le_bytes());
                }
            }
        }
        for &[b_idx, a_idx] in &step.pairs {
            self.bst4_buf.extend_from_slice(&b_idx.to_le_bytes());
            self.bst4_buf.extend_from_slice(&a_idx.to_le_bytes());
        }
        self.bst4_buf.extend_from_slice(&step.target.multi_mask);
        self.bst4_buf.extend_from_slice(&step.target.free_mask);
        // Bundle distillation: a recorded seat's decision frame ends in the
        // block of its priority subtype and the groups that fired.
        if let Some(distill) = distill {
            self.bst4_buf
                .extend_from_slice(&distill_block(distill.subtype_code, distill.fired_mask));
        }
        Ok(())
    }

    pub fn push(&mut self, step: &Step4) -> anyhow::Result<()> {
        self.push_with_block(step, &[])
    }

    /// The BST4 payload `step` would be written as, without writing it: the
    /// bytes the afterstate checks compare.
    #[cfg(feature = "onnx")]
    pub fn payload(&mut self, step: &Step4) -> anyhow::Result<Vec<u8>> {
        self.pack_bst4(step)?;
        Ok(self.bst4_buf.clone())
    }

    /// [`Self::push`], the frame's payload followed by `block` (a
    /// search-advantage twin's BSA1).
    pub fn push_with_block(&mut self, step: &Step4, block: &[u8]) -> anyhow::Result<()> {
        anyhow::ensure!(
            block.is_empty() || step.distill.is_none(),
            "a frame ends in one block at most"
        );
        self.pack_bst4(step)?;
        self.bst4_buf.extend_from_slice(block);
        self.zlib_buf.clear();
        {
            let mut zenc = ZlibEncoder::new(&mut self.zlib_buf, Compression::fast());
            zenc.write_all(&self.bst4_buf)?;
            zenc.finish()?;
        }
        let idx_flags = u32::from(step.is_decision) | (u32::from(step.is_terminal) << 1);
        let mut idx_row = [0_u8; 32];
        idx_row[0..4].copy_from_slice(&step.game_id.to_le_bytes());
        idx_row[4..8].copy_from_slice(&u32::from(step.seat).to_le_bytes());
        idx_row[8..16].copy_from_slice(&u64::from(step.step_cursor).to_le_bytes());
        idx_row[16..24].copy_from_slice(&self.data_offset.to_le_bytes());
        idx_row[24..28].copy_from_slice(&(self.zlib_buf.len() as u32).to_le_bytes());
        idx_row[28..32].copy_from_slice(&idx_flags.to_le_bytes());
        self.index_buf.extend_from_slice(&idx_row);
        self.writer.write_all(&self.zlib_buf)?;
        self.data_offset += self.zlib_buf.len() as u64;
        self.records += 1;
        Ok(())
    }

    pub fn finish(mut self) -> anyhow::Result<String> {
        let index_offset = BS4S_HEADER.len() as u64 + self.data_offset;
        self.writer.write_all(&self.index_buf)?;
        self.writer.write_all(&index_offset.to_le_bytes())?;
        self.writer.write_all(&self.records.to_le_bytes())?;
        self.writer.write_all(BS4S_FOOTER_MAGIC)?;
        self.writer.flush()?;
        self.writer.get_ref().sync_all()?;
        fs::rename(self.partial, &self.final_path)?;

        Ok(self
            .final_path
            .file_name()
            .context("game filename")?
            .to_string_lossy()
            .into_owned())
    }
}

/// What a game's `ready/game-*.json` says: where it came from and what a critic
/// holds out or weighs by (decks, pilots, deck splits).
pub(super) fn ready_marker(
    game: &GameRef,
    shard: &str,
    steps: u64,
    structure_sha256: &str,
    pilots: &[String],
    result: &GameResult,
) -> serde_json::Value {
    let mut marker = json!({
        "game_id": game.game_id, "split": if game.validation { "val" } else { "train" },
        "shard": shard, "steps": steps, "structure_sha256": structure_sha256,
        "source_shard": game.shard_path, "source_offset": game.offset, "source_len": game.len,
        "replay_hashes_checked": true, "unencoded_decisions": 0,
        // Each seat's deck (`train_decks::readings`: the manifest's, else its key), by which a
        // value critic holds out whole decks; packages carry it on.
        "seated_decks": game.seated_decks,
        // Each seat's pilot class (`baylee_train::pilot`): `baylee`, `house`, `human`,
        // `unknown` or `llm:<model>@<effort>`, from the record's declared minds; for a
        // seat that declared none, from what its source implies (eval4's roles, a live
        // net seat). By which a value critic keeps a pilot's strength out of its moves.
        "seated_pilots": pilots,
        // Each seat's win share in [0, 1] as the engine's side utility gives it ([1,0] a 1v1
        // win of seat 0, [0.5,0.5] a draw, a team's win gives each ally its share).
        "seat_outcomes": result.seat_outcomes,
        // Who sat at the table (`pilot_weight::GameType`) and how the game ended for each seat
        // (`win`, `draw`, `loss`): by which the weights are reported.
        "game_type": baylee_train::convert4::pilot_weight::GameType::of_pilots(pilots).name(),
        "seat_outcome_classes": result.seat_outcomes.iter()
            .map(|share| baylee_train::convert4::pilot_weight::Outcome::of_share(*share).name())
            .collect::<Vec<_>>(),
    });
    // The deal (preset seed and format: standard, highlander, commander, custom) a critic
    // splits its folds by and reports per format.
    if let Some(deal) = &result.deal {
        marker["deal"] = deal.clone();
    }
    // `{"kept_decisions": k, "total_decisions": n, "reason": ...}`: only frames before the
    // first replay divergence were converted; packages carry the marker on.
    if let Some(cut) = &result.value_prefix {
        marker["value_prefix"] = cut.clone();
    }
    // `--value-only` with deck splits admitted: each seat's manifest split.
    if !game.seated_splits.is_empty() {
        marker["seated_splits"] = json!(game.seated_splits);
    }
    marker
}

/// What a converted game says of itself beyond its frames: for its ready marker.
pub(super) struct GameResult {
    pub seat_outcomes: Vec<f32>,
    pub deal: Option<serde_json::Value>,
    /// A record cut at a replay divergence (`--value-prefix-on-divergence`): how much was kept.
    pub value_prefix: Option<serde_json::Value>,
}

pub(super) fn publish_ready(
    root: &Path,
    game: &GameRef,
    shard: &str,
    steps: u64,
    structure_sha256: &str,
    pilots: &[String],
    result: &GameResult,
) -> anyhow::Result<()> {
    let path = root
        .join("ready")
        .join(format!("game-{:06}.json", game.game_id));
    let temporary = path.with_extension("partial");
    fs::write(
        &temporary,
        serde_json::to_vec(&ready_marker(
            game,
            shard,
            steps,
            structure_sha256,
            pilots,
            result,
        ))?,
    )?;
    fs::rename(temporary, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_train::convert4::distill_labels::{DistillFrame4, DistillFrameLabel4};
    use baylee_train_ops::tactician_labels::{NO_SUBTYPE, trailing_distill_block};
    use baylee_train_ops::trajectory::packing;

    /// The ready marker carries each seat's pilot class beside its deck, as a
    /// list per seat, and each seat's deck split only when a conversion read them.
    #[test]
    fn the_ready_marker_names_every_seats_pilot_class() {
        use baylee_train::convert4::TeamHands;
        let mut game = GameRef {
            game_id: 7,
            seat_weights: None,
            explored: false,
            producer_encoder: None,
            team_hands: TeamHands::Unknown,
            on_policy: None,
            shard_path: "run/records/w00.jsonl.gz".into(),
            offset: 10,
            len: 20,
            sidecar: None,
            search_events: None,
            distill: None,
            #[cfg(feature = "onnx")]
            search_roots: None,
            validation: false,
            shadow: None,
            llm: None,
            llm_focal_seat: None,
            deck_keys: Vec::new(),
            seated_decks: vec![Some("pool/a".into()), None],
            seated_splits: Vec::new(),
            source: "run".into(),
            pilot_fallback: baylee_train::pilot::Fallback::Live,
        };
        let pilots = ["baylee".to_owned(), "llm:gpt-6.1-terra@low".to_owned()];
        let result = GameResult {
            seat_outcomes: vec![0.0, 1.0],
            deal: Some(json!({"seed": 5, "format": "highlander"})),
            value_prefix: None,
        };
        let marker = ready_marker(&game, "g.shard", 12, "sha", &pilots, &result);
        assert_eq!(marker["seat_outcomes"], json!([0.0, 1.0]));
        assert_eq!(marker["deal"], json!({"seed": 5, "format": "highlander"}));
        assert_eq!(
            marker["seated_pilots"],
            json!(["baylee", "llm:gpt-6.1-terra@low"])
        );
        assert_eq!(marker["seated_decks"], json!(["pool/a", null]));
        assert_eq!(marker["game_id"], 7);
        assert_eq!(marker["steps"], 12);
        assert!(marker.get("seated_splits").is_none());
        assert!(marker.get("value_prefix").is_none());
        let cut = GameResult {
            value_prefix: Some(json!({"kept_decisions": 30, "total_decisions": 90, "reason": "x"})),
            ..GameResult {
                seat_outcomes: vec![1.0, 0.0],
                deal: None,
                value_prefix: None,
            }
        };
        let marker = ready_marker(&game, "g.shard", 12, "sha", &pilots, &cut);
        assert_eq!(marker["value_prefix"]["kept_decisions"], 30);
        assert_eq!(marker["value_prefix"]["total_decisions"], 90);
        assert!(marker.get("deal").is_none());
        game.seated_splits = vec![Some("train".into()), Some("test".into())];
        let marker = ready_marker(&game, "g.shard", 12, "sha", &pilots, &result);
        assert_eq!(marker["seated_splits"], json!(["train", "test"]));
    }

    /// A subset decision frame (two candidates, the first picked), packed.
    fn packed(distill: Option<DistillFrame4>) -> Vec<u8> {
        static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!(
            "bst4-distill-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let mut writer = GameWriter::new(&dir, false, 1, Arc::default()).unwrap();
        let step = Step4 {
            game_id: 1,
            seat: 0,
            step_cursor: 0,
            turn: 1,
            is_decision: true,
            loss_weight: 1.0,
            is_terminal: false,
            state: baylee_train::features4::EncodedState4::default(),
            head: 1,
            pending_kind: 0,
            cand_feat: vec![vec![0.5; 3]; 2],
            cand_entity_idx: vec![-1; 2],
            cand_rel_seat_idx: vec![-1; 2],
            cand_card_id: vec![0; 2],
            cand_face_id: vec![255; 2],
            cand_ability_idx: vec![-1; 2],
            cand_rule_refs: vec![vec![]; 2],
            pairs: vec![],
            target: baylee_train::features4::TeacherTarget4 {
                multi_mask: vec![1, 0],
                free_mask: vec![1, 1],
                ..baylee_train::features4::TeacherTarget4::default()
            },
            outcome: 0.5,
            aux: baylee_train::convert4::AuxTargets4::default(),
            provenance: baylee_train::features4::StepProvenance4::default(),
            shadow_label: None,
            llm_label: None,
            seat_input: Some(0),
            cand_classes: None,
            search_root: None,
            record_input_n: None,
            distill,
            behavior_mixture: None,
        };
        writer.pack_bst4(&step).unwrap();
        let raw = writer.bst4_buf.clone();
        drop(writer);
        let _ = fs::remove_dir_all(&dir);
        raw
    }

    fn flags(raw: &[u8]) -> u32 {
        u32::from_le_bytes(raw[24..28].try_into().unwrap())
    }

    fn frame(n_ne_r: Option<bool>, subtype_code: u8, fired_mask: u64) -> DistillFrame4 {
        DistillFrame4 {
            subtype_code,
            fired_mask,
            label: n_ne_r.map(|n_ne_r| DistillFrameLabel4 {
                label_kind: "subset".into(),
                n_ne_r,
                net_answer: baylee_train::convert4::NetAnswer4::default(),
                subtype: None,
                fired: vec![],
                played: None,
                probe: None,
            }),
        }
    }

    /// Bundle distillation marks `N ≠ R` in flags bit 7 and appends the
    /// block after the free mask, and nothing else moves: the payload is the
    /// same as without, and train-ops reads the same frame from it.
    #[test]
    fn a_distilled_frame_is_the_plain_one_with_bit_seven_and_its_block() {
        let plain = packed(None);
        assert_eq!(flags(&plain), 1);
        let plain_meta = packing::metadata(&plain).unwrap();
        assert_eq!(plain_meta["target"]["free_mask"], json!([1, 1]));
        for (distill, bit7, block) in [
            (frame(Some(true), 3, 1 << 8 | 1), true, (3, 257)),
            (frame(Some(false), NO_SUBTYPE, 0), false, (255, 0)),
            // A fallback: no label, the block says none.
            (frame(None, NO_SUBTYPE, 0), false, (255, 0)),
        ] {
            let raw = packed(Some(distill));
            assert_eq!(flags(&raw), 1 | u32::from(bit7) << 7);
            assert_eq!(raw.len(), plain.len() + 16);
            assert_eq!(raw[28..plain.len()], plain[28..]);
            assert_eq!(
                trailing_distill_block(&raw[plain.len()..]).unwrap(),
                Some(block)
            );
            assert_eq!(packing::metadata(&raw).unwrap(), plain_meta);
        }
    }
}
