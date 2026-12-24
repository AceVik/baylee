//! One callback per distinct mirrored pair. Only a complete table has scores.
use super::super::{Scope, table::TableScore};
use super::{
    Conditions, Method, Outcome, Plan, Receipt, Result, Start, Triples, ensure, paired_starts,
    score,
};

mod round;
pub(in super::super::super) use round::paired_report;

struct Played<'a> {
    start: Start<'a>,
    outcome: Outcome,
    decisions: u64,
}

struct Evaluation {
    starts: usize,
    references: usize,
    decisions: u128,
    even: Option<TableScore>,
    frozen: Option<TableScore>,
}

fn preflight<'a>(
    plan: &'a Plan<'a>,
    scope: Scope,
    conditions: &Conditions,
    rows: &Triples,
) -> Result<(&'a [[Start<'a>; 2]], usize)> {
    plan.check(scope, conditions, rows)?;
    let pairs = paired_starts(plan)?;
    // Even a consistent permutation of starts and links would change the
    // execution order. Plan::build assigns IDs in first-reference order.
    let mut next = 0;
    for &id in plan.links.values().flatten().flatten() {
        ensure!(id <= next, "starts out of order");
        if id == next {
            next += 1;
        }
    }
    ensure!(next == plan.starts.len());
    let references = rows
        .len()
        .checked_mul(6)
        .ok_or_else(|| anyhow::anyhow!("too many roles"))?;
    Ok((pairs, references))
}

fn evaluate<'a>(
    plan: &'a Plan<'a>,
    scope: Scope,
    conditions: &Conditions,
    rows: &Triples,
    mut play: impl FnMut([Start<'a>; 2]) -> Result<[Played<'a>; 2]>,
) -> Result<Evaluation> {
    let (pairs, references) = preflight(plan, scope, conditions, rows)?;
    let mut receipts = Vec::with_capacity(plan.starts.len());
    let mut decisions = 0u128;
    for &pair in pairs {
        let results = play(pair).map_err(|_| anyhow::anyhow!("mirror pair failed"))?;
        for (start, result) in pair.into_iter().zip(results) {
            ensure!(start == result.start, "wrong mirror start or seat");
            result
                .outcome
                .check_trace()
                .map_err(|_| anyhow::anyhow!("unclean mirror result"))?;
            decisions += u128::from(result.decisions);
            receipts.push(Receipt {
                scope,
                id: receipts.len(),
                start,
                outcome: result.outcome,
            });
        }
    }
    let scored = score(plan, scope, conditions, rows, &receipts)?;
    Ok(Evaluation {
        starts: receipts.len(),
        references,
        decisions,
        even: scored.table(Method::Even)?,
        frozen: scored.table(Method::Frozen)?,
    })
}

#[cfg(test)]
mod tests {
    use super::super::super::tests::{direct, receipts};
    use super::super::{SCOPE, fixture};
    use super::*;

    pub(super) fn synthetic(pair: [Start<'_>; 2]) -> [Played<'_>; 2] {
        pair.map(|start| Played {
            start,
            outcome: match direct(start.main, start.conditions)[start.seat] {
                2 => Outcome::Win,
                1 => Outcome::Draw,
                _ => Outcome::Loss,
            },
            decisions: if start.seat == 0 { u64::MAX } else { 1 },
        })
    }

    #[test]
    fn shared_pairs_supply_all_scores_and_both_histograms_once() -> Result<()> {
        let (conditions, mut rows) = fixture(5)?;
        for methods in [2, 1, 0] {
            rows.retain(|&(method, _), _| methods == 2 || methods == 1 && method == Method::Even);
            let plan = Plan::build(SCOPE, &conditions, &rows)?;
            let mut seen = Vec::new();
            let run = evaluate(&plan, SCOPE, &conditions, &rows, |pair| {
                seen.extend(pair);
                Ok(synthetic(pair))
            })?;
            assert!(seen.iter().eq(&plan.starts));
            assert_eq!(run.references, 72 * methods);
            let calls = if methods == 0 { 0 } else { 13 };
            assert_eq!(run.starts, 2 * calls);
            assert_eq!(run.decisions, (calls as u128) << 64);
            // The independently indexed receipts reconstruct every field,
            // including the two histograms and both cancellation counts.
            let expected = score(&plan, SCOPE, &conditions, &rows, &receipts(&plan))?;
            assert_eq!(run.even, expected.table(Method::Even)?);
            assert_eq!(run.frozen, expected.table(Method::Frozen)?);
            assert_eq!(run.even.is_some(), methods > 0);
            assert_eq!(run.frozen.is_some(), methods == 2);
        }
        Ok(())
    }

    #[test]
    fn reject_reordered_plans_before_calling_and_stop_on_first_bad_pair() -> Result<()> {
        let (conditions, rows) = fixture(5)?;
        let plan = Plan::build(SCOPE, &conditions, &rows)?;
        for bit in [1, 2] {
            let mut changed = plan.clone();
            for i in 0..4 {
                changed.starts[i] = plan.starts[i ^ bit];
            }
            for id in changed.links.values_mut().flatten().flatten() {
                if *id < 4 {
                    *id ^= bit;
                }
            }
            changed.check(SCOPE, &conditions, &rows)?;
            assert!(
                evaluate(&changed, SCOPE, &conditions, &rows, |_| panic!(
                    "unexpected pair"
                ))
                .is_err()
            );
        }
        for fault in 0..5 {
            let mut calls = 0;
            let run = evaluate(&plan, SCOPE, &conditions, &rows, |pair| {
                calls += 1;
                let mut results = synthetic(pair);
                if calls == 2 {
                    match fault {
                        0 => anyhow::bail!("synthetic pair failure"),
                        1 => results[0].outcome = Outcome::AnswerCap,
                        2 => results[1].outcome = Outcome::Error("synthetic".into()),
                        3 => results.swap(0, 1),
                        _ => results[1].start = plan.starts[1],
                    }
                }
                Ok(results)
            });
            assert!(run.is_err());
            assert_eq!(calls, 2);
        }
        Ok(())
    }
}
