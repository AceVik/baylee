use super::super::super::{super::partition, Partition, TrainingMain, Trial, coverage};
use super::{super::references, Aggregate, BTreeMap, Scores};
use anyhow::{Result, ensure};

mod diagnosis;

#[derive(Default)]
struct Report<const N: usize = 2> {
    scores: Aggregate<N>,
    options: usize,
}

fn survey(split: &Partition) -> Result<BTreeMap<String, [Report; 2]>> {
    survey_with(split, |_, _, pair| Ok(pair))
}

fn survey_with<const N: usize>(
    split: &Partition,
    score: impl Fn(&TrainingMain, &Trial, Scores<2>) -> Result<Scores<N>>,
) -> Result<BTreeMap<String, [Report<N>; 2]>> {
    let mut reports = BTreeMap::<String, [Report<N>; 2]>::new();
    let census = coverage::census_with(split, |side, deck, ready| {
        let mut scores = Vec::with_capacity(ready.len());
        let mut size = 0;
        for trial in ready {
            let Trial::Ready { options, target } = trial else {
                anyhow::bail!("uncovered slot in retrieval survey");
            };
            scores.push(score(deck, trial, references(options, *target)?)?);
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
    coverage::verify_ready(&reports, |report| (report.scores.support(), report.options))?;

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
