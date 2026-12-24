//! One clean outcome per unique start. Role scores are projections on a
//! single mirrored table, not additional observations.
use super::{Conditions, Key, Method, Plan, Result, Scope, Start, Triples, ensure};
use crate::matches::Outcome;

pub(super) mod house;
mod table;

struct Receipt<'a> {
    scope: Scope,
    id: usize,
    start: Start<'a>,
    outcome: Outcome,
}

struct Scored<'a> {
    plan: &'a Plan<'a>,
    half_points: Vec<i8>,
}

#[derive(Debug, PartialEq, Eq)]
struct TrioScore {
    baseline: [i8; 2],
    gain: [i8; 2],
    control: [i8; 2],
    gain_minus_baseline: [i8; 2],
    gain_minus_control: [i8; 2],
}

fn score<'a>(
    plan: &'a Plan<'a>,
    scope: Scope,
    conditions: &Conditions,
    rows: &Triples,
    receipts: &[Receipt<'_>],
) -> Result<Scored<'a>> {
    plan.check(scope, conditions, rows)?;
    ensure!(receipts.len() == plan.starts.len(), "wrong result count");
    let mut checked = vec![None; plan.starts.len()];
    for r in receipts {
        ensure!(
            r.scope == scope && plan.starts.get(r.id) == Some(&r.start),
            "foreign result"
        );
        r.outcome.check_trace()?;
        ensure!(
            checked[r.id].replace(&r.outcome).is_none(),
            "repeated result"
        );
    }
    ensure!(checked.iter().all(Option::is_some), "missing result");
    // Pilot::game already reports from the tested list's perspective,
    // including when it occupies the second seat.
    let half_points = checked
        .into_iter()
        .flatten()
        .map(|outcome| match outcome {
            Outcome::Win => 2,
            Outcome::Draw => 1,
            Outcome::Loss => 0,
            Outcome::AnswerCap | Outcome::Error(_) => unreachable!("checked above"),
        })
        .collect();
    Ok(Scored { plan, half_points })
}

impl Scored<'_> {
    fn trio(&self, key: (Method, Key)) -> Result<TrioScore> {
        let links = self
            .plan
            .links
            .get(&key)
            .ok_or_else(|| anyhow::anyhow!("unknown trio"))?;
        let [baseline, gain, control] = links.map(|ids| ids.map(|id| self.half_points[id]));
        Ok(TrioScore {
            baseline,
            gain,
            control,
            gain_minus_baseline: [0, 1].map(|seat| gain[seat] - baseline[seat]),
            gain_minus_control: [0, 1].map(|seat| gain[seat] - control[seat]),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::{
        DeckCard,
        tests::{SCOPE, fixture},
    };
    use super::*;
    use baylee_core::generated::index::{MOUNTAIN, PLAINS};

    // Arbitrary scores indexed by input only. No engine or policy call.
    pub(super) fn direct(main: &[DeckCard], conditions: &Conditions) -> [i8; 2] {
        let n = main.iter().filter(|c| c.index == MOUNTAIN).count();
        let m = main.iter().filter(|c| c.index == PLAINS).count();
        let a = usize::try_from(conditions.shuffle_seed % 3).unwrap();
        let b = usize::try_from(conditions.table_seed % 3).unwrap();
        let points = [0, 1, 2];
        [points[(n + a) % 3], points[(m + b) % 3]]
    }

    pub(super) fn receipts<'a>(plan: &Plan<'a>) -> Vec<Receipt<'a>> {
        plan.starts
            .iter()
            .copied()
            .enumerate()
            .map(|(id, start)| Receipt {
                scope: plan.scope,
                id,
                start,
                outcome: match direct(start.main, start.conditions)[start.seat] {
                    2 => Outcome::Win,
                    1 => Outcome::Draw,
                    _ => Outcome::Loss,
                },
            })
            .collect()
    }

    #[test]
    fn projections_match_six_direct_evaluations_per_trio() -> Result<()> {
        let (mut conditions, rows) = fixture(5)?;
        for table in [2, 3] {
            let scope = Scope { table, ..SCOPE };
            conditions.table_seed = table;
            conditions.shuffle_seed += 1;
            let plan = Plan::build(scope, &conditions, &rows)?;
            let mut input = receipts(&plan);
            input.reverse();
            let scored = score(&plan, scope, &conditions, &rows, &input)?;
            assert_eq!(scored.half_points.len(), 26);
            assert_eq!(rows.len() * 6, 144);
            for (&key, row) in &rows {
                let got = scored.trio(key)?;
                let base = direct(&row.baseline, &conditions);
                let gain = direct(&row.gain, &conditions);
                let control = direct(&row.control, &conditions);
                assert_eq!((got.baseline, got.gain, got.control), (base, gain, control));
                for seat in 0..2 {
                    assert_eq!(got.gain_minus_baseline[seat], gain[seat] - base[seat]);
                    assert_eq!(got.gain_minus_control[seat], gain[seat] - control[seat]);
                }
            }
        }
        Ok(())
    }

    #[test]
    fn no_partial_table_on_missing_dirty_or_mismatched_results() -> Result<()> {
        let (conditions, rows) = fixture(3)?;
        let plan = Plan::build(SCOPE, &conditions, &rows)?;
        let mut shuffle = conditions.clone();
        shuffle.shuffle_seed += 1;
        let mut policy = conditions.clone();
        policy.table_seed += 1;
        let mut reversed = plan.starts[0].main.to_vec();
        reversed.reverse();
        for fault in 0..10 {
            let mut input = receipts(&plan);
            match fault {
                0 => {
                    input.pop();
                }
                1 => {
                    input[0].id = input[1].id;
                    input[0].start = input[1].start;
                }
                2 => input[0].scope.list += 1,
                3 => input[0].scope.table += 1,
                4 => input[0].start.seat ^= 1,
                5 => input[0].start.conditions = &shuffle,
                6 => input[0].start.conditions = &policy,
                7 => input[0].start.main = &reversed,
                8 => input[0].outcome = Outcome::AnswerCap,
                _ => input[0].outcome = Outcome::Error("synthetic".into()),
            }
            assert!(score(&plan, SCOPE, &conditions, &rows, &input).is_err());
        }
        Ok(())
    }
}
