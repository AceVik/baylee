//! Learning partition only. Check the original population and static cost
//! totals before releasing any window estimates. No fitting or selection.
use super::super::super::super::groups::{Count, LEARNING_TOTALS, partition, strip_basics};
use super::super::super::{Coverage, Spells};
use super::super::{CardIndex, Comparison, Counts, Package, Proposal, compare, from_comparison};
use super::{BTreeMap, Cohort, Groups, Result, ensure};

mod pins;

#[derive(Debug, PartialEq, Eq)]
struct Costs<const N: usize> {
    positive: u64,
    free: u64,
    outside: u64,
    before: u64,
    after: [u64; N],
    without_fixed: [u64; N],
}

impl<const N: usize> Default for Costs<N> {
    fn default() -> Self {
        Self {
            positive: 0,
            free: 0,
            outside: 0,
            before: 0,
            after: [0; N],
            without_fixed: [0; N],
        }
    }
}
impl<const N: usize> Costs<N> {
    fn record(
        &mut self,
        rest: &Counts,
        open: u32,
        before: &Spells,
        proposals: [&Proposal; N],
    ) -> Result<()> {
        for (i, p) in proposals.iter().enumerate() {
            ensure!(p.after.keys().eq(before.keys()));
            self.without_fixed[i] += u64::from(open - p.places.fixed_main);
        }
        for (&id, &copies) in rest {
            let n = u64::from(copies);
            match before.get(&id) {
                None => self.outside += n,
                Some(Coverage::NoCost) => self.free += n,
                Some(old) => {
                    self.positive += n;
                    self.before += n * u64::from(matches!(old, Coverage::Reserve(_)));
                    for (i, p) in proposals.iter().enumerate() {
                        self.after[i] +=
                            n * u64::from(matches!(p.after[&id], Coverage::Reserve(_)));
                    }
                }
            }
        }
        Ok(())
    }
}

#[derive(Default)]
struct Survey {
    all: Count,
    unsupported: Count,
    empty: Count,
    forced: Count,
    choice: Count,
    only: Costs<1>,
    alternatives: Costs<3>,
    groups: Groups,
}

fn record(
    groups: &mut BTreeMap<String, Survey>,
    family: u64,
    full: &Counts,
    format: &str,
    leaders: &[CardIndex],
) -> Result<()> {
    let (rest, open) = strip_basics(full)?;
    let comparison = compare(&rest, open, format, leaders)?;
    // Both checks consume exactly the same proposals, with no second
    // allocation and no access to the original basic-land distribution.
    for name in ["all", format] {
        let g = groups.entry(name.to_owned()).or_default();
        g.all.add(family, open);
        match &comparison {
            Comparison::Excluded(Package::Unsupported) => g.unsupported.add(family, open),
            Comparison::Excluded(Package::NoSlots) => g.empty.add(family, open),
            Comparison::Excluded(reason) => anyhow::bail!("unexpected exclusion {reason:?}"),
            Comparison::Forced { before, only } => {
                g.forced.add(family, open);
                g.only.record(&rest, open, before, [only])?;
            }
            Comparison::Choice {
                before,
                even,
                pips,
                frozen,
            } => {
                g.choice.add(family, open);
                g.alternatives
                    .record(&rest, open, before, [even, pips, frozen])?;
            }
        }
    }
    let row = from_comparison(&rest, open, comparison)?;
    for name in ["all", format] {
        let g = groups.get_mut(name).expect("cohort created above");
        g.groups.add(family, &row)?;
    }
    Ok(())
}

fn report<const N: usize>(
    name: &str,
    label: &str,
    cohort: &Cohort<N>,
    costs: &Costs<N>,
) -> Result<()> {
    let eligible = cohort.0[0].copies;
    println!(
        "{name} {label} eligible={eligible} above_four={} free={} outside={}",
        costs.positive - eligible,
        costs.free,
        costs.outside
    );
    for (key, metric) in ["all", "mv1", "mv2", "mv3", "mv4"]
        .into_iter()
        .zip(&cohort.0)
    {
        println!("{name} {label} {key} {:?}", metric.estimate()?);
    }
    Ok(())
}

#[test]
#[ignore = "single descriptive check of fixed draw windows on learning lists"]
fn learning_draw_windows() -> Result<()> {
    let mut groups = BTreeMap::new();
    for (deck, _) in partition::pinned()?.learn {
        record(
            &mut groups,
            deck.family,
            &deck.main,
            &deck.format,
            &deck.leaders,
        )?;
    }
    ensure!(groups.len() == LEARNING_TOTALS.len());
    for (name, total) in LEARNING_TOTALS {
        let g = groups
            .get(name)
            .ok_or_else(|| anyhow::anyhow!("missing {name}"))?;
        ensure!(g.all.totals() == total);
        pins::check(name, g)?;
    }
    println!("windows k=5+mv,6+mv conditional on one specified spell copy");
    for (name, g) in groups {
        println!(
            "windows {name} all={:?} unsupported={:?} empty={:?} forced={:?} choice={:?}",
            g.all.totals(),
            g.unsupported.totals(),
            g.empty.totals(),
            g.forced.totals(),
            g.choice.totals()
        );
        report(&name, "forced", &g.groups.forced, &g.only)?;
        report(&name, "even,pips,frozen", &g.groups.choice, &g.alternatives)?;
    }
    Ok(())
}

#[test]
fn keep_all_hidden_basics_out_of_the_paired_measurement() -> Result<()> {
    use baylee_core::generated::index::{COUNTERSPELL, ISLAND, PLAINS, WASTES};
    let mut deck = Counts::from([(COUNTERSPELL, 1), (WASTES, 35), (ISLAND, 24)]);
    let mut groups = BTreeMap::new();
    record(&mut groups, 3, &deck, "constructed", &[])?;
    let first = groups["all"].groups.choice.0[0].estimate()?.mean;
    deck.insert(ISLAND, 1);
    deck.insert(PLAINS, 23);
    record(&mut groups, 3, &deck, "constructed", &[])?;
    let g = &groups["all"];
    ensure!(
        g.choice.totals() == (48, 2, 1)
            && g.alternatives.positive == 2
            && g.alternatives.outside == 70
    );
    ensure!(g.groups.choice.0[0].estimate()?.mean == first && first.is_some());
    pins::validate(&g.groups.choice, &g.alternatives, (48, 2, 1))?;
    ensure!(pins::check("all", g).is_err());
    let invalid = Costs::<3> {
        positive: 1,
        ..Default::default()
    };
    ensure!(pins::validate(&g.groups.choice, &invalid, (48, 2, 1)).is_err());
    Ok(())
}
