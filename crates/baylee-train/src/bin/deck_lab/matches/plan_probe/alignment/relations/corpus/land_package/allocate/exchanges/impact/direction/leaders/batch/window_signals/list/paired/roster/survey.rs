//! Descriptive only. No proposal is selected from the observed counts.
use super::super::super::super::super::super::super::super::super::partition;
use super::{Join, Result, TrainingMain, summary};

fn report(decks: &[&TrainingMain]) -> Result<String> {
    let mut join = Join::new(decks.iter().copied())?;
    for deck in decks {
        if deck.format == "commander" {
            join.record(deck)?;
        }
    }
    summary::summarize(&join.finish()?)?.render()
}

#[test]
#[ignore = "one Commander draw-window survey on the pinned learning partition"]
fn learning_commander_windows() -> Result<()> {
    let learn = partition::pinned()?.learn;
    let decks: Vec<_> = learn.iter().map(|(deck, _)| deck).collect();
    print!("{}", report(&decks)?);
    Ok(())
}

#[test]
fn incomplete_population_never_returns_a_report() {
    use super::super::super::super::super::reach::fixture;

    let decks = fixture();
    let mut borrowed: Vec<_> = decks.iter().collect();
    borrowed.pop();
    assert!(report(&borrowed).is_err());
    borrowed.push(&decks[0]);
    assert!(report(&borrowed).is_err());
}
