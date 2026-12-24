//! Contrast coverage only, using the unchanged reconstruction menus.
use super::{super::partition, BTreeMap, Result, Trial, context, coverage, ensure};
use crate::design::sacrifice_contrasts;
use anyhow::Context as _;

mod observed;

type Flags = [[[bool; 2]; 2]; 3];
type Triple = (usize, usize, usize);

#[derive(Default)]
struct Support(BTreeMap<u64, (usize, usize)>);

impl Support {
    fn record(&mut self, family: u64, slots: usize) {
        if slots != 0 {
            let entry = self.0.entry(family).or_default();
            entry.0 += slots;
            entry.1 += 1;
        }
    }

    fn counts(&self) -> (Triple, Triple) {
        let slots = self.0.values().map(|x| x.0).sum::<usize>();
        let lists = self.0.values().map(|x| x.1).sum::<usize>();
        let families = self.0.len();
        // Break equal slot counts by removing the larger number of lists.
        let (s, l) = self.0.values().copied().max().unwrap_or_default();
        (
            (slots, lists, families),
            (slots - s, lists - l, families.saturating_sub(1)),
        )
    }
}

#[derive(Default)]
struct Report {
    ready: Support,
    options: usize,
    cells: [[[Support; 2]; 3]; 4],
    observed: observed::Counts,
}

impl Report {
    fn record(&mut self, family: u64, cases: &[Flags], options: usize) {
        self.ready.record(family, cases.len());
        self.options += options;
        for (r, channels) in self.cells.iter_mut().enumerate() {
            for (c, modes) in channels.iter_mut().enumerate() {
                for (m, support) in modes.iter_mut().enumerate() {
                    // The last row and column are unions within a slot.
                    let slots = cases
                        .iter()
                        .filter(|case| {
                            case.iter().enumerate().any(|(i, row)| {
                                (r == 3 || i == r)
                                    && row
                                        .iter()
                                        .enumerate()
                                        .any(|(j, flags)| (c == 2 || j == c) && flags[m])
                            })
                        })
                        .count();
                    support.record(family, slots);
                }
            }
        }
    }
}

#[test]
#[ignore = "read only fixed learning menus, without scoring the observed card"]
fn training_sacrifice_menus() -> Result<()> {
    let split = partition::pinned()?;
    let mut reports = BTreeMap::<String, Report>::new();
    let census = coverage::learning_only(&split, |deck, ready| {
        let mut cases = Vec::with_capacity(ready.len());
        let mut classes = Vec::with_capacity(ready.len());
        let mut size = 0;
        for trial in ready {
            let Trial::Ready { options, target } = trial else {
                anyhow::bail!("uncovered slot in sacrifice survey");
            };
            let rest = context::residual(deck, *target)?;
            let menu: Vec<_> = options.keys().copied().collect();
            let (flags, evidence) = sacrifice_contrasts(&rest, &menu)?;
            ensure!(evidence.len() == menu.len());
            // Look up the external label only after every option was checked.
            let index = menu
                .binary_search(target)
                .ok()
                .context("missing observed card")?;
            classes.push(observed::classify(&flags, &evidence, index)?);
            cases.push(flags);
            size += menu.len();
        }
        for key in ["all", deck.format.as_str()] {
            let report = reports.entry(key.to_owned()).or_default();
            report.record(deck.family, &cases, size);
            report.observed.record(deck.family, &classes);
        }
        Ok(())
    })?;
    ensure!(reports.keys().eq(census.keys()) && reports.len() == coverage::READY.len());
    ensure!(reports["all"].cells[3][2][0].counts().0 == (327, 31, 31));
    println!(
        "Triples are slots, lists and families, before and after dropping the largest family per cell."
    );
    for (name, [pin, _]) in coverage::READY {
        let report = &reports[name];
        let (slots, lists, families) = report.ready.counts().0;
        ensure!((slots, lists, families, report.options) == pin);
        ensure!(census[name][0].ready() == ((slots, lists, families), report.options));
        ensure!(census[name][1].ready() == ((0, 0, 0), 0));
        println!("{name} ready={pin:?}");
        for (role, channels) in ["source", "outlet", "observer", "any"]
            .into_iter()
            .zip(&report.cells)
        {
            for (channel, [pair, full]) in ["free", "paid", "any"].into_iter().zip(channels) {
                println!(
                    "{name} {role} {channel} pair={:?} full={:?}",
                    pair.counts(),
                    full.counts()
                );
            }
        }
    }
    for (name, report) in &reports {
        report
            .observed
            .print(name, &report.ready, &report.cells[3][2][0])?;
    }
    Ok(())
}

#[test]
fn sacrifice_unions_count_each_menu_once_per_mode() {
    let mut flags = [[[false; 2]; 2]; 3];
    flags[0][0] = [true, false];
    flags[0][1] = [true, true];
    flags[2][1] = [true, false];
    let mut report = Report::default();
    report.record(7, &[flags, flags], 4);
    report.record(7, &[flags], 2);
    report.record(8, &[[[[false; 2]; 2]; 3]], 2);
    flags[0][1] = [false; 2];
    report.record(9, &[flags], 2);
    assert_eq!(report.ready.counts(), ((5, 4, 3), (2, 2, 2)));
    assert_eq!(report.cells[0][2][0].counts().0, (4, 3, 2));
    assert_eq!(report.cells[3][1][0].counts().0, (4, 3, 2));
    assert_eq!(report.cells[3][2][0].counts(), ((4, 3, 2), (1, 1, 1)));
    assert_eq!(report.cells[3][2][1].counts(), ((3, 2, 1), (0, 0, 0)));
}
