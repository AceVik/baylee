//! Whole-menu coverage on fixed learning cases only. An unresolved
//! candidate masks all options. A measured zero reserve stays visible.
use super::super::super::super::{super::survey::Support, partition};
use super::super::super::{BTreeMap, Trial, context, coverage};
use super::super::{BTreeSet, CardIndex, Result, ensure, printed, requirements};
use super::{
    coverage::{Coverage, coverage as capacity},
    source,
};

mod controls;
mod reversals;

#[derive(Debug, PartialEq, Eq)]
enum Menu {
    UnresolvedCost,
    Free,
    UnknownSupply,
    Known(Vec<usize>),
}

fn reserves(rest: &[CardIndex], options: &[CardIndex]) -> Result<Menu> {
    let ids: BTreeSet<_> = options.iter().copied().collect();
    ensure!(rest.iter().all(|id| !ids.contains(id)));
    let Some(costs) = requirements(options)? else {
        return Ok(Menu::UnresolvedCost);
    };
    let (value, _, _) =
        printed::key(options[0]).ok_or_else(|| anyhow::anyhow!("missing fixed cost"))?;
    let lands: Vec<_> = rest.iter().copied().filter_map(source).collect();
    let mut values = Vec::with_capacity(options.len());
    for cost in costs {
        match capacity(&lands, cost, usize::try_from(value)?)? {
            Coverage::NoCost => return Ok(Menu::Free),
            Coverage::Unknown => return Ok(Menu::UnknownSupply),
            Coverage::Reserve(n) => values.push(n),
        }
    }
    ensure!(values.len() == options.len());
    Ok(Menu::Known(values))
}

#[test]
fn same_supply_for_all_options_without_target_or_order() -> Result<()> {
    use baylee_core::generated::index::{
        AZORIUS_GUILDGATE, FOREST, GRIZZLY_BEARS, ISLAND, KALONIAN_TUSKER,
    };
    let menu = [GRIZZLY_BEARS, KALONIAN_TUSKER];
    let reversed = [KALONIAN_TUSKER, GRIZZLY_BEARS];
    let deck = [FOREST, FOREST, ISLAND];
    assert_eq!(reserves(&deck, &menu)?, Menu::Known(vec![1, 0]));
    assert_eq!(
        reserves(&[ISLAND, FOREST, FOREST], &reversed)?,
        Menu::Known(vec![0, 1])
    );
    for options in [menu, reversed] {
        assert_eq!(
            reserves(&[FOREST, ISLAND, AZORIUS_GUILDGATE], &options)?,
            Menu::UnknownSupply
        );
        assert!(reserves(&[FOREST, GRIZZLY_BEARS], &options).is_err());
    }
    Ok(())
}

#[derive(Default)]
struct Distribution {
    total: Support,
    options: usize,
    groups: [Support; 5],
    controls: [Support; 2],
}

#[test]
#[ignore = "learning-only source coverage, no ranking or diagnosis"]
fn training_source_coverage() -> Result<()> {
    let split = partition::pinned()?;
    let mut reports = BTreeMap::<String, Distribution>::new();
    let mut flips = reversals::Survey::default();
    let census = coverage::learning_only(&split, |deck, ready| {
        let mut groups = [0; 5];
        let mut matches = [0; 2];
        let mut size = 0;
        for trial in ready {
            let Trial::Ready { options, target } = trial else {
                anyhow::bail!("uncovered slot in source survey");
            };
            let rest = context::residual(deck, *target)?;
            let menu: Vec<_> = options.keys().copied().collect();
            let class = match reserves(&rest, &menu)? {
                Menu::UnresolvedCost => 0,
                Menu::Free => 1,
                Menu::UnknownSupply => 2,
                Menu::Known(values) if values.windows(2).all(|p| p[0] == p[1]) => 3,
                Menu::Known(values) => {
                    let costs = requirements(&menu)?.ok_or_else(|| anyhow::anyhow!("lost cost"))?;
                    let (value, identity, _) =
                        printed::key(menu[0]).ok_or_else(|| anyhow::anyhow!("missing key"))?;
                    flips.record(
                        (deck.format.clone(), value, identity),
                        deck.family,
                        &costs,
                        &values,
                    )?;
                    for (n, hit) in matches
                        .iter_mut()
                        .zip(controls::contrasts(&costs, &values)?)
                    {
                        *n += usize::from(hit);
                    }
                    4
                }
            };
            groups[class] += 1;
            size += menu.len();
        }
        for key in ["all", deck.format.as_str()] {
            let dist = reports.entry(key.to_owned()).or_default();
            dist.total.record(ready.len(), deck.family);
            dist.options += size;
            for (bucket, n) in dist.groups.iter_mut().zip(groups) {
                bucket.record(n, deck.family);
            }
            for (bucket, n) in dist.controls.iter_mut().zip(matches) {
                bucket.record(n, deck.family);
            }
        }
        Ok(())
    })?;
    ensure!(reports.keys().eq(census.keys()) && reports.len() == coverage::READY.len());
    for (name, [pin, _]) in coverage::READY {
        let report = &reports[name];
        let (slots, lists, families) = report.total.totals();
        ensure!((slots, lists, families, report.options) == pin);
        ensure!(census[name][0].ready() == (report.total.totals(), report.options));
        ensure!(census[name][1].ready() == ((0, 0, 0), 0));
        let [cost, free, supply, same, distinct] = report.groups.each_ref().map(Support::totals);
        ensure!(cost.0 + free.0 + supply.0 + same.0 + distinct.0 == slots);
        let [total, swap] = report.controls.each_ref().map(Support::totals);
        ensure!(swap.0 <= total.0 && total.0 <= distinct.0);
        ensure!(swap.2 <= total.2 && total.2 <= distinct.2);
        let (seen, cases, lineages) = flips.counts(name);
        ensure!(seen == distinct.0 && cases <= seen && lineages <= distinct.2);
        println!("reversed {name} distinct={seen} slots={cases} families={lineages}");
        println!(
            "controlled {name} distinct={distinct:?} same_total={total:?} color_swap={swap:?}"
        );
        println!(
            "sources {name} ready={pin:?} cost={cost:?} free={free:?} supply={supply:?} same={same:?} distinct={distinct:?}"
        );
    }
    Ok(())
}
