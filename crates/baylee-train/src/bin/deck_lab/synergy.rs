//! Card affinity from the train split of a v4 deck manifest. This is a
//! co-occurrence prior for proposing packages, not evidence that a pair wins.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result, ensure};
use baylee_cards::deckgen::held_out_cards;
use baylee_cards::deckgen::strategy::{compute_deck_hash, compute_multiset};
use baylee_cards::formats::is_basic_land;
use baylee_core::ids::CardIndex;
use baylee_train::housedeck::HouseDeck;
use baylee_train::working::repo_root;
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

#[cfg(test)]
pub(crate) mod choices;
mod role;
#[cfg(test)]
pub(crate) mod zones;

const RIDGE: f64 = 8.0;
type List = BTreeMap<CardIndex, f64>;

#[derive(Deserialize)]
#[cfg_attr(test, derive(serde::Serialize))]
struct Corpus {
    held_out_every: u64,
    decks: Vec<Entry>,
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(serde::Serialize))]
struct Entry {
    id: String,
    #[cfg(test)]
    format: String,
    path: PathBuf,
    split: String,
    holdout_tier: String,
    contains_held_out_cards: bool,
    deck_hash: String,
    similarity_group_id: u64,
}

struct Registered {
    counts: BTreeMap<CardIndex, u32>,
    leaders: Vec<CardIndex>,
}

impl Corpus {
    fn check(&self) -> Result<()> {
        let mut families = BTreeMap::new();
        let mut hashes = BTreeSet::new();
        let mut paths = BTreeSet::new();
        let mut ids = BTreeSet::new();
        for deck in &self.decks {
            ensure!(
                ids.insert(&deck.id) && paths.insert(&deck.path) && hashes.insert(&deck.deck_hash),
                "duplicate manifest deck, path or hash for {}",
                deck.id
            );
            let split = families
                .entry(deck.similarity_group_id)
                .or_insert(&deck.split);
            ensure!(
                *split == &deck.split,
                "deck family crosses splits at {}",
                deck.id
            );
            let active = deck.split == "train" && deck.holdout_tier == "train_active";
            let validation = deck.split == "val" && deck.holdout_tier == "val_known_cards";
            if matches!(deck.split.as_str(), "train" | "val") || deck.holdout_tier == "train_active"
            {
                ensure!(
                    (active || validation) && !deck.contains_held_out_cards,
                    "inconsistent split, tier or holdout for {}",
                    deck.id
                );
            }
        }
        Ok(())
    }

    fn verified(&self, root: &Path, deck: &Entry) -> Result<Registered> {
        let text = fs::read_to_string(root.join(&deck.path))
            .with_context(|| format!("reading {}", deck.path.display()))?;
        self.verified_deck(&text, deck)
            .map(|(registered, _)| registered)
    }

    fn verified_deck(
        &self,
        text: &str,
        deck: &Entry,
    ) -> Result<(Registered, baylee_cards::decks::LoadedDeck)> {
        let list = HouseDeck::parse_any(&deck.id, text)?.deck;
        let main: Vec<_> = list.main.iter().map(|card| card.index).collect();
        let leaders: Vec<_> = list.commanders.iter().map(|card| card.index).collect();
        let counts = compute_multiset(&main, &leaders);
        ensure!(
            compute_deck_hash(&counts, &leaders) == deck.deck_hash,
            "deck contents changed for {}",
            deck.id
        );
        ensure!(
            held_out_cards(counts.keys().copied(), self.held_out_every).is_empty(),
            "held-out card in {}",
            deck.id
        );
        Ok((Registered { counts, leaders }, list))
    }

    fn load(&self, root: &Path, deck: &Entry) -> Result<List> {
        let Registered { counts, leaders } = self.verified(root, deck)?;
        // A guaranteed-access commander has the weight of a full playset.
        // Exclude basics. Otherwise the most predictable answer is often a land.
        Ok(counts
            .into_iter()
            .filter(|(index, _)| !is_basic_land(*index))
            .map(|(index, copies)| {
                let weight = if leaders.contains(&index) {
                    2.0
                } else {
                    f64::from(copies.min(4)).sqrt()
                };
                (index, weight)
            })
            .collect())
    }
}

#[cfg(test)]
impl Registered {
    fn main_counts(mut self) -> Result<BTreeMap<CardIndex, u32>> {
        for id in self.leaders {
            let count = self
                .counts
                .get_mut(&id)
                .context("commander missing from multiset")?;
            *count = count.checked_sub(1).context("missing commander copy")?;
        }
        self.counts.retain(|_, count| *count > 0);
        Ok(self.counts)
    }
}

#[cfg(test)]
pub(crate) struct TrainingMain {
    pub format: String,
    pub family: u64,
    pub main: BTreeMap<CardIndex, u32>,
    pub leaders: Vec<CardIndex>,
    pub deck_hash: String,
}

/// Check the split across the complete manifest before reading any list.
/// The returned manifest contains only the verified training registrations.
#[cfg(test)]
pub(crate) fn training_mains() -> Result<(Vec<TrainingMain>, Vec<u8>)> {
    let root = repo_root();
    let raw = fs::read(root.join("data/decks/manifest.v4.json"))?;
    training_only(serde_json::from_slice(&raw)?, &root)
}

#[cfg(test)]
fn training_only(mut corpus: Corpus, root: &Path) -> Result<(Vec<TrainingMain>, Vec<u8>)> {
    corpus.check()?;
    corpus
        .decks
        .retain(|d| d.split == "train" && d.holdout_tier == "train_active");
    let mut lists = Vec::with_capacity(corpus.decks.len());
    for deck in &corpus.decks {
        let registered = corpus.verified(root, deck)?;
        lists.push(TrainingMain {
            format: deck.format.clone(),
            family: deck.similarity_group_id,
            leaders: registered.leaders.clone(),
            main: registered.main_counts()?,
            deck_hash: deck.deck_hash.clone(),
        });
    }
    Ok((lists, serde_json::to_vec(&corpus)?))
}

#[derive(Default)]
struct Card {
    mass: f64,
    energy: f64,
    together: List,
}

impl Card {
    /// Center the incidence vector over decks so staples don't get credit for
    /// unrelated cards. Shrink the cosine towards zero for rare observations.
    fn norm(&self, decks: f64) -> f64 {
        (self.energy - self.mass * self.mass / decks + RIDGE).sqrt()
    }
}

#[derive(Default)]
pub(super) struct Model {
    cards: BTreeMap<CardIndex, Card>,
    roles: role::Table,
    decks: u32,
    report: Value,
}

impl Model {
    fn learn(&mut self, list: &List) {
        self.decks += 1;
        for (&a, &weight) in list {
            let card = self.cards.entry(a).or_default();
            card.mass += weight;
            card.energy += weight * weight;
            for (&b, &other) in list {
                if a != b {
                    *card.together.entry(b).or_default() += weight * other;
                }
            }
        }
    }

    pub(super) fn affinity(&self, a: CardIndex, b: CardIndex) -> f64 {
        let (Some(left), Some(right)) = (self.cards.get(&a), self.cards.get(&b)) else {
            return 0.0;
        };
        if a == b {
            return 0.0;
        }
        let count = f64::from(self.decks);
        let joint = left.together.get(&b).copied().unwrap_or_default();
        (joint - left.mass * right.mass / count) / (left.norm(count) * right.norm(count))
    }

    pub(super) fn report(&self) -> Value {
        self.report.clone()
    }

    /// Mean smoothed role lift in [-1, 1] for distinct spells. Callers must
    /// exclude identical card IDs before passing their two role masks.
    pub(super) fn role_affinity(&self, left: u32, right: u32) -> f64 {
        self.roles.score(left, right)
    }

    /// Sum the copy-weighted affinities to all remaining cards. Accumulate the
    /// sparse joint term separately from the popularity correction so the
    /// full-vocabulary validation doesn't need a dense card-by-card matrix.
    fn rank(&self, query: &List, target: CardIndex) -> Option<(u32, u32)> {
        let answer = self.cards.get(&target)?;
        let decks = f64::from(self.decks);
        let mut joint = List::new();
        let mut correction = 0.0;
        for (index, weight) in query {
            if let Some(card) = self.cards.get(index) {
                let factor = weight / card.norm(decks);
                correction += factor * card.mass / decks;
                for (&other, value) in &card.together {
                    *joint.entry(other).or_default() += value * factor;
                }
            }
        }
        let score = |index, card: &Card| {
            (joint.get(&index).copied().unwrap_or_default() - correction * card.mass)
                / card.norm(decks)
        };
        let target_score = score(target, answer);
        let mut rank = 1;
        let mut baseline = 1;
        for (&index, card) in &self.cards {
            if index != target && !query.contains_key(&index) {
                let ahead = |a: f64, b: f64| a.total_cmp(&b).then(target.cmp(&index)).is_gt();
                rank += u32::from(ahead(score(index, card), target_score));
                baseline += u32::from(ahead(card.mass, answer.mass));
            }
        }
        Some((rank, baseline))
    }
}

#[derive(Default)]
struct Ranks {
    top10: u32,
    top100: u32,
    reciprocal: f64,
}

impl Ranks {
    fn add(&mut self, rank: u32) {
        self.top10 += u32::from(rank <= 10);
        self.top100 += u32::from(rank <= 100);
        self.reciprocal += 1.0 / f64::from(rank);
    }

    fn report(&self, masked: u32) -> Value {
        json!({"hits_at_10": self.top10, "hits_at_100": self.top100,
            "mrr": (masked > 0).then(|| self.reciprocal / f64::from(masked))})
    }
}

fn validate(corpus: &Corpus, root: &Path, model: &Model) -> Result<Value> {
    let mut affinity = Ranks::default();
    let mut popularity = Ranks::default();
    let (mut decks, mut masked, mut unseen) = (0_u32, 0_u32, 0_u32);
    for deck in corpus.decks.iter().filter(|entry| entry.split == "val") {
        let mut query = corpus.load(root, deck)?;
        decks += 1;
        if query.len() < 2 {
            continue;
        }
        // Remove every copy of a single nonbasic, chosen by a stable deck-id
        // hash. Both rankings face the same seen vocabulary minus the context.
        let digest = Sha256::digest(deck.id.as_bytes());
        let pick = u32::from_le_bytes(digest[..4].try_into()?) as usize % query.len();
        let target = *query.keys().nth(pick).context("missing validation card")?;
        query.remove(&target);
        masked += 1;
        if let Some((rank, baseline)) = model.rank(&query, target) {
            affinity.add(rank);
            popularity.add(baseline);
        } else {
            // Count unknown answers as misses for both methods.
            unseen += 1;
        }
    }
    Ok(
        json!({"val_decks": decks, "masked": masked, "unseen": unseen,
        "affinity": affinity.report(masked), "popularity": popularity.report(masked)}),
    )
}

pub(super) fn train(manifest: &Path) -> Result<Model> {
    let raw = fs::read(manifest).with_context(|| format!("reading {}", manifest.display()))?;
    let corpus: Corpus = serde_json::from_slice(&raw)?;
    fit(&corpus, &raw)
}

fn fit(corpus: &Corpus, raw: &[u8]) -> Result<Model> {
    corpus.check()?;
    let root = repo_root();
    let mut model = Model::default();
    let mut roles = role::Counts::default();
    for deck in corpus.decks.iter().filter(|entry| entry.split == "train") {
        let list = corpus.load(&root, deck)?;
        roles.learn(&list)?;
        model.learn(&list);
    }
    ensure!(
        model.decks > 1 && model.cards.len() >= 2,
        "insufficient train_active deck corpus"
    );
    let pairs = model
        .cards
        .values()
        .map(|card| card.together.len())
        .sum::<usize>()
        / 2;
    model.roles = roles.table();
    model.report = json!({
        "role_affinity": roles.report(),
        "method": "copy_weighted_centered_cosine_v1", "ridge": RIDGE,
        "manifest_sha256": baylee_train_ops::files::hex(&Sha256::digest(raw)),
        "train_decks": model.decks, "vocabulary": model.cards.len(), "observed_pairs": pairs,
        "validation": validate(corpus, &root, &model)?
    });
    Ok(model)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_only_library_copies_for_the_corpus_probe() -> Result<()> {
        let [a, b, c] = [1, 2, 3].map(CardIndex::new);
        let leaders = vec![a, b];
        let counts = compute_multiset(&[b, c, c], &leaders);
        let main = Registered { counts, leaders }.main_counts()?;
        assert_eq!(main, BTreeMap::from([(b, 1), (c, 2)]));
        Ok(())
    }

    #[test]
    fn a_package_beats_the_staple_and_unseen_cards_are_neutral() {
        let [a, b, c, staple, unknown] = [1, 2, 3, 4, 5].map(CardIndex::new);
        let mut model = Model::default();
        model.learn(&List::from([(a, 2.0), (b, 1.0), (staple, 1.0)]));
        model.learn(&List::from([(c, 1.0), (staple, 1.0)]));
        model.learn(&List::from([(c, 1.0), (staple, 1.0)]));
        assert!(model.affinity(a, b) > 0.0 && model.affinity(a, b) < 1.0);
        assert!((model.affinity(a, b) - model.affinity(b, a)).abs() < 1e-12);
        assert!(model.affinity(a, c) < 0.0);
        for neutral in [a, unknown, staple] {
            assert!(model.affinity(a, neutral).abs() < 1e-12);
        }
        assert_eq!(model.rank(&List::from([(a, 2.0)]), b), Some((1, 3)));
        assert_eq!(model.rank(&List::from([(a, 2.0)]), unknown), None);
    }

    fn fixture() -> Result<Corpus> {
        let file = repo_root().join("data/decks/manifest.v4.json");
        let mut corpus: Corpus = serde_json::from_slice(&fs::read(file)?)?;
        let mut counts = BTreeMap::new();
        corpus.decks.retain(|d| {
            let count = counts.entry(d.split.clone()).or_insert(0_u32);
            *count += 1;
            *count <= 2
        });
        Ok(corpus)
    }

    #[test]
    fn screen_checks_families_before_reading_only_training_files() -> Result<()> {
        let mut corpus = fixture()?;
        for deck in corpus.decks.iter_mut().filter(|d| d.split != "train") {
            deck.path = PathBuf::from("nonexistent").join(&deck.id);
        }
        let (lists, bytes) = training_only(corpus, &repo_root())?;
        let subset: Corpus = serde_json::from_slice(&bytes)?;
        subset.check()?;
        assert_eq!(lists.len(), 2);
        assert_eq!(lists.len(), subset.decks.len());
        for (list, deck) in lists.iter().zip(&subset.decks) {
            assert_eq!(deck.split, "train");
            assert_eq!(deck.holdout_tier, "train_active");
            assert_eq!(list.deck_hash, deck.deck_hash);
        }
        let mut cross = fixture()?;
        let family = cross
            .decks
            .iter()
            .find(|d| d.split == "train")
            .unwrap()
            .similarity_group_id;
        cross
            .decks
            .iter_mut()
            .find(|d| d.split == "test")
            .unwrap()
            .similarity_group_id = family;
        assert!(training_only(cross, &repo_root()).is_err());
        Ok(())
    }

    #[test]
    fn validation_cannot_change_training_and_test_files_are_not_opened() -> Result<()> {
        let mut corpus = fixture()?;
        for deck in corpus.decks.iter_mut().filter(|d| d.split == "test") {
            deck.path = PathBuf::from("nonexistent").join(&deck.id);
        }
        let trained = fit(&corpus, &[])?;
        assert_eq!(trained.report()["train_decks"], 2);
        assert_eq!(trained.report()["validation"]["masked"], 2);
        assert!(trained.cards.keys().all(|index| !is_basic_land(*index)));
        corpus.decks.retain(|d| d.split == "train");
        let control = fit(&corpus, &[])?;
        assert_eq!(
            control.cards.keys().collect::<Vec<_>>(),
            trained.cards.keys().collect::<Vec<_>>()
        );
        for (index, card) in &trained.cards {
            assert_eq!(card.together, control.cards[index].together);
        }
        assert_eq!(
            trained.report()["role_affinity"],
            control.report()["role_affinity"]
        );
        for a in 0..24 {
            for b in 0..24 {
                let expected = control.role_affinity(1 << a, 1 << b);
                assert!((trained.role_affinity(1 << a, 1 << b) - expected).abs() < 1e-12);
            }
        }
        corpus.decks[0].deck_hash.push('0');
        assert!(fit(&corpus, &[]).is_err());
        Ok(())
    }

    #[test]
    fn held_out_flags_and_cross_split_families_fail_closed() -> Result<()> {
        let mut corpus = fixture()?;
        let family = corpus
            .decks
            .iter()
            .find(|deck| deck.split == "val")
            .unwrap()
            .similarity_group_id;
        let train = corpus
            .decks
            .iter()
            .position(|deck| deck.split == "train")
            .unwrap();
        corpus.decks[train].contains_held_out_cards = true;
        assert!(corpus.check().is_err());
        corpus.decks[train].contains_held_out_cards = false;
        corpus.decks[train].similarity_group_id = family;
        assert!(corpus.check().is_err());
        Ok(())
    }
}
