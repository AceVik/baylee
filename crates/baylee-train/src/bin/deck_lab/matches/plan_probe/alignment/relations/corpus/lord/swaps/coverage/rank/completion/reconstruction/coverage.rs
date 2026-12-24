//! Count each distinct main-deck name once per registration. Classes
//! partition names, but a list or family can contribute to several classes.
use super::super::{super::survey::Support, partition};
use super::{BTreeMap, Donors, Partition, Result, Trial, ensure};

mod tests;

#[derive(Default, Debug)]
struct Options {
    sum: usize,
    min: Option<usize>,
    max: Option<usize>,
    bins: [usize; 5],
}

impl Options {
    fn record(&mut self, n: usize) -> Result<()> {
        let bin = match n {
            0 | 1 => anyhow::bail!("ready slot lacks an alternative"),
            2 => 0,
            3..=5 => 1,
            6..=10 => 2,
            11..=20 => 3,
            _ => 4,
        };
        self.bins[bin] += 1;
        self.sum += n;
        self.min = Some(self.min.unwrap_or(n).min(n));
        self.max = Some(self.max.unwrap_or(n).max(n));
        Ok(())
    }
}

#[derive(Default)]
pub(super) struct Group {
    total: Support,
    classes: [Support; 4],
    options: Options,
}

impl Group {
    pub(super) fn ready(&self) -> ((usize, usize, usize), usize) {
        (self.classes[3].totals(), self.options.sum)
    }

    fn record(&mut self, family: u64, counts: [usize; 4], sizes: &[usize]) -> Result<()> {
        self.total.record(counts.iter().sum(), family);
        for (support, n) in self.classes.iter_mut().zip(counts) {
            support.record(n, family);
        }
        for &n in sizes {
            self.options.record(n)?;
        }
        Ok(())
    }

    fn check(&self) -> Result<()> {
        let (names, lists, families) = self.total.totals();
        let mut sum = 0;
        for class in &self.classes {
            let (n, l, f) = class.totals();
            ensure!(f <= l && l <= n && l <= lists && f <= families);
            sum += n;
        }
        ensure!(sum == names);
        let ready = self.classes[3].totals().0;
        ensure!(self.options.bins.iter().sum::<usize>() == ready);
        ensure!(self.options.sum >= 2 * ready);
        Ok(())
    }
}

// Frozen before scoring. Each side gives slots, lists, families, options.
type Pin = (usize, usize, usize, usize);
pub(super) const READY: [(&str, [Pin; 2]); 5] = [
    (
        "all",
        [(7783, 537, 537, 738_127), (1939, 135, 135, 187_763)],
    ),
    (
        "commander",
        [(6377, 225, 225, 678_590), (1580, 60, 60, 171_216)],
    ),
    ("constructed", [(601, 266, 266, 32468), (136, 61, 61, 8048)]),
    ("highlander", [(804, 45, 45, 27064), (222, 13, 13, 8495)]),
    ("starter_limited", [(1, 1, 1, 5), (1, 1, 1, 4)]),
];

pub(super) fn verify_ready<R>(
    reports: &BTreeMap<String, [R; 2]>,
    totals: impl Fn(&R) -> ((usize, usize, usize), usize),
) -> Result<()> {
    let support = READY;
    ensure!(
        reports
            .keys()
            .map(String::as_str)
            .eq(support.iter().map(|x| x.0))
    );
    for (name, expected) in support {
        for (report, pin) in reports[name].iter().zip(expected) {
            let ((n, lists, families), options) = totals(report);
            ensure!(
                (n, lists, families, options) == pin,
                "coverage changed for {name}"
            );
        }
    }
    Ok(())
}

fn census(split: &Partition) -> Result<BTreeMap<String, [Group; 2]>> {
    census_with(split, |_, _, _| Ok(()))
}

pub(super) fn census_with(
    split: &Partition,
    on_list: impl FnMut(usize, &super::TrainingMain, &[Trial]) -> Result<()>,
) -> Result<BTreeMap<String, [Group; 2]>> {
    census_scoped(split, true, on_list)
}

pub(super) fn learning_only(
    split: &Partition,
    mut on_list: impl FnMut(&super::TrainingMain, &[Trial]) -> Result<()>,
) -> Result<BTreeMap<String, [Group; 2]>> {
    census_scoped(split, false, |side, deck, ready| {
        ensure!(side == 0);
        on_list(deck, ready)
    })
}

fn census_scoped(
    split: &Partition,
    include_diagnosis: bool,
    mut on_list: impl FnMut(usize, &super::TrainingMain, &[Trial]) -> Result<()>,
) -> Result<BTreeMap<String, [Group; 2]>> {
    let donors = Donors::new(split)?;
    let mut groups = BTreeMap::<String, [Group; 2]>::new();
    for (side, rows) in [&split.learn, &split.diagnose].into_iter().enumerate() {
        if side == 1 && !include_diagnosis {
            break;
        }
        for (deck, zones) in rows {
            ensure!(!deck.format.is_empty() && deck.format != "all" && !deck.main.is_empty());
            let mut counts = [0; 4];
            let mut sizes = Vec::new();
            let mut ready = Vec::new();
            for &observed in deck.main.keys() {
                let trial = donors.trial(deck, zones, observed)?;
                let class = match &trial {
                    Trial::Ineligible => 0,
                    Trial::MissingTarget => 1,
                    Trial::NoAlternative => 2,
                    Trial::Ready { options, target } => {
                        ensure!(*target == observed && options.contains_key(&observed));
                        sizes.push(options.len());
                        ready.push(trial);
                        3
                    }
                };
                counts[class] += 1;
            }
            ensure!(counts.iter().sum::<usize>() == deck.main.len());
            on_list(side, deck, &ready)?;
            for key in ["all", deck.format.as_str()] {
                groups.entry(key.to_owned()).or_default()[side].record(
                    deck.family,
                    counts,
                    &sizes,
                )?;
            }
        }
    }
    for group in groups.values().flatten() {
        group.check()?;
    }
    Ok(groups)
}

#[test]
#[ignore = "read only the fixed training families, without scoring the candidates"]
fn training_reconstruction_coverage() -> Result<()> {
    let split = partition::pinned()?;
    let groups = census(&split)?;
    verify_ready(&groups, Group::ready)?;
    for (side, (rows, families)) in [(&split.learn, 760), (&split.diagnose, 190)]
        .into_iter()
        .enumerate()
    {
        let names = rows.iter().map(|(d, _)| d.main.len()).sum::<usize>();
        ensure!(groups["all"][side].total.totals() == (names, rows.len(), families));
    }
    println!(
        "Triples count names per registration, lists and families. Classes in order are ineligible, missing target, no alternative and ready."
    );
    println!("Ready sizes include the target. Bins cover 2, 3-5, 6-10, 11-20 and 21+ options.");
    for (format, sides) in groups {
        for (side, g) in ["learn", "diagnose"].into_iter().zip(sides) {
            println!(
                "{format} {side} total={:?} classes={:?} sizes={:?}",
                g.total.totals(),
                g.classes.each_ref().map(Support::totals),
                g.options
            );
        }
    }
    Ok(())
}
