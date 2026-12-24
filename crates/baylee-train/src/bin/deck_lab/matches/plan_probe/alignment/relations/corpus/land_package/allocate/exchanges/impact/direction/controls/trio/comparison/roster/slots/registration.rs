//! Synthetic Highlander registrations with reference prints. Registration
//! supplies the order. It does not establish current catalog legality.
use super::super::super::compare;
use super::super::{List, Roles};
use super::{Aligned, Counts, DeckCard, Key, Result, Roster, align, ensure, ordered};
use baylee_cards::{decks::LoadedDeck, formats, ranked};
use baylee_core::generated::index::{LIGHTNING_BOLT, SWORDS_TO_PLOWSHARES, WASTES};

mod mirrors;

fn check(deck: &LoadedDeck, expected: &Counts) -> Result<()> {
    ensure!(deck.commanders.is_empty() && deck.sideboard.is_empty());
    ensure!(deck.main.len() == formats::SINGLETON_SIZE);
    let mut counts = Counts::new();
    for copy in &deck.main {
        ensure!(copy == &DeckCard::plain(copy.index));
        *counts.entry(copy.index).or_default() += 1;
    }
    ensure!(&counts == expected);
    Ok(())
}

enum Submission {
    Accepted([Vec<DeckCard>; 2]),
    Rejected(String),
}

fn register(expected: &Counts) -> Result<[Vec<DeckCard>; 2]> {
    match reference(expected)? {
        Submission::Accepted(decks) => Ok(decks),
        Submission::Rejected(reason) => Err(anyhow::Error::msg(reason)),
    }
}

fn reference(expected: &Counts) -> Result<Submission> {
    // Only the input rows use the synthetic order. Both preparations
    // take their starting library directly from ranked::registration.
    let input = LoadedDeck {
        name: String::new(),
        main: ordered(expected)?,
        sideboard: Vec::new(),
        commanders: Vec::new(),
    };
    let [mut rows, side, leaders] = ranked::playable_rows(&input).map_err(anyhow::Error::msg)?;
    let submit = |rows: &[String]| ranked::registration(formats::HIGHLANDER, rows, &side, &leaders);
    let first = submit(&rows);
    rows.reverse();
    let (first, second) = match (first, submit(&rows)) {
        (Ok(a), Ok(b)) => (a, b),
        (Err(a), Err(b)) if a == b => return Ok(Submission::Rejected(a)),
        _ => anyhow::bail!("inconsistent registration after reversing rows"),
    };
    check(&first.deck, expected)?;
    check(&second.deck, expected)?;
    ensure!(first.digest == second.digest && first.deck.main == second.deck.main);
    Ok(Submission::Accepted([first.deck.main, second.deck.main]))
}

fn arrange(decks: &[[Vec<DeckCard>; 2]], order: usize, key: Key, refs: Roles) -> Result<Aligned> {
    let baseline = &decks[refs.baseline][order];
    let trial = |id: usize| -> Result<Vec<DeckCard>> {
        let mut cards = decks[id][order].clone();
        ensure!(align(baseline, &mut cards) == Some(formats::SINGLETON_SIZE - 1));
        Ok(cards)
    };
    let row = Aligned {
        baseline: baseline.clone(),
        gain: trial(refs.gain)?,
        control: trial(refs.control)?,
    };
    row.slot(key)?;
    Ok(row)
}

#[test]
fn same_registered_slot_for_both_exchanges_in_either_submission_order() -> Result<()> {
    for places in [3, 10] {
        let rest = Counts::from([
            (LIGHTNING_BOLT, 1),
            (SWORDS_TO_PLOWSHARES, 1),
            (WASTES, 98 - places),
        ]);
        let list = List {
            rest: &rest,
            places,
            format: formats::HIGHLANDER,
            leaders: &[],
        };
        let source = compare(&rest, places, list.format, list.leaders)?;
        let roster = Roster::build(list, &source)?;
        let decks = roster
            .decks
            .iter()
            .map(register)
            .collect::<Result<Vec<_>>>()?;
        for links in [&roster.even, &roster.frozen] {
            assert!(!links.is_empty());
            for (&key, &refs) in links {
                let a = arrange(&decks, 0, key, refs)?;
                let b = arrange(&decks, 1, key, refs)?;
                assert_eq!(a.slot(key)?, b.slot(key)?);
                assert_eq!(a.baseline, decks[refs.baseline][0]);
                assert_eq!(a.baseline, b.baseline);
                assert_eq!(a.gain, b.gain);
                assert_eq!(a.control, b.control);
            }
        }
    }
    Ok(())
}

#[test]
fn reject_wrong_registered_zone_or_multiplicity_before_alignment() -> Result<()> {
    let counts = Counts::from([(LIGHTNING_BOLT, 1), (WASTES, 99)]);
    let mut deck = ranked::registration(
        formats::HIGHLANDER,
        &["1 Lightning Bolt".into(), "99 Wastes".into()],
        &[],
        &[],
    )
    .map_err(anyhow::Error::msg)?
    .deck;
    check(&deck, &counts)?;
    deck.commanders.push(DeckCard::plain(LIGHTNING_BOLT));
    assert!(check(&deck, &counts).is_err());
    deck.commanders.clear();
    assert!(check(&deck, &Counts::from([(WASTES, 100)])).is_err());
    Ok(())
}
