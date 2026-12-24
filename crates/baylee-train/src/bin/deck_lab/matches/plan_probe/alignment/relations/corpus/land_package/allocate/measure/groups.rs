//! Descriptive counts for whole-package transfer. Hold out every ordinary
//! basic together. The original distribution is never a feature or a target.
use super::super::super::super::super::Group;
pub(in super::super) use super::super::super::super::super::partition;
pub(in super::super) use super::super::super::survey::LEARNING_TOTALS;
use super::{BASICS, CardIndex, Counts, Observation, Package, Result, ensure, observe};
use baylee_core::decklimits;
use std::collections::BTreeMap;

#[derive(Debug, PartialEq, Eq)]
struct Row {
    places: u32,
    result: Observation,
}

pub(in super::super) fn strip_basics(full: &Counts) -> Result<(Counts, u32)> {
    let mut rest = full.clone();
    let mut places = 0;
    for land in BASICS {
        if let Some(n) = rest.remove(&land) {
            ensure!(n > 0);
            places = decklimits::copies(places, n)?;
        }
    }
    Ok((rest, places))
}

fn strip(full: &Counts, format: &str, leaders: &[CardIndex]) -> Result<Row> {
    let (rest, places) = strip_basics(full)?;
    let result = observe(&rest, places, format, leaders)?;
    Ok(Row { places, result })
}

#[derive(Default)]
pub(in super::super) struct Count {
    places: u64,
    group: Group,
}

impl Count {
    pub(in super::super) fn add(&mut self, family: u64, places: u32) {
        self.places += u64::from(places);
        self.group.record(family);
    }
    pub(in super::super) fn totals(&self) -> (u64, usize, usize) {
        let (lists, families) = self.group.totals();
        (self.places, lists, families)
    }
}

#[derive(Default)]
struct Method {
    affected: Count,
    shares: BTreeMap<u64, (f64, u32)>,
}
impl Method {
    fn add(&mut self, family: u64, n: u32, places: u32) {
        if n > 0 {
            self.affected.add(family, n);
        }
        let (sum, count) = self.shares.entry(family).or_default();
        *sum += f64::from(n) / f64::from(places);
        *count += 1;
    }
    fn family_mean(&self) -> Result<Option<f64>> {
        if self.shares.is_empty() {
            return Ok(None);
        }
        let sum: f64 = self.shares.values().map(|&(s, n)| s / f64::from(n)).sum();
        Ok(Some(sum / f64::from(u32::try_from(self.shares.len())?)))
    }
}

const LABELS: [&str; 9] = [
    "unsupported",
    "no_slots",
    "unknown",
    "wrong_size",
    "invalid",
    "no_color",
    "no_demand",
    "forced",
    "choice",
];

#[derive(Default)]
struct Summary {
    total: Count,
    classes: [Count; 9],
    forced: Count,
    methods: [Method; 3],
    menus: BTreeMap<(usize, usize), usize>,
}

impl Summary {
    fn add(&mut self, family: u64, row: &Row) -> Result<()> {
        let seats = row.places;
        let class = match &row.result {
            Observation::Excluded(reason) => match reason {
                Package::Unsupported => 0,
                Package::NoSlots => {
                    ensure!(seats == 0);
                    1
                }
                Package::UnknownCard => 2,
                Package::WrongSize => 3,
                Package::InvalidRest => 4,
                Package::NoEligibleBasic => 5,
                Package::NoKnownDemand => 6,
                Package::Choice(_) | Package::Forced(_) => anyhow::bail!("eligible list omitted"),
            },
            Observation::Forced {
                places,
                without_symbol,
            } => {
                ensure!(
                    seats > 0
                        && seats == *places
                        && (*without_symbol == 0 || *without_symbol == seats)
                );
                if *without_symbol > 0 {
                    self.forced.add(family, *without_symbol);
                }
                7
            }
            Observation::Choice {
                places,
                options,
                matching,
                even,
                pips,
                frozen,
            } => {
                ensure!(seats > 0 && seats == *places && *pips == 0);
                ensure!((2..=5).contains(options) && (1..=*options).contains(matching));
                ensure!(*even <= seats && *frozen <= seats);
                ensure!(matching != options || (*even == 0 && *frozen == 0));
                for (method, n) in self.methods.iter_mut().zip([*even, *pips, *frozen]) {
                    method.add(family, n, seats);
                }
                *self.menus.entry((*options, *matching)).or_default() += 1;
                8
            }
        };
        self.total.add(family, seats);
        self.classes[class].add(family, seats);
        Ok(())
    }

    fn validate(&self, expected: (u64, usize, usize)) -> Result<()> {
        ensure!(self.total.totals() == expected);
        ensure!(self.classes.iter().map(|c| c.places).sum::<u64>() == expected.0);
        ensure!(self.classes.iter().map(|c| c.group.lists).sum::<usize>() == expected.1);
        let (_, lists, families) = self.classes[8].totals();
        ensure!(self.menus.values().sum::<usize>() == lists);
        for m in &self.methods {
            ensure!(m.shares.len() == families);
            ensure!(
                m.shares.values().map(|&(_, n)| u64::from(n)).sum::<u64>() == u64::try_from(lists)?
            );
            ensure!(m.family_mean()?.is_none_or(|x| (0.0..=1.0).contains(&x)));
        }
        Ok(())
    }
}

#[test]
#[ignore = "one descriptive survey on learning lists only"]
fn learning_package_coverage() -> Result<()> {
    let mut groups = BTreeMap::<String, Summary>::new();
    for (deck, _) in partition::pinned()?.learn {
        let row = strip(&deck.main, &deck.format, &deck.leaders)?;
        for name in ["all", deck.format.as_str()] {
            groups
                .entry(name.to_owned())
                .or_default()
                .add(deck.family, &row)?;
        }
    }
    ensure!(groups.len() == LEARNING_TOTALS.len());
    for (name, expected) in LEARNING_TOTALS {
        groups[name].validate(expected)?;
    }
    for (name, group) in groups {
        println!(
            "package {name} total={:?} menus={:?}",
            group.total.totals(),
            group.menus
        );
        for (label, bucket) in LABELS.into_iter().zip(&group.classes) {
            println!("class {name} {label} {:?}", bucket.totals());
        }
        println!("without {name} forced {:?}", group.forced.totals());
        for (label, method) in ["even", "pips", "frozen"].into_iter().zip(&group.methods) {
            println!(
                "without {name} {label} {:?} mean={:?}",
                method.affected.totals(),
                method.family_mean()?
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
