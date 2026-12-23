//! The card stage reads only labeled face roots. A tag under a separate
//! ability, token or identity root can be absent from every training face.
use super::{Compared, Coverage};
use crate::cardstructure::{Forest, digest, digest_bytes, labels::LABELS_VERSION};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize)]
struct LabelIndex {
    version: u32,
    catalog_sha256: String,
    faces: Vec<FaceIndex>,
}

#[derive(Deserialize)]
struct FaceIndex {
    card: u32,
    face: u32,
    root: String,
}

#[derive(Serialize)]
struct Split<'a> {
    labels_sha256: String,
    holdout_every: u32,
    train_faces: usize,
    validation_faces: usize,
    train: Coverage<'a>,
    validation: Coverage<'a>,
    train_only: Vec<&'a str>,
    validation_only: Vec<&'a str>,
    both: Vec<&'a str>,
    neither: Vec<&'a str>,
    // Positions in the exact label file. A validation face can use both
    // a symbol updated by training and one exclusive to validation.
    train_tag_faces: Vec<usize>,
    validation_only_tag_faces: Vec<usize>,
    train_single_card_tag_faces: Vec<usize>,
    train_repeated_node_faces: Vec<usize>,
}

impl Split<'_> {
    fn record_face(&mut self, forest: &Forest, row: usize, face: &FaceIndex) {
        let training = !face.card.is_multiple_of(self.holdout_every);
        let mut paths = BTreeMap::<u32, u8>::new();
        let mut stack = vec![forest.roots[&face.root]];
        let mut train_tag = false;
        let mut held_tag = false;
        let mut single_card = false;
        let mut repeated = false;
        while let Some(id) = stack.pop() {
            // A second path to a shared parent also reaches each child
            // twice. Saturate at two to bound the traversal on large DAGs.
            let visits = paths.entry(id).or_default();
            if *visits == 2 {
                continue;
            }
            *visits += 1;
            let node = &forest.nodes[id as usize];
            stack.extend(&node.children);
            let tag = forest.tags[node.tag as usize].as_str();
            if let Some(count) = self.train.by_tag.get(tag) {
                if count.roots > 0 {
                    train_tag = true;
                    single_card |= count.cards == 1;
                    repeated |= *visits == 2;
                } else {
                    held_tag = true;
                }
            }
        }
        if train_tag {
            self.train_tag_faces.push(row);
        }
        if held_tag {
            self.validation_only_tag_faces.push(row);
        }
        if training && single_card {
            self.train_single_card_tag_faces.push(row);
        }
        if training && repeated {
            self.train_repeated_node_faces.push(row);
        }
    }
}

impl Compared {
    /// Partition the face roots exactly as the `PyTorch` card stage does.
    /// Only the label index is read. Targets and model weights are not evaluated.
    ///
    /// # Errors
    /// Reject mismatched catalogs, incomplete or duplicate face indices and
    /// splits that leave either set empty.
    pub fn card_stage_coverage(
        &self,
        labels: &[u8],
        holdout_every: u32,
    ) -> Result<impl Serialize + '_> {
        ensure!(holdout_every >= 2, "invalid card holdout");
        let index: LabelIndex = serde_json::from_slice(labels)?;
        ensure!(
            index.version == LABELS_VERSION && index.catalog_sha256 == digest(&self.compiled)?,
            "labels do not match the compiled catalog"
        );
        let mut train = Vec::new();
        let mut validation = Vec::new();
        let mut seen = BTreeSet::new();
        for face in &index.faces {
            let key = face.root.as_str();
            ensure!(
                key == format!("c/{}/{}", face.card, face.face) && seen.insert(key),
                "inconsistent or duplicate face label"
            );
            let &root = self.compiled.roots.get(key).context("unknown face label")?;
            if face.card.is_multiple_of(holdout_every) {
                validation.push((key, root));
            } else {
                train.push((key, root));
            }
        }
        let expected = self
            .compiled
            .roots
            .keys()
            .filter(|k| k.starts_with("c/"))
            .count();
        ensure!(seen.len() == expected, "incomplete face labels");
        ensure!(
            !train.is_empty() && !validation.is_empty(),
            "empty card split"
        );
        let mut split = Split {
            labels_sha256: digest_bytes(labels),
            holdout_every,
            train_faces: train.len(),
            validation_faces: validation.len(),
            train: self.coverage(train),
            validation: self.coverage(validation),
            train_only: Vec::new(),
            validation_only: Vec::new(),
            both: Vec::new(),
            neither: Vec::new(),
            train_tag_faces: Vec::new(),
            validation_only_tag_faces: Vec::new(),
            train_single_card_tag_faces: Vec::new(),
            train_repeated_node_faces: Vec::new(),
        };
        for (&tag, count) in &split.train.by_tag {
            match (count.roots != 0, split.validation.by_tag[tag].roots != 0) {
                (true, true) => split.both.push(tag),
                (true, false) => split.train_only.push(tag),
                (false, true) => split.validation_only.push(tag),
                (false, false) => split.neither.push(tag),
            }
        }
        for (row, face) in index.faces.iter().enumerate() {
            split.record_face(&self.compiled, row, face);
        }
        Ok(split)
    }
}
