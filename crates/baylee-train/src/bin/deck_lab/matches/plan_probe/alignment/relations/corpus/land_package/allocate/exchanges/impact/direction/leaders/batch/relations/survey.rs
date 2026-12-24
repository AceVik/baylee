//! One opt-in descriptive pass. The independent totals are from
//! commander-decisions-01-2819571c86.log, SHA-256
//! f6d3e94002cedd0714e729d74903fafe21baacd0c8fc162b9aad8d4bcbec984b.
//! Reuse the pinned learning partition and registration checks. The
//! earlier diagnostic stays archived. No land changes are selected.
use super::super::super::super::super::super::partition;
use super::{Hits, Join, N, Relation, Result, Summary, ensure, summarize};
use crate::synergy::TrainingMain;

fn totals(hit: &Hits) -> (usize, u64, usize, usize) {
    let (places, lists, families) = hit.affected.totals();
    (hit.swaps, places, lists, families)
}

fn check_reference(s: &Summary) -> Result<()> {
    let missing = Relation::IncompleteCommand.index();
    for (name, method, swaps) in [
        ("even", &s.even, 894),
        ("pips", &s.pips, 893),
        ("frozen", &s.frozen, 894),
    ] {
        ensure!(
            totals(&method.total) == (swaps, 3941, 155, 155),
            "{name} choice totals changed"
        );
        for hits in [
            &method.earlier[missing],
            &method.later[missing],
            &method.pairs[missing][missing],
        ] {
            ensure!(
                totals(hits) == (544, 2281, 89, 89),
                "{name} incomplete command changed"
            );
        }
        // A missing commander payment affects both windows together.
        for other in (0..N).filter(|&i| i != missing) {
            ensure!(totals(&method.pairs[missing][other]) == (0, 0, 0, 0));
            ensure!(totals(&method.pairs[other][missing]) == (0, 0, 0, 0));
        }
    }
    Ok(())
}

fn report(decks: &[&TrainingMain]) -> Result<String> {
    let mut join = Join::new(decks.iter().copied())?;
    for deck in decks {
        if deck.format == "commander" {
            join.record(deck)?;
        }
    }
    let summary = summarize(&join.finish()?)?;
    check_reference(&summary)?;
    summary.render()
}

#[test]
#[ignore = "one descriptive Commander relation survey on the pinned learning partition"]
fn learning_commander_relations() -> Result<()> {
    let learn = partition::pinned()?.learn;
    let decks: Vec<_> = learn.iter().map(|(deck, _)| deck).collect();
    print!("{}", report(&decks)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use Relation::{IncompleteCommand, NoCommandGain};

    // Invented lists that reproduce only the registered denominators.
    fn synthetic() -> Summary {
        let mut s = Summary::default();
        for family in 0..225 {
            let (places, group) = match family {
                0..19 => (0, &mut s.abstained),
                19..70 => (33 + u32::from(family < 43), &mut s.forced),
                70..159 => (25 + u32::from(family < 126), &mut s.choices),
                _ => (25 + u32::from(family < 169), &mut s.choices),
            };
            group.add(family, places);
            s.all.add(family, places);
            if family < 70 {
                continue;
            }
            for (method, end) in [(&mut s.even, 179), (&mut s.pips, 178), (&mut s.frozen, 179)] {
                let (class, n) = if family < 159 {
                    (IncompleteCommand, 6 + usize::from(family < 80))
                } else {
                    (NoCommandGain, 5 + usize::from(family < end))
                };
                method.record(family, places, std::iter::repeat_n((class, class), n));
            }
        }
        s
    }

    #[test]
    fn balanced_tables_still_require_the_independent_totals() -> Result<()> {
        let mut s = synthetic();
        check_reference(&s)?;
        s.render()?;
        std::mem::swap(&mut s.even, &mut s.pips);
        s.render()?;
        assert!(check_reference(&s).is_err());
        let mut s = synthetic();
        let missing = IncompleteCommand.index();
        s.frozen.pairs[missing][missing].affected.add(70, 25);
        s.render()?;
        assert!(check_reference(&s).is_err());
        Ok(())
    }

    #[test]
    fn incomplete_on_only_one_side_is_never_allowed() {
        let m = IncompleteCommand.index();
        let n = NoCommandGain.index();
        for (i, j) in [(m, n), (n, m)] {
            let mut s = synthetic();
            s.pips.pairs[i][j].add(70, 26, 1);
            assert!(check_reference(&s).is_err());
        }
    }

    #[test]
    fn incomplete_or_duplicate_ids_fail_before_exchange_evaluation() {
        use super::super::super::reach::fixture;

        let decks = fixture();
        let mut borrowed: Vec<_> = decks.iter().collect();
        borrowed.pop();
        assert!(report(&borrowed).is_err());
        borrowed.push(&decks[0]);
        assert!(report(&borrowed).is_err());
    }
}
