//! Descriptive only. Report a method only after the complete paired
//! population has passed the archived controls. No model selection.
use super::super::super::super::{
    BASICS, CardIndex, Counts, Package,
    groups::{Count, LEARNING_TOTALS, partition, strip_basics},
    prepare,
};
use super::super::paired;
use super::{BTreeMap, Cohorts, Method, Ratio, Result, Row, ensure};

mod pins;

#[derive(Default)]
struct Survey {
    methods: Cohorts,
    total: Count,
    unsupported: Count,
    empty: Count,
    forced: Count,
    choice: Count,
    affected: [Count; 4],
    menus: BTreeMap<(usize, usize), usize>,
}

struct Input {
    open: u32,
    row: Row,
    menu: Option<(usize, usize)>,
}

fn evaluate(full: &Counts, format: &str, leaders: &[CardIndex]) -> Result<Input> {
    let (rest, open) = strip_basics(full)?;
    let row = paired(&rest, open, format, leaders)?;
    // Independently check the support of the menu, without scoring the
    // observed distribution or passing it back into the allocation.
    let menu = if matches!(row, Row::Choice { .. }) {
        let Package::Choice(slot) = prepare(&rest, open, format, leaders)? else {
            anyhow::bail!("missing menu")
        };
        let matching = BASICS
            .iter()
            .zip(slot.features.demand)
            .filter(|(land, n)| *n > 0 && slot.menu.contains(land))
            .count();
        ensure!(matching > 0);
        Some((slot.menu.len(), matching))
    } else {
        None
    };
    Ok(Input { open, row, menu })
}

impl Survey {
    fn add(&mut self, family: u64, input: &Input) -> Result<()> {
        let Input { open, row, menu } = input;
        let mut affected = |i: usize, n| {
            if n > 0 {
                self.affected[i].add(family, n);
            }
        };
        match row {
            Row::Excluded(Package::Unsupported) => self.unsupported.add(family, *open),
            Row::Excluded(Package::NoSlots) => self.empty.add(family, *open),
            Row::Excluded(reason) => anyhow::bail!("new exclusion {reason:?}"),
            Row::Forced { only, .. } => {
                self.forced.add(family, *open);
                affected(0, only.without_fixed());
            }
            Row::Choice {
                even, pips, frozen, ..
            } => {
                self.choice.add(family, *open);
                *self
                    .menus
                    .entry(menu.ok_or_else(|| anyhow::anyhow!("missing menu"))?)
                    .or_default() += 1;
                affected(1, even.without_fixed());
                affected(2, pips.without_fixed());
                affected(3, frozen.without_fixed());
            }
        }
        self.total.add(family, *open);
        self.methods.add(family, row)
    }

    fn methods(&self) -> [(&'static str, &Method); 4] {
        let m = &self.methods;
        [
            ("forced", &m.forced),
            ("even", &m.even),
            ("pips", &m.pips),
            ("frozen", &m.frozen),
        ]
    }
}

fn metrics(m: &Method) -> [(&'static str, &Ratio); 9] {
    [
        ("without_fixed", &m.without_fixed),
        ("main_only", &m.main_only),
        ("leaders_only", &m.leaders_only),
        ("both", &m.both),
        ("unobserved", &m.unobserved),
        ("before", &m.covered_before),
        ("gain", &m.newly_covered),
        ("after", &m.covered_after),
        ("unresolved", &m.unresolved),
    ]
}

fn decomposition(total: &Ratio, parts: &[&Ratio], whole: bool) -> Result<()> {
    for p in parts {
        ensure!(p.denominator == total.denominator && p.families.len() == total.families.len());
        for (family, f) in &total.families {
            ensure!(
                p.families
                    .get(family)
                    .is_some_and(|v| (v.observed, v.missing) == (f.observed, f.missing))
            );
        }
    }
    let expected = if whole {
        total.denominator
    } else {
        total.numerator
    };
    ensure!(parts.iter().map(|p| p.numerator).sum::<u64>() == expected);
    if let Some(mean) = total.estimate().mean {
        let sum = parts
            .iter()
            .map(|p| p.estimate().mean.unwrap_or(f64::NAN))
            .sum::<f64>();
        ensure!((sum - if whole { 1.0 } else { mean }).abs() < 1e-12);
    }
    Ok(())
}

#[test]
#[ignore = "one isolated learning-only description of price and source coverage"]
fn learning_supply_coverage() -> Result<()> {
    let mut groups = BTreeMap::<String, Survey>::new();
    for (deck, _) in partition::pinned()?.learn {
        let input = evaluate(&deck.main, &deck.format, &deck.leaders)?;
        for name in ["all", deck.format.as_str()] {
            groups
                .entry(name.to_owned())
                .or_default()
                .add(deck.family, &input)?;
        }
    }
    ensure!(groups.len() == LEARNING_TOTALS.len());
    for (name, total) in LEARNING_TOTALS {
        let group = groups
            .get(name)
            .ok_or_else(|| anyhow::anyhow!("missing {name}"))?;
        ensure!(group.total.totals() == total);
        pins::check(name, group)?;
    }
    for (name, g) in groups {
        println!(
            "supply {name} total={:?} unsupported={:?} no_slots={:?} forced={:?} choice={:?}",
            g.total.totals(),
            g.unsupported.totals(),
            g.empty.totals(),
            g.forced.totals(),
            g.choice.totals()
        );
        for (label, m) in g.methods() {
            println!("{name} {label} free={} outside={}", m.free, m.outside);
            for (key, ratio) in metrics(m) {
                println!("{name} {label} {key} {:?}", ratio.estimate());
            }
        }
    }
    Ok(())
}

#[test]
fn hiding_all_basics_preserves_rows_and_detects_broken_sums() -> Result<()> {
    use baylee_core::generated::index::{COUNTERSPELL, ISLAND, PLAINS, WASTES};
    let mut survey = Survey::default();
    let mut rest = Counts::from([(COUNTERSPELL, 1), (WASTES, 55), (ISLAND, 4)]);
    let a = evaluate(&rest, "constructed", &[])?;
    rest.insert(ISLAND, 1);
    rest.insert(PLAINS, 3);
    let b = evaluate(&rest, "constructed", &[])?;
    ensure!(a.row == b.row && a.menu == b.menu && a.open == 4);
    survey.add(5, &a)?;
    survey.add(5, &b)?;
    ensure!(survey.choice.totals() == (8, 2, 1) && survey.menus[&(5, 1)] == 2);
    ensure!(pins::check("all", &survey).is_err());
    let m = &mut survey.methods.even;
    pins::validate(m, (8, 2, 1))?;
    m.unobserved.numerator += 1;
    ensure!(pins::validate(m, (8, 2, 1)).is_err());
    Ok(())
}
