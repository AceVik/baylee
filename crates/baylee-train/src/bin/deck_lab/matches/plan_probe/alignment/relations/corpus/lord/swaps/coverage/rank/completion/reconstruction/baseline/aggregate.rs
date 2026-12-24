//! Conditional on having a ready slot. An empty list contributes no
//! observation, and families with no covered lists get no invented score.
use super::{BTreeMap, Metrics};

mod survey;

type Scores = [Metrics; 2];

#[derive(Default)]
struct Mean {
    count: usize,
    sum: Scores,
}

impl Mean {
    fn add(&mut self, scores: Scores) {
        self.count += 1;
        for (total, score) in self.sum.iter_mut().zip(scores) {
            total.top1 += score.top1;
            total.top5 += score.top5;
            total.reciprocal_rank += score.reciprocal_rank;
            total.nll += score.nll;
        }
    }

    fn value(&self) -> Option<Scores> {
        let n = self.count as f64;
        (self.count != 0).then(|| {
            self.sum.map(|s| Metrics {
                top1: s.top1 / n,
                top5: s.top5 / n,
                reciprocal_rank: s.reciprocal_rank / n,
                nll: s.nll / n,
            })
        })
    }
}

#[derive(Default)]
struct Aggregate {
    cases: Mean,
    by_family: BTreeMap<u64, Mean>,
}

impl Aggregate {
    // Call once per registration. The global aggregate must see the
    // original rows too, as one family can appear in several formats.
    fn record_list(&mut self, family: u64, scores: &[Scores]) {
        let mut list = Mean::default();
        for &case in scores {
            self.cases.add(case);
            list.add(case);
        }
        if let Some(value) = list.value() {
            self.by_family.entry(family).or_default().add(value);
        }
    }

    fn support(&self) -> (usize, usize, usize) {
        let lists = self.by_family.values().map(|m| m.count).sum();
        (self.cases.count, lists, self.by_family.len())
    }

    fn family_mean(&self) -> Option<Scores> {
        let mut families = Mean::default();
        for family in self.by_family.values() {
            families.add(family.value()?);
        }
        families.value()
    }
}

#[test]
fn aggregation_keeps_names_lists_and_families_at_separate_levels() {
    let m = |x: f64| Metrics {
        top1: x,
        top5: 1.0,
        reciprocal_rank: (1.0 + x) / 2.0,
        nll: 2.0 - x,
    };
    let pair = |x| [m(x), m(1.0 - x)];
    let mut group = Aggregate::default();
    group.record_list(1, &[]);
    assert_eq!(group.support(), (0, 0, 0));
    assert_eq!(group.family_mean(), None);
    assert_eq!(group.cases.value(), None);
    group.record_list(3, &[pair(1.0), pair(0.0)]);
    group.record_list(3, &[pair(0.0)]);
    group.record_list(3, &[]);
    group.record_list(2, &[pair(1.0)]);
    assert_eq!(group.support(), (4, 3, 2));
    assert_eq!(group.cases.value(), Some(pair(0.5)));
    // Mean of list means for family 3 is 1/4. Family 2 contributes 1.
    assert_eq!(group.family_mean(), Some(pair(0.625)));
}

#[test]
fn aggregation_pools_a_shared_family_before_averaging_across_formats() {
    let zero = [Metrics::default(); 2];
    let high = [Metrics {
        top1: 1.0,
        top5: 1.0,
        reciprocal_rank: 1.0,
        nll: 0.125,
    }; 2];
    let mut formats = [Aggregate::default(), Aggregate::default()];
    let mut global = Aggregate::default();
    for (format, family, scores) in [(0, 7, high), (1, 7, zero), (1, 8, zero)] {
        formats[format].record_list(family, &[scores]);
        global.record_list(family, &[scores]);
    }
    assert_eq!(formats[0].support(), (1, 1, 1));
    assert_eq!(formats[1].support(), (2, 2, 2));
    assert_eq!(global.support(), (3, 3, 2));
    assert_eq!(formats[0].family_mean().unwrap()[0].top1, 1.0);
    assert_eq!(formats[1].family_mean().unwrap()[0].top1, 0.0);
    assert_eq!(global.family_mean().unwrap()[0].top1, 0.25);
    assert_eq!(global.cases.value().unwrap()[0].top1, 1.0 / 3.0);
}
