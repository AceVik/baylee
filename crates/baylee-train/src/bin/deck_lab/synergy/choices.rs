//! Recover per-copy choices only for explicitly requested learning opponents.
//! The manifest hash of a deck binds counts and commanders, not its choices.
//! The caller must separately bind the resulting registrations.
use super::{BTreeMap, Corpus, Path, TrainingMain, fs, repo_root};
use anyhow::{Context as _, Result, ensure};
use baylee_cards::decks::DeckCard;
use baylee_cards::formats::HIGHLANDER;
use baylee_train_ops::files::hex;
use sha2::{Digest, Sha256};

type Pins = BTreeMap<String, [u8; 32]>;

pub(crate) fn highlander_mains(decks: &[&TrainingMain], pins: &Pins) -> Result<Vec<Vec<DeckCard>>> {
    let root = repo_root();
    let raw = fs::read(root.join("data/decks/manifest.v4.json"))?;
    ensure!(
        hex(&Sha256::digest(&raw))
            == "97892f5a86a5c1708a9bf82de040c5ae7415cec8034e81318a73e518fcb4cdf9",
        "unexpected learning manifest"
    );
    read_pinned(&root, &serde_json::from_slice(&raw)?, decks, pins)
}

fn read_pinned(
    root: &Path,
    corpus: &Corpus,
    decks: &[&TrainingMain],
    pins: &Pins,
) -> Result<Vec<Vec<DeckCard>>> {
    corpus
        .check()
        .map_err(|_| anyhow::anyhow!("invalid learning manifest"))?;
    ensure!(!decks.is_empty() && corpus.held_out_every > 0 && pins.len() == decks.len());
    let mut by_hash: BTreeMap<_, _> = corpus.decks.iter().map(|d| (&d.deck_hash, d)).collect();
    // Validate the entire request before opening even the first opponent.
    let mut requested = Vec::with_capacity(decks.len());
    for &expected in decks {
        let entry = by_hash
            .remove(&expected.deck_hash)
            .context("unknown or repeated opponent")?;
        ensure!(
            expected.format == HIGHLANDER
                && expected.leaders.is_empty()
                && entry.format == HIGHLANDER
                && entry.similarity_group_id == expected.family
                && entry.split == "train"
                && entry.holdout_tier == "train_active"
                && !entry.contains_held_out_cards,
            "ineligible opponent"
        );
        let pin = pins
            .get(&entry.deck_hash)
            .context("missing learning source digest")?;
        requested.push((entry, expected, pin));
    }
    let mut mains = Vec::with_capacity(requested.len());
    for (entry, expected, pin) in requested {
        let text = fs::read_to_string(root.join(&entry.path))?;
        let digest: [u8; 32] = Sha256::digest(&text).into();
        ensure!(digest == *pin, "opponent file changed");
        let (registered, deck) = corpus
            .verified_deck(&text, entry)
            .map_err(|_| anyhow::anyhow!("invalid opponent source"))?;
        ensure!(
            registered.leaders.is_empty() && registered.counts == expected.main,
            "opponent main changed"
        );
        let mut main: Vec<_> = deck
            .main
            .into_iter()
            .map(|copy| DeckCard {
                choices: copy.choices,
                ..DeckCard::plain(copy.index)
            })
            .collect();
        main.sort_by_key(|card| (card.index, card.choices.colors().bits()));
        mains.push(main);
    }
    Ok(mains)
}

mod tests {
    use super::super::{Entry, compute_deck_hash};
    use super::*;
    use baylee_core::generated::index::{CRYPTIC_SPIRES, FOREST, ISLAND};

    fn read(root: &Path, corpus: &Corpus, decks: &[&TrainingMain]) -> Result<Vec<Vec<DeckCard>>> {
        let mut pins = Pins::new();
        for expected in decks {
            let entry = corpus
                .decks
                .iter()
                .find(|e| e.deck_hash == expected.deck_hash)
                .context("missing fixture")?;
            pins.insert(
                entry.deck_hash.clone(),
                Sha256::digest(fs::read(root.join(&entry.path))?).into(),
            );
        }
        read_pinned(root, corpus, decks, &pins)
    }

    fn fixture() -> (Corpus, [TrainingMain; 2]) {
        let mut corpus = Corpus {
            held_out_every: u64::MAX,
            decks: Vec::new(),
        };
        let lists = [
            ("one", BTreeMap::from([(FOREST, 98), (CRYPTIC_SPIRES, 2)])),
            ("two", BTreeMap::from([(ISLAND, 100)])),
        ]
        .map(|(id, main)| {
            let deck_hash = compute_deck_hash(&main, &[]);
            corpus.decks.push(Entry {
                id: id.into(),
                path: id.into(),
                deck_hash: deck_hash.clone(),
                format: HIGHLANDER.into(),
                split: "train".into(),
                holdout_tier: "train_active".into(),
                contains_held_out_cards: false,
                similarity_group_id: 7,
            });
            TrainingMain {
                format: HIGHLANDER.into(),
                family: 7,
                main,
                leaders: vec![],
                deck_hash,
            }
        });
        (corpus, lists)
    }

    // Two copies exercise the reader, independently of singleton legality.
    const ONE: &str =
        "[deck:Test]\n98 Forest\n1 Cryptic Spires circles=WU\n1 Cryptic Spires circles=BR\n";

    #[test]
    fn choices_follow_copies_independent_of_print_and_row_order() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path();
        let (corpus, [one, two]) = fixture();
        fs::write(root.join("one"), ONE)?;
        fs::write(root.join("two"), "[deck:Second]\n100 Island\n")?;
        let original = read(root, &corpus, &[&two, &one])?;
        assert_eq!(original[0], vec![DeckCard::plain(ISLAND); 100]);
        let copies: Vec<_> = original[1]
            .iter()
            .filter(|c| c.index == CRYPTIC_SPIRES)
            .collect();
        assert!(copies.len() == 2 && copies[0].choices != copies[1].choices);
        fs::write(
            root.join("one"),
            "[deck:Test]\n1 Cryptic Spires *F* circles=BR\n1 Cryptic Spires circles=WU\n98 Forest\n",
        )?;
        assert_eq!(read(root, &corpus, &[&one])?[0], original[1]);
        fs::write(root.join("one"), ONE.replace("WU", "RG"))?;
        let stale = Pins::from([(one.deck_hash.clone(), Sha256::digest(ONE).into())]);
        assert!(read_pinned(root, &corpus, &[&one], &stale).is_err());
        assert_ne!(read(root, &corpus, &[&one])?[0], original[1]);
        Ok(())
    }

    #[test]
    fn refuse_wrong_registration_split_or_source() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path();
        let (mut corpus, [mut one, two]) = fixture();
        fs::write(root.join("one"), ONE)?;
        assert!(read(root, &corpus, &[&one]).is_ok());
        assert!(read(root, &corpus, &[&one, &two]).is_err());
        assert!(read(root, &corpus, &[&one, &one]).is_err());
        one.family += 1;
        assert!(read(root, &corpus, &[&one]).is_err());
        one.family -= 1;
        one.main.insert(FOREST, 97);
        assert!(read(root, &corpus, &[&one]).is_err());
        one.main.insert(FOREST, 98);
        corpus.held_out_every = 1;
        assert!(read(root, &corpus, &[&one]).is_err());
        corpus.held_out_every = u64::MAX;
        corpus.decks[0].format = "commander".into();
        assert!(read(root, &corpus, &[&one]).is_err());
        corpus.decks[0].format = HIGHLANDER.into();
        corpus.decks[1].split = "val".into();
        corpus.decks[1].holdout_tier = "val_known_cards".into();
        assert!(read(root, &corpus, &[&one]).is_err());
        corpus.decks[0].split = "val".into();
        corpus.decks[0].holdout_tier = "val_known_cards".into();
        assert!(read(root, &corpus, &[&one]).is_err());
        let (corpus, _) = fixture();
        for invalid in [ONE.replace(" circles=WU", ""), ONE.replace("98", "97")] {
            fs::write(root.join("one"), invalid)?;
            assert!(read(root, &corpus, &[&one]).is_err());
        }
        Ok(())
    }
}
