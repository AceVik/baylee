//! Sole source of paired learning rows. No caller-supplied partition,
//! target selection, optimizer or access to the diagnostic registrations.
use super::super::{BTreeMap, Support, partition};
use super::{Case, Result, cases, ensure};

mod fit;

struct Registration {
    family: u64,
    cases: Vec<Case>,
}

#[derive(Default)]
struct Inventory {
    support: Support,
    groups: usize,
    menus: [u64; 4],
}

impl Inventory {
    fn record(&mut self, list: &Registration) -> Result<()> {
        let mut copies = 0;
        for case in &list.cases {
            ensure!((2..=5).contains(&case.both.len()));
            self.menus[case.both.len() - 2] += u64::from(case.copies);
            copies += u64::from(case.copies);
        }
        self.groups += list.cases.len();
        self.support.record(copies, list.family);
        Ok(())
    }
}

fn prepare() -> Result<(Vec<Registration>, BTreeMap<String, Inventory>)> {
    let mut lists = Vec::new();
    let mut reports = BTreeMap::<String, Inventory>::new();
    for (deck, _) in partition::pinned()?.learn {
        let list = Registration {
            family: deck.family,
            cases: cases(&deck.main, &deck.leaders, &deck.format)?,
        };
        for name in ["all", deck.format.as_str()] {
            reports.entry(name.to_owned()).or_default().record(&list)?;
        }
        if !list.cases.is_empty() {
            lists.push(list);
        }
    }
    ensure!(reports.len() == 5);
    for (name, pin, groups, menus) in [
        ("all", (12171, 558, 558), 1294, [1556, 1981, 50, 8584]),
        ("commander", (3941, 155, 155), 405, [1556, 1981, 50, 354]),
        ("constructed", (7226, 363, 363), 787, [0, 0, 0, 7226]),
        ("highlander", (1004, 40, 40), 102, [0, 0, 0, 1004]),
        ("starter_limited", (0, 0, 0), 0, [0; 4]),
    ] {
        let r = reports
            .get(name)
            .ok_or_else(|| anyhow::anyhow!("missing {name}"))?;
        ensure!(
            r.support.totals() == pin
                && r.groups == groups
                && r.menus == menus
                && r.menus.iter().sum::<u64>() == pin.0,
            "changed learning slots for {name}"
        );
    }
    ensure!(lists.len() == reports["all"].support.totals().1);
    ensure!(
        (uniform(&lists)? - 1.437_064_399_171_20).abs() < 1e-12,
        "changed uniform baseline"
    );
    Ok((lists, reports))
}

// Independent uniform loss by physical copies. Test separately from
// the optimizer path so a wrong normalization cannot validate itself.
fn uniform(lists: &[Registration]) -> Result<f64> {
    let mut by_family = BTreeMap::<u64, Vec<f64>>::new();
    for list in lists {
        let mut sum = 0.0;
        let mut n = 0.0;
        for case in &list.cases {
            let count = f64::from(case.copies);
            let choices = f64::from(u32::try_from(case.both.len())?);
            sum += count * choices.ln();
            n += count;
        }
        ensure!(n > 0.0);
        by_family.entry(list.family).or_default().push(sum / n);
    }
    ensure!(!by_family.is_empty());
    let mut total = 0.0;
    for group in by_family.values() {
        total += group.iter().sum::<f64>() / f64::from(u32::try_from(group.len())?);
    }
    Ok(total / f64::from(u32::try_from(by_family.len())?))
}

#[test]
fn uniform_reference_counts_copies_then_lists_then_families() -> Result<()> {
    let sample = |n, copies| Case {
        both: vec![[0.0; 2]; n],
        remaining: vec![[0.0; 2]; n],
        target: 0,
        copies,
    };
    let lists = [
        Registration {
            family: 4,
            cases: vec![sample(2, 3), sample(4, 1)],
        },
        Registration {
            family: 4,
            cases: vec![sample(2, 5)],
        },
        Registration {
            family: 9,
            cases: vec![sample(4, 2)],
        },
    ];
    // In bits the list means are 1.25, 1, 2. Family means are 1.125 and 2.
    assert!((uniform(&lists)? - 1.5625 * std::f64::consts::LN_2).abs() < 1e-14);
    assert!(uniform(&[]).is_err());
    Ok(())
}

#[test]
#[ignore = "verify only paired learning inputs and the uniform reference"]
fn prepared_land_training() -> Result<()> {
    let (lists, reports) = prepare()?;
    for (name, r) in reports {
        println!(
            "paired {name} support={:?} groups={} menu_sizes_2_to_5={:?}",
            r.support.totals(),
            r.groups,
            r.menus
        );
    }
    println!("uniform learning NLL={:.14}", uniform(&lists)?);
    Ok(())
}
