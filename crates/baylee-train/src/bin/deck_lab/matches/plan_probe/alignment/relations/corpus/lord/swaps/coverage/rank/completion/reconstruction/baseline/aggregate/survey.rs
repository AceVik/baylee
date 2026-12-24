use super::super::super::{super::partition, Partition, Trial, coverage};
use super::{super::references, Aggregate, BTreeMap};
use anyhow::{Result, ensure};

#[derive(Default)]
struct Report {
    scores: Aggregate,
    options: usize,
}

fn survey(split: &Partition) -> Result<BTreeMap<String, [Report; 2]>> {
    let mut reports = BTreeMap::<String, [Report; 2]>::new();
    let census = coverage::census_with(split, |side, deck, ready| {
        let mut scores = Vec::with_capacity(ready.len());
        let mut size = 0;
        for trial in ready {
            let Trial::Ready { options, target } = trial else {
                anyhow::bail!("uncovered slot in retrieval survey");
            };
            scores.push(references(options, *target)?);
            size += options.len();
        }
        for key in ["all", deck.format.as_str()] {
            let report = &mut reports.entry(key.to_owned()).or_default()[side];
            report.scores.record_list(deck.family, &scores);
            report.options += size;
        }
        Ok(())
    })?;
    ensure!(reports.keys().eq(census.keys()));
    for (key, sides) in &reports {
        for (report, group) in sides.iter().zip(&census[key]) {
            ensure!((report.scores.support(), report.options) == group.ready());
        }
    }
    Ok(reports)
}

#[test]
#[ignore = "read only the fixed training families and compare the two predeclared references"]
fn training_reconstruction_references() -> Result<()> {
    let reports = survey(&partition::pinned()?)?;
    // Frozen before scoring. Each side gives slots, lists, families, options.
    let support = [
        ("all", [(7783, 537, 537, 738127), (1939, 135, 135, 187763)]),
        (
            "commander",
            [(6377, 225, 225, 678590), (1580, 60, 60, 171216)],
        ),
        ("constructed", [(601, 266, 266, 32468), (136, 61, 61, 8048)]),
        ("highlander", [(804, 45, 45, 27064), (222, 13, 13, 8495)]),
        ("starter_limited", [(1, 1, 1, 5), (1, 1, 1, 4)]),
    ];
    ensure!(
        reports
            .keys()
            .map(String::as_str)
            .eq(support.iter().map(|x| x.0))
    );
    for (name, expected) in support {
        for (report, pin) in reports[name].iter().zip(expected) {
            let (n, lists, families) = report.scores.support();
            ensure!(
                (n, lists, families, report.options) == pin,
                "coverage changed for {name}"
            );
        }
    }

    println!("Conditional on ready slots. Columns are top1, top5, MRR and NLL in nats.");
    for (format, sides) in reports {
        for (side, report) in ["learn", "diagnose"].into_iter().zip(sides) {
            let g = report.scores;
            for (method, mean) in [("family", g.family_mean()), ("slot", g.cases.value())] {
                let values = mean.ok_or_else(|| anyhow::anyhow!("no covered slots"))?;
                for (reference, score) in ["uniform", "frequency"].into_iter().zip(values) {
                    println!(
                        "{format} {side} {method} {reference} {:.8} {:.8} {:.8} {:.8}",
                        score.top1, score.top5, score.reciprocal_rank, score.nll
                    );
                }
            }
        }
    }
    Ok(())
}

#[test]
fn references_use_only_covered_slots_and_foreign_donors() -> Result<()> {
    use super::super::super::super::tests::row;
    use baylee_core::generated::index::{
        ELVISH_MYSTIC as M, FOREST, NORWOOD_RANGER as R, WOODLAND_DRUID as D,
    };
    let mut excluded = row(5, &[R], &[]);
    excluded.0.format = "constructed".into();
    let split = Partition {
        learn: vec![row(1, &[R, M], &[]), row(2, &[R], &[])],
        diagnose: vec![
            row(3, &[R, FOREST], &[]),
            row(3, &[M], &[R]),
            row(4, &[D], &[]),
            excluded,
        ],
    };
    let groups = survey(&split)?;
    let [learn, diagnosis] = &groups["all"];
    assert_eq!(learn.scores.support(), (1, 1, 1));
    assert_eq!(learn.options, 2);
    assert_eq!(learn.scores.cases.value().unwrap()[1].top1, 0.5);
    assert_eq!(diagnosis.scores.support(), (1, 1, 1));
    assert_eq!(diagnosis.options, 2);
    let [uniform, frequency] = diagnosis.scores.family_mean().unwrap();
    assert_eq!(uniform.top1, 0.5);
    assert_eq!(frequency.top1, 1.0);
    assert!((frequency.nll - 1.5_f64.ln()).abs() < 1e-12);
    assert_eq!(groups["constructed"][1].scores.family_mean(), None);
    Ok(())
}
