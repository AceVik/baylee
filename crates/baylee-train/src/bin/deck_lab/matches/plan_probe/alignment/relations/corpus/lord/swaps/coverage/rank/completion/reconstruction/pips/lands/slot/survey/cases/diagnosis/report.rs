//! Internal held-out comparison only. Learning support and losses must
//! reproduce before the diagnostic registrations can be scored.
use super::super::super::{BTreeMap, partition};
use super::super::cases;
use super::{Aggregate, Result, ensure, scores};
use partition::Side;

type Reports = BTreeMap<String, Aggregate<3>>;

fn collect(split: &partition::Partition, side: Side) -> Result<Reports> {
    let mut reports = Reports::new();
    let registrations = match side {
        Side::Learn => &split.learn,
        Side::Diagnose => &split.diagnose,
    };
    for (deck, _) in registrations {
        let paired = cases(&deck.main, &deck.leaders, &deck.format)?;
        let rows = scores(&paired)?;
        for name in ["all", deck.format.as_str()] {
            reports
                .entry(name.to_owned())
                .or_default()
                .record_list(deck.family, &rows);
        }
    }
    Ok(reports)
}

fn check_learning(split: &partition::Partition) -> Result<()> {
    let reports = collect(split, Side::Learn)?;
    let all = reports
        .get("all")
        .ok_or_else(|| anyhow::anyhow!("no learning report"))?;
    ensure!(all.support() == (12171, 558, 558));
    let observed = all
        .family_mean()
        .ok_or_else(|| anyhow::anyhow!("no learning scores"))?;
    for (result, expected) in observed.iter().zip([
        1.437_064_399_171_204,
        0.868_136_853_396_986_5,
        0.825_628_350_516_793_7,
    ]) {
        ensure!(
            (result.nll - expected).abs() < 1e-12,
            "changed paired learning loss"
        );
    }
    println!("learning NLL {:?}", observed.map(|s| s.nll));
    Ok(())
}

#[test]
#[ignore = "check frozen scores on learning data only"]
fn check_land_learning_scores() -> Result<()> {
    check_learning(&partition::pinned()?)
}

#[test]
#[ignore = "one prespecified internal comparison, no tuning or confirmation"]
fn diagnose_frozen_land_models() -> Result<()> {
    let split = partition::pinned()?;
    check_learning(&split)?;
    let reports = collect(&split, Side::Diagnose)?;
    println!("diagnostic methods: uniform remaining both. delta=both-remaining");
    for (name, report) in &reports {
        let support = report.support();
        if let Some(results) = report.family_mean() {
            let [_, r, b] = results;
            println!(
                "land {name} support={support:?} nll={:?} delta_nll={:?} top1={:?} delta_top1={:?}",
                results.map(|m| m.nll),
                b.nll - r.nll,
                results.map(|m| m.top1),
                b.top1 - r.top1
            );
            let families = report.family_scores()?;
            ensure!(families.len() == support.2);
            for (i, row) in families.into_iter().enumerate() {
                println!(
                    "family {name} {i} nll={:?} top1={:?}",
                    row.map(|m| m.nll),
                    row.map(|m| m.top1)
                );
            }
        } else {
            ensure!(support == (0, 0, 0));
            println!("land {name} support={support:?} no_score");
        }
    }
    Ok(())
}
