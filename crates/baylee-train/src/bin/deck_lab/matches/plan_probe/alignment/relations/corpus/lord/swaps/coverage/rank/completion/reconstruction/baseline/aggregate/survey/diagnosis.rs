//! Internal diagnosis only. No optimizer or alternative weight selection.
use super::super::super::{Metrics, contextual};
use super::{BTreeMap, Partition, Report, Result, coverage, ensure, partition, survey_with};
use sha2::{Digest, Sha256};
use std::fmt::Write as _;

mod paired;

// Two independently reconstructed fits at 85c78d62fe, outgoing then incoming.
const FROZEN: [f64; 2] = [
    f64::from_bits(0x3fd7_abaf_15e9_efe4),
    f64::from_bits(0x4025_dd65_ebb0_1972),
];

fn compare(split: &Partition, weights: [f64; 2]) -> Result<BTreeMap<String, [Report<3>; 2]>> {
    survey_with(split, |deck, trial, [uniform, frequency]| {
        Ok([uniform, frequency, contextual(deck, trial, weights)?])
    })
}

fn delta(model: Metrics, reference: Metrics) -> Metrics {
    Metrics {
        top1: model.top1 - reference.top1,
        top5: model.top5 - reference.top5,
        reciprocal_rank: model.reciprocal_rank - reference.reciprocal_rank,
        nll: model.nll - reference.nll,
    }
}

#[test]
#[ignore = "fixed training corpus, predeclared internal diagnosis after the frozen fit"]
fn diagnose_frozen_context() -> Result<()> {
    let reports = compare(&partition::pinned()?, FROZEN)?;
    coverage::verify_ready(&reports, |r| (r.scores.support(), r.options))?;
    let learn = reports["all"][0]
        .scores
        .family_mean()
        .ok_or_else(|| anyhow::anyhow!("no learning coverage"))?;
    ensure!(
        learn[2].nll.to_bits() == 3.849_502_810_124_305_6_f64.to_bits(),
        "training NLL drift"
    );

    println!(
        "Conditional on ready slots. Columns are top1, top5, MRR and NLL in nats. Differences are context minus reference."
    );
    let mut rows = String::new();
    for (format, sides) in &reports {
        for (side, report) in ["learn", "diagnose"].into_iter().zip(sides) {
            let g = &report.scores;
            for (method, mean) in [("family", g.family_mean()), ("slot", g.cases.value())] {
                let [uniform, frequency, model] =
                    mean.ok_or_else(|| anyhow::anyhow!("no covered slots"))?;
                for (name, score) in [
                    ("uniform", uniform),
                    ("frequency", frequency),
                    ("context", model),
                    ("delta_uniform", delta(model, uniform)),
                    ("delta_frequency", delta(model, frequency)),
                ] {
                    writeln!(
                        rows,
                        "{format} {side} {method} {name} {:.8} {:.8} {:.8} {:.8}",
                        score.top1, score.top5, score.reciprocal_rank, score.nll
                    )?;
                }
            }
        }
    }
    // Frozen diagnosis 096f8b627b, all 100 data rows with LF line endings.
    ensure!(
        rows.lines().count() == 100
            && baylee_train_ops::files::hex(&Sha256::digest(rows.as_bytes()))
                == "9dc1bb1baa9362916946a7c85ca0f6383c226949c1e1452f749c5329cf50dec4",
        "diagnostic rows changed"
    );
    print!("{rows}");
    for (format, [_, diagnosis]) in &reports {
        paired::report(format, diagnosis)?;
    }
    Ok(())
}

#[test]
fn all_methods_share_the_same_slots_and_tied_targets() -> Result<()> {
    use super::super::super::super::super::tests::row;
    use baylee_core::generated::index::{
        ELVISH_ARCHDRUID as A, ELVISH_MYSTIC as M, NORWOOD_RANGER as R, WOODLAND_DRUID as D,
    };
    let split = Partition {
        learn: vec![row(1, &[R, D], &[]), row(2, &[D], &[])],
        diagnose: vec![row(3, &[A, A, R], &[]), row(4, &[M], &[])],
    };
    let zero = compare(&split, [0.0; 2])?;
    let projected = compare(&split, [0.0, 3_f64.ln()])?;
    let baseline = super::survey(&split)?;
    let get = |r: &Report<3>| r.scores.family_mean().unwrap();
    for side in 0..2 {
        let report = &projected["all"][side];
        let reference = &baseline["all"][side];
        assert_eq!(report.scores.support(), (1, 1, 1));
        assert_eq!(report.scores.support(), reference.scores.support());
        assert_eq!(report.options, 2);
        assert_eq!(report.options, reference.options);
        let [a, b, c] = get(&zero["all"][side]);
        assert_eq!(a, c);
        assert_eq!([a, b], reference.scores.family_mean().unwrap());
        assert_eq!(get(report)[..2], [a, b]);
    }
    let [a, b, c] = get(&projected["all"][1]);
    assert_eq!(delta(c, a).top1, 0.5);
    assert_eq!(delta(c, b).top1, 1.0);
    assert!((c.nll - (4_f64 / 3.0).ln()).abs() < 1e-12);
    Ok(())
}
