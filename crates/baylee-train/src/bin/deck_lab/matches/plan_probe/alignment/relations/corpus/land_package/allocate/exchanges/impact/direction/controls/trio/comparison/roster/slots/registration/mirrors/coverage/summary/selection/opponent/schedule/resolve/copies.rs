//! The opponent keeps the original per-copy decisions. A multiset of
//! indices alone cannot reconstruct a deck with circled colors.
use super::{BTreeMap, HIGHLANDER, LISTS, Result, TrainingMain, ensure};
use baylee_cards::{
    decks::{DeckCard, LoadedDeck},
    formats::SINGLETON_SIZE,
    print_rules, ranked,
};
use sha2::{Digest, Sha256};

pub(in super::super) enum Copies {
    Learning(BTreeMap<String, [u8; 32]>),
    Fixture,
}

fn validate(source: &TrainingMain, cards: &[DeckCard]) -> Result<()> {
    ensure!(cards.len() == SINGLETON_SIZE);
    let mut counts = BTreeMap::new();
    for copy in cards {
        let mut reference = DeckCard::plain(copy.index);
        reference.choices = copy.choices;
        ensure!(copy == &reference);
        ensure!(print_rules::validate_choices(copy.index, copy.choices).is_ok());
        *counts.entry(copy.index).or_insert(0_u32) += 1;
    }
    ensure!(counts == source.main);
    Ok(())
}

fn canonical(source: &TrainingMain, main: Vec<DeckCard>) -> Result<ranked::Registration> {
    validate(source, &main)?;
    let deck = LoadedDeck {
        name: String::new(),
        main,
        sideboard: Vec::new(),
        commanders: Vec::new(),
    };
    let [mut rows, side, leaders] =
        ranked::playable_rows(&deck).map_err(|_| anyhow::anyhow!("unreadable opponent copies"))?;
    let submit = |rows: &[String]| {
        ranked::registration(HIGHLANDER, rows, &side, &leaders)
            .map_err(|_| anyhow::anyhow!("opponent registration failed"))
    };
    let first = submit(&rows)?;
    rows.reverse();
    let second = submit(&rows)?;
    for result in [&first, &second] {
        ensure!(result.deck.commanders.is_empty() && result.deck.sideboard.is_empty());
        validate(source, &result.deck.main)?;
    }
    ensure!(first.digest == second.digest && first.deck.main == second.deck.main);
    let sorted = |mut cards: Vec<DeckCard>| {
        cards.sort_by_key(|c| (c.index, c.choices.colors().bits()));
        cards
    };
    ensure!(sorted(first.deck.main.clone()) == sorted(deck.main));
    Ok(first)
}

impl Copies {
    pub(super) fn register(
        self,
        sources: &[&TrainingMain],
    ) -> Result<(Vec<Vec<DeckCard>>, String)> {
        ensure!(sources.len() == LISTS);
        let mains = match self {
            Self::Learning(pins) => crate::synergy::choices::highlander_mains(sources, &pins)
                .map_err(|_| anyhow::anyhow!("learning copies unavailable"))?,
            Self::Fixture => {
                use super::super::super::super::super::super::super::super::super::ordered;
                sources
                    .iter()
                    .map(|d| ordered(&d.main))
                    .collect::<Result<Vec<_>>>()?
            }
        };
        ensure!(mains.len() == sources.len());
        let mut digest = Sha256::new();
        digest.update(b"baylee-deck-lab-highlander-opponents-v1\0");
        let mut libraries = Vec::new();
        for (source, main) in sources.iter().zip(mains) {
            let registration = canonical(source, main)?;
            digest.update(registration.digest);
            libraries.push(registration.deck.main);
        }
        Ok((libraries, baylee_train_ops::files::hex(&digest.finalize())))
    }
}

#[test]
fn choices_survive_registration_and_change_the_commitment() -> Result<()> {
    use baylee_core::color::{Color, ColorPair};
    use baylee_core::generated::index::{CRYPTIC_SPIRES, FOREST};
    let source = TrainingMain {
        main: [(FOREST, 99), (CRYPTIC_SPIRES, 1)].into(),
        family: 7,
        format: HIGHLANDER.into(),
        deck_hash: "example".into(),
        leaders: vec![],
    };
    let mut cards = vec![DeckCard::plain(FOREST); 100];
    assert!(canonical(&source, cards.clone()).is_err());
    cards[0] = DeckCard::plain(CRYPTIC_SPIRES);
    assert!(canonical(&source, cards.clone()).is_err());
    let [a, b, c, _, _] = Color::ALL;
    cards[0].choices.circled_colors = Some(ColorPair::new(a, b));
    let first = canonical(&source, cards.clone())?;
    assert!(first.deck.main.contains(&cards[0]));
    cards[0].choices.circled_colors = Some(ColorPair::new(a, c));
    let other = canonical(&source, cards)?;
    assert_ne!(first.digest, other.digest);
    Ok(())
}
