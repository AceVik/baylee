//! Independent check of the counts fixed by `learning_highlander_bound_starts`.
//! The commitment comes from the same `with_learning_tables` callback as the
//! prepared tables. No callback receives a game until both passes match.
use super::{BTreeSet, Method, Played, PreparedTable, Result, Round, Start, ensure, evaluate_all};

const OPPONENTS: &str = "3a7ee5234b1ccb2a3101eacb3dce905e186e0a7b17e6f815a7ab87e8567ba14f";

fn check_pass(tables: &[PreparedTable<'_>], offset: usize) -> Result<()> {
    let mut families = BTreeSet::new();
    let mut even = BTreeSet::new();
    let mut frozen = BTreeSet::new();
    let mut proposals = [0usize; 2];
    let (mut occupied, mut starts, mut references) = (0, 0, 0);
    for t in tables.iter().skip(offset).step_by(2) {
        ensure!(families.insert(t.family));
        occupied += usize::from(!t.rows.is_empty());
        starts += t.plan.starts.len();
        references += t.plan.links.values().flatten().flatten().count();
        for &(method, _) in t.rows.keys() {
            match method {
                Method::Even => {
                    even.insert(t.family);
                    proposals[0] += 1;
                }
                Method::Frozen => {
                    frozen.insert(t.family);
                    proposals[1] += 1;
                }
            }
        }
    }
    ensure!(families.len() == 43 && occupied == 17);
    ensure!(even.len() == 17 && frozen.len() == 10 && even.intersection(&frozen).count() == 10);
    ensure!(proposals == [126, 37] && starts == 446 && references == 978);
    Ok(())
}

pub(super) fn run_bound<'a>(
    tables: &'a [PreparedTable<'a>],
    digest: &str,
    play: impl FnMut([Start<'a>; 2]) -> Result<[Played<'a>; 2]>,
) -> Result<Round> {
    ensure!(digest == OPPONENTS, "original Highlander opponents changed");
    ensure!(tables.len() == 86);
    check_pass(tables, 0)?;
    check_pass(tables, 1)?;
    // evaluate_all also checks identities, registrations, links and both
    // seats of every start on all tables before invoking play.
    let round = evaluate_all(tables, play)?;
    complete(&round)?;
    Ok(round)
}

pub(super) fn complete(round: &Round) -> Result<()> {
    ensure!(round.tables.len() == 86 && round.tables.iter().filter(|r| r.starts > 0).count() == 34);
    ensure!(
        (
            round.total.families,
            round.even.families,
            round.frozen.families
        ) == (17, 17, 10)
    );
    ensure!(round.total.starts == 892 && round.total.references == 1956);
    ensure!(round.even.references == 12 * 126 && round.frozen.references == 12 * 37);
    ensure!(round.common_even.families == 10 && round.common_frozen == round.frozen);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::super::super::super::super::{
        Aligned, DeckCard, tests::with_synthetic_tables,
    };
    use super::super::super::{Outcome, Plan, Triples, tests::synthetic};
    use super::*;
    use baylee_core::generated::index::{FOREST, ISLAND, MOUNTAIN, PLAINS, SWAMP, WASTES};
    use std::time::Duration;

    fn check_report(round: &mut Round) -> Result<()> {
        let elapsed = Duration::from_micros(1234);
        let report = round.report(elapsed)?;
        let lines: Vec<_> = report.lines().collect();
        assert_eq!(lines.len(), 15);
        assert_eq!(
            lines[0],
            format!(
                "tables=86 occupied=34 families=43 reached=17 shared_families=10 unique_starts=892 seat_references=1956 decisions={} elapsed_us=1234",
                446u128 << 64
            )
        );
        assert!(lines[2].starts_with("reached\tEven\t17\t126\t892\t1512\t"));
        assert!(lines[4].starts_with("common\tEven\t10\t77\t528\t924\t"));
        // The four-key Frozen families have nine distinct mains per table,
        // the three-key families seven. The two groups have different weights
        // per proposal. Their family means use 2 * lcm(16, 12) * 10.
        for (support, row, delta) in [("reached", 3, 9), ("common", 5, 13)] {
            assert_eq!(
                lines[row],
                format!(
                    "{support}\tFrozen\t10\t37\t336\t444\t{}\t152\t150\t150",
                    168u128 << 64
                )
            );
            assert_eq!(
                lines[delta],
                format!("{support}\tFrozen\tgain_minus_baseline\t-2\t-6\t960\t7\t3\t0\t0")
            );
            assert_eq!(
                lines[delta + 1],
                format!("{support}\tFrozen\tgain_minus_control\t0\t0\t960\t3\t4\t0\t3")
            );
        }
        round.total.decisions -= 1;
        assert!(round.report(elapsed).is_err());
        round.total.decisions += 1;
        let saved = round.tables[19].frozen.take();
        assert!(round.report(elapsed).is_err());
        round.tables[19].frozen = saved;
        let last = round.tables.pop().unwrap();
        assert!(round.report(elapsed).is_err());
        round.tables.push(last);
        assert_eq!(round.report(elapsed)?, report);
        Ok(())
    }

    // Reproduce only the dimensions of the fixed experiment with synthetic
    // basic lands. Each of the first two lists has 14 distinct ordered mains,
    // the next fifteen have 13. Frozen reuses a subset of the Even keys.
    fn rows(i: usize) -> Triples {
        let mut rows = Triples::new();
        if i >= 17 {
            return rows;
        }
        let lands = [FOREST, ISLAND, MOUNTAIN, PLAINS, SWAMP];
        let mut base = vec![DeckCard::plain(WASTES); 95];
        base.extend(lands.map(DeckCard::plain));
        let keys = [
            (FOREST, ISLAND, MOUNTAIN),
            (FOREST, PLAINS, SWAMP),
            (ISLAND, FOREST, MOUNTAIN),
            (ISLAND, PLAINS, SWAMP),
            (MOUNTAIN, FOREST, ISLAND),
            if i < 2 {
                (MOUNTAIN, FOREST, PLAINS)
            } else {
                (MOUNTAIN, PLAINS, SWAMP)
            },
            if i < 2 {
                (PLAINS, FOREST, ISLAND)
            } else {
                (FOREST, ISLAND, PLAINS)
            },
            (FOREST, MOUNTAIN, SWAMP),
        ];
        let count = 7 + usize::from(i < 7);
        let shared = if i < 10 { 3 + usize::from(i < 7) } else { 0 };
        for (method, n) in [(Method::Even, count), (Method::Frozen, shared)] {
            for &(donor, gain, control) in &keys[..n] {
                let exchange = |target| {
                    let mut trial = base.clone();
                    let at = trial.iter().position(|c| c.index == donor).unwrap();
                    trial[at] = DeckCard::plain(target);
                    trial
                };
                rows.insert(
                    (method, (donor, gain, control)),
                    Aligned {
                        baseline: base.clone(),
                        gain: exchange(gain),
                        control: exchange(control),
                    },
                );
            }
        }
        rows
    }

    #[test]
    fn exact_shape_and_commitment_are_required_before_any_callback() -> Result<()> {
        with_synthetic_tables(|tables| {
            let lists: Vec<_> = (0..43).map(rows).collect();
            let mut input = tables.to_vec();
            for (index, t) in input.iter_mut().enumerate() {
                t.rows = &lists[index / 2];
                t.plan = Plan::build(t.scope, t.conditions, t.rows)?;
            }
            // A synthetic token exercises the equality check. These toy
            // opponents are never supplied to an engine or a learning run.
            let mut calls = 0;
            let mut round = run_bound(&input, OPPONENTS, |pair| {
                calls += 1;
                Ok(synthetic(pair))
            })?;
            assert_eq!(calls, 446);
            assert_eq!(round.total.decisions, 446u128 << 64);
            check_report(&mut round)?;
            assert!(
                run_bound(&input, &OPPONENTS.to_uppercase(), |_| panic!(
                    "unexpected pair"
                ))
                .is_err()
            );
            for fault in 0..5 {
                let mut changed = input.clone();
                match fault {
                    0 => changed[85].family = input[1].family,
                    1 => {
                        changed[33].plan.starts.pop();
                    }
                    2 => {
                        changed[33].plan.links.pop_last();
                    }
                    3 => changed[33].rows = &lists[0],
                    _ => changed[85].scope.table -= 1,
                }
                assert!(run_bound(&changed, OPPONENTS, |_| panic!("unexpected pair")).is_err());
            }
            for missing in [true, false] {
                let mut calls = 0;
                let run = run_bound(&input, OPPONENTS, |pair| {
                    calls += 1;
                    let mut answers = synthetic(pair);
                    if calls == 446 {
                        ensure!(!missing, "missing final pair");
                        answers[1].outcome = Outcome::AnswerCap;
                    }
                    Ok(answers)
                });
                assert!(run.is_err());
                assert_eq!(calls, 446);
            }
            Ok(())
        })
    }
}
