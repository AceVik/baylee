//! Only prepared training cases can supply the optimizer. Keep family
//! grouping and external target indices out of the option scorer.
use super::super::super::super::{
    super::{super::survey::Support, partition},
    Partition, coverage,
};
use super::super::{super::encode_trial, normalized, score};
use super::{BTreeMap, Families, Result, Stats, ensure, newton, observation};

mod tests;

struct Case {
    rows: Vec<[f64; 2]>,
    target: usize,
}

struct Registration {
    family: u64,
    cases: Vec<Case>,
}

struct Training {
    lists: Vec<Registration>,
}

impl Training {
    fn fit(&self) -> Result<newton::Fit> {
        newton::optimize(|weights| self.objective(weights))
    }

    fn objective(&self, weights: [f64; 2]) -> Result<Stats> {
        let mut families = Families::default();
        for list in &self.lists {
            let mut cases = Vec::with_capacity(list.cases.len());
            for case in &list.cases {
                let p = score(case.rows.as_slice(), weights)?;
                cases.push(observation(&p, case.target)?);
            }
            families.record(list.family, &cases)?;
        }
        families.mean()
    }
}

#[derive(Default)]
struct Inventory {
    total: Support,
    distinct: Support,
    options: usize,
}

struct Prepared {
    training: Training,
    reports: BTreeMap<String, Inventory>,
}

fn prepare(split: &Partition) -> Result<Prepared> {
    let mut lists = Vec::new();
    let mut reports = BTreeMap::<String, Inventory>::new();
    let census = coverage::learning_only(split, |deck, ready| {
        let mut cases = Vec::with_capacity(ready.len());
        let mut distinct = 0;
        let mut options = 0;
        for trial in ready {
            let (input, count, target) = encode_trial(deck, trial)?;
            let rows = normalized(&input, count)?;
            ensure!(target < rows.len());
            // Features are nonnegative ratios of counts with a shared denominator.
            let first = rows[0].map(f64::to_bits);
            distinct += usize::from(rows.iter().any(|row| row.map(f64::to_bits) != first));
            options += rows.len();
            cases.push(Case { rows, target });
        }
        for key in ["all", deck.format.as_str()] {
            let inventory = reports.entry(key.to_owned()).or_default();
            inventory.total.record(cases.len(), deck.family);
            inventory.distinct.record(distinct, deck.family);
            inventory.options += options;
        }
        if !cases.is_empty() {
            lists.push(Registration {
                family: deck.family,
                cases,
            });
        }
        Ok(())
    })?;
    ensure!(reports.keys().eq(census.keys()));
    for (name, report) in &reports {
        ensure!((report.total.totals(), report.options) == census[name][0].ready());
        ensure!(census[name][1].ready() == ((0, 0, 0), 0));
    }
    Ok(Prepared {
        training: Training { lists },
        reports,
    })
}

fn verified_learning_set() -> Result<Prepared> {
    let prepared = prepare(&partition::pinned()?)?;
    // Independent coverage from the common-axis diagnostic, per READY row.
    let distinct = [
        (1557, 124, 124),
        (1279, 67, 67),
        (58, 29, 29),
        (220, 28, 28),
        (0, 0, 0),
    ];
    ensure!(prepared.reports.len() == coverage::READY.len());
    for ((name, [pin, _]), contrast) in coverage::READY.into_iter().zip(distinct) {
        let r = prepared
            .reports
            .get(name)
            .ok_or_else(|| anyhow::anyhow!("missing {name}"))?;
        let (slots, lists, families) = r.total.totals();
        ensure!(
            (slots, lists, families, r.options) == pin && r.distinct.totals() == contrast,
            "changed training population for {name}"
        );
    }
    ensure!(prepared.training.lists.len() == prepared.reports["all"].total.totals().1);
    Ok(prepared)
}

#[test]
#[ignore = "training input counts only, without scoring or optimization"]
fn check_prepared_context_training() -> Result<()> {
    for (name, r) in verified_learning_set()?.reports {
        println!(
            "{name} total={:?} options={} distinct={:?}",
            r.total.totals(),
            r.options,
            r.distinct.totals()
        );
    }
    Ok(())
}

#[test]
#[ignore = "two independent zero starts on the same immutable learning rows"]
fn reproduce_context_training() -> Result<()> {
    let training = verified_learning_set()?.training;
    let zero = training.objective([0.0; 2])?;
    // The independently calculated uniform reference is printed at eight decimals.
    ensure!(
        format!("{:.8}", zero.nll) == "3.86696896",
        "changed zero start"
    );
    let first = training.fit()?;
    let second = training.fit()?;
    ensure!(first.iterations == second.iterations);
    ensure!(first.weights.map(f64::to_bits) == second.weights.map(f64::to_bits));
    ensure!(first.objective == second.objective);
    let data = training.objective(first.weights)?;
    ensure!(data == training.objective(second.weights)?);
    ensure!(data.nll <= first.objective.nll && first.objective.nll <= zero.nll);
    println!(
        "learn runs=2 iterations={} weights={:?} bits={:x?} zero_nll={} nll={} delta={} regularized={:?}",
        first.iterations,
        first.weights,
        first.weights.map(f64::to_bits),
        zero.nll,
        data.nll,
        data.nll - zero.nll,
        first.objective,
    );
    Ok(())
}
