//! All tables pass admission before the first pair. Work shared by methods
//! belongs to both method totals but only once to the whole round.
use super::super::super::super::PreparedTable;
use super::{Evaluation, Method, Played, Result, Start, ensure, evaluate, preflight};
use std::collections::{BTreeMap, BTreeSet};

mod families;
mod launch;

pub(in super::super::super::super) fn paired_report(
    tables: &[PreparedTable<'_>],
    digest: &str,
) -> Result<String> {
    use super::super::{Game, Instant, both};

    let started = Instant::now();
    let round = launch::run_bound(tables, digest, |[a, b]| {
        // The plan binds both seats to the same conditions and ordered main.
        // Pairing::both returns the tested list in seat 0, then in seat 1.
        let [first, second] = both(a.conditions, a.main, false)?;
        let played = |start, game: Game| Played {
            start,
            outcome: game.outcome,
            decisions: game.decisions,
        };
        Ok([played(a, first), played(b, second)])
    })?;
    let report = round.report(started.elapsed())?;
    let revision = tables[0].conditions.rules.rules_revision;
    Ok(format!(
        "learning_highlander_paired_round rules_revision={revision} opponent_commitment={digest}\n{report}"
    ))
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Counts {
    starts: usize,
    references: usize,
    decisions: u128,
    families: usize,
}

impl Counts {
    fn add(&mut self, work: &Self) {
        self.starts += work.starts;
        self.references += work.references;
        self.decisions += work.decisions;
        self.families += work.families;
    }
}

#[derive(Default)]
struct Round {
    // Admission order, two entries per family. An absent score stays None.
    tables: Vec<Evaluation>,
    total: Counts,
    even: Counts,
    frozen: Counts,
    common_even: Counts,
    common_frozen: Counts,
}

fn check(tables: &[PreparedTable<'_>]) -> Result<()> {
    ensure!(tables.len() == 86);
    let pairs = tables.as_chunks::<2>().0;
    let mut families = BTreeSet::new();
    let mut opponents = BTreeMap::new();
    for (i, [a, b]) in pairs.iter().enumerate() {
        ensure!(a.family == b.family && families.insert(a.family));
        for (j, t) in [a, b].into_iter().enumerate() {
            let index = 2 * i + j;
            ensure!(
                t.scope.list == u64::try_from(i)? && t.scope.table == 4 + u32::try_from(index)?
            );
            ensure!(t.conditions.shuffle_seed == 519 + u64::try_from(index)?);
            let other = (i + [7, 19][j]) % pairs.len();
            ensure!(t.opponent_family == pairs[other][0].family);
            let deck = t.conditions.opponent.as_slice();
            if let Some(previous) = opponents.insert(t.opponent_family, deck) {
                ensure!(deck == previous, "opponent registration changed");
            }
            preflight(&t.plan, t.scope, t.conditions, t.rows)?;
        }
        ensure!(a.plan.links == b.plan.links && a.plan.starts.len() == b.plan.starts.len());
        for (x, y) in a.plan.starts.iter().zip(&b.plan.starts) {
            ensure!(x.seat == y.seat && x.main == y.main, "different proposals");
        }
    }
    Ok(())
}

fn evaluate_all<'a>(
    tables: &'a [PreparedTable<'a>],
    mut play: impl FnMut([Start<'a>; 2]) -> Result<[Played<'a>; 2]>,
) -> Result<Round> {
    check(tables)?;
    let mut round = Round::default();
    for (index, t) in tables.iter().enumerate() {
        let mut lengths = Vec::with_capacity(t.plan.starts.len());
        let run = evaluate(&t.plan, t.scope, t.conditions, t.rows, |pair| {
            let answers = play(pair)?;
            lengths.extend(answers.each_ref().map(|r| r.decisions));
            Ok(answers)
        })?;
        ensure!(lengths.len() == run.starts);
        round.total.references += run.references;
        round.total.starts += run.starts;
        round.total.decisions += run.decisions;
        // The preflight required a unique family and identical proposals
        // for each adjacent pair. Count the family on its first table only.
        let first = index % 2 == 0;
        round.total.families += usize::from(first && run.starts > 0);
        let both = run.even.is_some() && run.frozen.is_some();
        for (method, counts, common, scored) in [
            (
                Method::Even,
                &mut round.even,
                &mut round.common_even,
                run.even.is_some(),
            ),
            (
                Method::Frozen,
                &mut round.frozen,
                &mut round.common_frozen,
                run.frozen.is_some(),
            ),
        ] {
            let mut work = Counts::default();
            let mut used = BTreeSet::new();
            for (&(m, _), links) in &t.plan.links {
                if m == method {
                    work.references += 6;
                    used.extend(links.iter().flatten().copied());
                }
            }
            ensure!(scored != used.is_empty());
            work.families = usize::from(first && scored);
            work.starts = used.len();
            for id in used {
                work.decisions += u128::from(lengths[id]);
            }
            counts.add(&work);
            if both {
                common.add(&work);
            }
        }
        round.tables.push(run);
    }
    ensure!(round.total.references == round.even.references + round.frozen.references);
    Ok(round)
}

#[cfg(test)]
mod tests {
    use super::super::super::super::super::tests::with_synthetic_tables;
    use super::super::super::fixture;
    use super::super::{Plan, Triples, tests::synthetic};
    use super::*;

    #[test]
    fn shared_work_and_empty_tables_keep_their_positions() -> Result<()> {
        with_synthetic_tables(|tables| {
            // Keep both methods at position 1, only Even at 42.
            let (_, mut even) = fixture(5)?;
            even.retain(|&(method, _), _| method == Method::Even);
            let mut input = tables.to_vec();
            for t in &mut input[84..] {
                t.rows = &even;
                t.plan = Plan::build(t.scope, t.conditions, t.rows)?;
            }
            let mut calls = vec![];
            let round = evaluate_all(&input, |pair| {
                calls.push(pair[0].conditions.table_seed);
                Ok(synthetic(pair))
            })?;
            assert!(
                calls.into_iter().eq([6, 7, 88, 89]
                    .into_iter()
                    .flat_map(|seed| std::iter::repeat_n(seed, 13)))
            );
            assert_eq!(round.tables.len(), 86);
            for (i, run) in round.tables.iter().enumerate() {
                assert_eq!(run.even.is_some(), matches!(i / 2, 1 | 42));
                assert_eq!(run.frozen.is_some(), i / 2 == 1);
            }
            let expected = |pairs: usize, references, families| Counts {
                starts: 2 * pairs,
                references,
                decisions: (pairs as u128) << 64,
                families,
            };
            assert_eq!(round.total, expected(52, 432, 2));
            assert_eq!(round.even, expected(52, 288, 2));
            assert_eq!(round.frozen, expected(26, 144, 1));
            Ok(())
        })
    }

    #[test]
    fn late_invalid_table_blocks_all_pairs_and_last_failure_discards_the_round() -> Result<()> {
        with_synthetic_tables(|tables| {
            let empty = Triples::new();
            let mut changed = tables[85].conditions.clone();
            changed.shuffle_seed += 1;
            let mut wrong_opponent = tables[85].conditions.clone();
            wrong_opponent
                .opponent
                .clone_from(&tables[84].conditions.opponent);
            for fault in 0..8 {
                let mut input = tables.to_vec();
                match fault {
                    0 => {
                        input.pop();
                    }
                    1 => input.swap(84, 85),
                    2 => input[85].family = input[0].family,
                    3 => input[85].opponent_family = input[84].opponent_family,
                    4 => input[85].conditions = &changed,
                    5 => {
                        input[85].plan.starts.pop();
                    }
                    6 => {
                        let t = &mut input[85];
                        t.conditions = &wrong_opponent;
                        t.plan = Plan::build(t.scope, t.conditions, t.rows)?;
                    }
                    _ => {
                        let t = &mut input[85];
                        t.rows = &empty;
                        t.plan = Plan::build(t.scope, t.conditions, &empty)?;
                    }
                }
                assert!(evaluate_all(&input, |_| panic!("unexpected pair")).is_err());
            }
            let mut calls = 0;
            let failed = evaluate_all(tables, |pair| {
                calls += 1;
                ensure!(calls < 52, "last pair failed");
                Ok(synthetic(pair))
            });
            assert!(failed.is_err());
            assert_eq!(calls, 52);
            Ok(())
        })
    }
}
