//! Learning cases only. The answer, donor frequencies and position of
//! the observed card never enter the printed cost comparison.
use super::super::super::{super::survey::Support, partition};
use super::super::{BTreeMap, Trial, coverage};
use super::{CardIndex, Result, ensure, requirements};

#[derive(Debug, PartialEq, Eq)]
enum Class {
    Masked,
    Same,
    Distinct,
}

fn classify(menu: &[CardIndex]) -> Result<Class> {
    let Some(costs) = requirements(menu)? else {
        return Ok(Class::Masked);
    };
    ensure!(costs.len() == menu.len());
    Ok(if costs.windows(2).any(|p| p[0] != p[1]) {
        Class::Distinct
    } else {
        Class::Same
    })
}

#[derive(Default)]
struct Report {
    total: Support,
    options: usize,
    classes: [Support; 3],
}

impl Report {
    fn record(&mut self, family: u64, slots: [usize; 3], options: usize) {
        self.total.record(slots.iter().sum(), family);
        self.options += options;
        for (group, n) in self.classes.iter_mut().zip(slots) {
            group.record(n, family);
        }
    }
}

#[test]
#[ignore = "read only the fixed learning menus, without scoring the observed card"]
fn training_pip_coverage() -> Result<()> {
    let split = partition::pinned()?;
    let mut reports = BTreeMap::<String, Report>::new();
    let census = coverage::learning_only(&split, |deck, ready| {
        let mut slots = [0; 3];
        let mut size = 0;
        for trial in ready {
            let Trial::Ready { options, .. } = trial else {
                anyhow::bail!("uncovered slot in printed cost survey");
            };
            let menu: Vec<_> = options.keys().copied().collect();
            slots[classify(&menu)? as usize] += 1;
            size += menu.len();
        }
        for key in ["all", deck.format.as_str()] {
            reports
                .entry(key.to_owned())
                .or_default()
                .record(deck.family, slots, size);
        }
        Ok(())
    })?;
    ensure!(reports.keys().eq(census.keys()) && reports.len() == coverage::READY.len());
    for (name, [pin, _]) in coverage::READY {
        let group = &reports[name];
        let (slots, lists, families) = group.total.totals();
        ensure!((slots, lists, families, group.options) == pin);
        ensure!(census[name][0].ready() == (group.total.totals(), group.options));
        ensure!(census[name][1].ready() == ((0, 0, 0), 0));
        let [masked, same, distinct] = group.classes.each_ref().map(Support::totals);
        ensure!(masked.0 + same.0 + distinct.0 == slots);
        println!("pips {name} ready={pin:?} masked={masked:?} same={same:?} distinct={distinct:?}");
    }
    Ok(())
}

#[test]
fn one_hybrid_masks_the_whole_menu_in_either_order() -> Result<()> {
    use baylee_core::generated::index::{
        CENTAUR_HEALER, GRIZZLY_BEARS, KALONIAN_TUSKER, KITCHEN_FINKS, RUNECLAW_BEAR,
    };
    assert_eq!(classify(&[GRIZZLY_BEARS, RUNECLAW_BEAR])?, Class::Same);
    assert_eq!(
        classify(&[GRIZZLY_BEARS, RUNECLAW_BEAR, KALONIAN_TUSKER])?,
        Class::Distinct
    );
    for menu in [
        [KITCHEN_FINKS, CENTAUR_HEALER],
        [CENTAUR_HEALER, KITCHEN_FINKS],
    ] {
        assert_eq!(classify(&menu)?, Class::Masked);
    }
    Ok(())
}

#[test]
fn support_deduplicates_families_independently_per_class() {
    let mut report = Report::default();
    report.record(1, [0, 0, 0], 0);
    report.record(2, [1, 0, 2], 6);
    report.record(2, [0, 1, 1], 4);
    report.record(3, [0, 0, 1], 2);
    assert_eq!(report.total.totals(), (6, 3, 2));
    assert_eq!(report.options, 12);
    assert_eq!(
        report.classes.each_ref().map(Support::totals),
        [(1, 1, 1), (1, 1, 1), (4, 3, 2)]
    );
}
