//! Shared training-only reconstruction pool. Strip the observed name and
//! donor counts before encoding any candidate response.
use super::super::super::{
    super::partition, BTreeMap, CardIndex, Partition, TrainingMain, Trial, coverage,
};
use super::super::features;
use super::{Group, Result, Support, classify, ensure};

#[derive(Default)]
struct Report {
    group: Group,
    options: usize,
}

fn residual(deck: &TrainingMain, target: CardIndex) -> Result<Vec<CardIndex>> {
    ensure!(
        deck.main.get(&target) == Some(&1),
        "expected a single target copy"
    );
    let mut rest = Vec::new();
    for (&id, &copies) in &deck.main {
        ensure!(copies > 0, "empty name");
        if id != target {
            rest.extend(std::iter::repeat_n(id, usize::try_from(copies)?));
        }
    }
    Ok(rest)
}

fn survey(split: &Partition) -> Result<BTreeMap<String, [Report; 2]>> {
    let mut reports = BTreeMap::<String, [Report; 2]>::new();
    let census = coverage::census_with(split, |side, deck, ready| {
        let mut cases = Vec::with_capacity(ready.len());
        let mut size = 0;
        for trial in ready {
            let Trial::Ready { options, target } = trial else {
                anyhow::bail!("uncovered slot in context survey");
            };
            let rest = residual(deck, *target)?;
            let menu: Vec<_> = options.keys().copied().collect();
            cases.push(classify(&features(&rest, &menu)?, menu.len())?);
            size += menu.len();
        }
        for key in ["all", deck.format.as_str()] {
            let report = &mut reports.entry(key.to_owned()).or_default()[side];
            report.group.record(deck.family, &cases)?;
            report.options += size;
        }
        Ok(())
    })?;
    ensure!(reports.keys().eq(census.keys()));
    for (key, sides) in &reports {
        for (report, group) in sides.iter().zip(&census[key]) {
            let g = &report.group;
            ensure!((g.total.totals(), report.options) == group.ready());
            let total = g
                .joint
                .iter()
                .flatten()
                .map(|s| s.totals().0)
                .sum::<usize>();
            ensure!(total == g.total.totals().0);
        }
    }
    Ok(reports)
}

#[test]
#[ignore = "training lists only, measure common support without ranking options"]
fn training_context_contrasts() -> Result<()> {
    let reports = survey(&partition::pinned()?)?;
    coverage::verify_ready(&reports, |r| (r.group.total.totals(), r.options))?;
    println!(
        "Triples count slots, lists and families. Outgoing rows, incoming columns. Both axes in order masked, zero, tied positive, distinct."
    );
    for (format, sides) in reports {
        for (side, r) in ["learn", "diagnose"].into_iter().zip(sides) {
            let g = r.group;
            let matrix = g
                .joint
                .each_ref()
                .map(|row| row.each_ref().map(Support::totals));
            println!(
                "{format} {side} total={:?} options={} distinct={:?} joint={matrix:?}",
                g.total.totals(),
                r.options,
                g.distinct.totals()
            );
        }
    }
    Ok(())
}

#[test]
fn context_survey_counts_only_covered_slots() -> Result<()> {
    use super::super::super::super::tests::row;
    use super::{DISTINCT, MASKED, ZERO};
    use baylee_core::generated::index::{
        ELVISH_ARCHDRUID as A, ELVISH_MYSTIC as M, FOREST, NORWOOD_RANGER as R, WOODLAND_DRUID as D,
    };
    let split = Partition {
        learn: vec![row(1, &[R, D], &[]), row(2, &[R], &[])],
        diagnose: vec![
            row(3, &[R, A, A], &[]),
            row(3, &[A, D, A], &[]),
            row(4, &[R, FOREST], &[]),
            row(5, &[R], &[D]),
            row(6, &[M], &[]),
        ],
    };
    let deck = &split.diagnose[0].0;
    assert_eq!(residual(deck, R)?, vec![A, A]);
    assert!(residual(deck, A).is_err());
    assert!(residual(deck, D).is_err());
    let groups = survey(&split)?;
    let [learn, diagnosis] = &groups["all"];
    assert_eq!(learn.group.total.totals(), (1, 1, 1));
    assert_eq!(learn.options, 2);
    assert_eq!(diagnosis.group.total.totals(), (3, 3, 2));
    assert_eq!(diagnosis.options, 6);
    assert_eq!(diagnosis.group.distinct.totals(), (2, 2, 1));
    assert_eq!(diagnosis.group.joint[ZERO][DISTINCT].totals(), (2, 2, 1));
    assert_eq!(diagnosis.group.joint[MASKED][MASKED].totals(), (1, 1, 1));
    Ok(())
}
