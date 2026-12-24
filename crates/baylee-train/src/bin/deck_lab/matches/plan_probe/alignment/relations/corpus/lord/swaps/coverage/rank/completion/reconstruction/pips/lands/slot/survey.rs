//! Exhaustive learning-side registration counts. One masked slot per
//! physical basic, grouped by name only because copies are identical.
use super::super::{Group, partition};
use super::{BASICS, BTreeMap, CardIndex, Counts, Result, Shape, Slot, build, ensure, remove_one};

mod cases;
mod contrasts;

#[derive(Debug, PartialEq, Eq)]
enum Class {
    Unsupported,
    Empty,
    Missing,
    Single,
    OtherDemand,
    MixedDemand,
}

fn classify(slot: &Slot, answer: CardIndex) -> Class {
    if slot.menu.is_empty() {
        Class::Empty
    } else if !slot.menu.contains(&answer) {
        Class::Missing
    } else if slot.menu.len() == 1 {
        Class::Single
    } else if slot.features.demand[..5].iter().filter(|&&n| n > 0).count() >= 2 {
        Class::MixedDemand
    } else {
        Class::OtherDemand
    }
}

pub(super) fn shape(format: &str) -> Result<Option<Shape>> {
    Ok(match format {
        "commander" => Some(Shape::Commander),
        "constructed" => Some(Shape::Constructed),
        "highlander" => Some(Shape::Highlander),
        "starter_limited" => None,
        _ => anyhow::bail!("unexpected learning format"),
    })
}

fn tally(main: &Counts, leaders: &[CardIndex], format: &str) -> Result<[u64; 6]> {
    visit(main, leaders, format, |_, _| Ok(()))
}

fn visit(
    main: &Counts,
    leaders: &[CardIndex],
    format: &str,
    mut on_mixed: impl FnMut(&Slot, u64) -> Result<()>,
) -> Result<[u64; 6]> {
    visit_labeled(main, leaders, format, |slot, _, n| {
        on_mixed(slot, u64::from(n))
    })
}

fn visit_labeled(
    main: &Counts,
    leaders: &[CardIndex],
    format: &str,
    mut on_mixed: impl FnMut(&Slot, usize, u32) -> Result<()>,
) -> Result<[u64; 6]> {
    let shape = shape(format)?;
    let mut groups = [0u64; 6];
    for answer in BASICS {
        let Some(&n) = main.get(&answer) else {
            continue;
        };
        let rest = remove_one(main, answer)?;
        let bucket = if let Some(mode) = shape {
            let slot = build(&rest, mode, leaders)?;
            let class = classify(&slot, answer);
            if class == Class::MixedDemand {
                let target = slot
                    .menu
                    .iter()
                    .position(|&id| id == answer)
                    .ok_or_else(|| anyhow::anyhow!("eligible slot lacks target"))?;
                on_mixed(&slot, target, n)?;
            }
            class
        } else {
            Class::Unsupported
        };
        groups[bucket as usize] += u64::from(n);
    }
    let total: u64 = main
        .iter()
        .filter(|(id, _)| BASICS.contains(id))
        .map(|(_, n)| u64::from(*n))
        .sum();
    ensure!(groups.iter().sum::<u64>() == total);
    Ok(groups)
}

#[derive(Default)]
struct Support {
    copies: u64,
    group: Group,
}

impl Support {
    fn record(&mut self, n: u64, family: u64) {
        if n != 0 {
            self.group.record(family);
            self.copies += n;
        }
    }
    fn totals(&self) -> (u64, usize, usize) {
        let (lists, families) = self.group.totals();
        (self.copies, lists, families)
    }
}

#[derive(Default)]
struct Report {
    lists: Group,
    no_basic: Group,
    all: Support,
    classes: [Support; 6],
}

impl Report {
    fn record(&mut self, groups: [u64; 6], family: u64) {
        self.lists.record(family);
        let copies = groups.iter().sum();
        if copies == 0 {
            self.no_basic.record(family);
        }
        self.all.record(copies, family);
        for (group, n) in self.classes.iter_mut().zip(groups) {
            group.record(n, family);
        }
    }
}

#[test]
fn separate_empty_missing_and_trivial_slots() -> Result<()> {
    use super::super::{FOREST, ISLAND, Main};
    let mut slot = Slot {
        features: Main::default(),
        menu: vec![],
    };
    assert_eq!(classify(&slot, FOREST), Class::Empty);
    slot.menu.push(ISLAND);
    assert_eq!(classify(&slot, FOREST), Class::Missing);
    assert_eq!(classify(&slot, ISLAND), Class::Single);
    slot.menu.push(FOREST);
    slot.features.demand = [0, 3, 0, 0, 0, 2];
    assert_eq!(classify(&slot, ISLAND), Class::OtherDemand);
    slot.features.demand[4] = 1;
    assert_eq!(classify(&slot, ISLAND), Class::MixedDemand);
    assert_eq!(classify(&slot, FOREST), Class::MixedDemand);
    let list = Counts::from([(ISLAND, 59), (FOREST, 1)]);
    assert_eq!(tally(&list, &[], "constructed")?, [0, 0, 0, 0, 60, 0]);
    assert_eq!(tally(&list, &[], "starter_limited")?, [60, 0, 0, 0, 0, 0]);
    assert!(tally(&list, &[], "unknown").is_err());
    Ok(())
}

#[test]
fn count_slots_and_deduplicate_families_independently() {
    let mut r = Report::default();
    r.record([0, 0, 0, 0, 5, 0], 1);
    r.record([0, 0, 0, 0, 1, 0], 1);
    r.record([0; 6], 2);
    assert_eq!(r.all.totals(), (6, 2, 1));
    assert_eq!(r.no_basic.totals(), (1, 1));
    assert_eq!(r.lists.totals(), (3, 2));
    assert_eq!(r.classes[4].totals(), (6, 2, 1));
}

pub(super) const LEARNING_TOTALS: [(&str, (u64, usize, usize)); 5] = [
    ("all", (16639, 762, 760)),
    ("commander", (5648, 225, 225)),
    ("constructed", (9818, 486, 485)),
    ("highlander", (1111, 46, 46)),
    ("starter_limited", (62, 5, 4)),
];

#[test]
#[ignore = "every learning registration, no scoring or diagnosis"]
fn training_basic_slots() -> Result<()> {
    let mut reports = BTreeMap::<String, Report>::new();
    for (deck, _) in partition::pinned()?.learn {
        let groups = tally(&deck.main, &deck.leaders, &deck.format)?;
        for name in ["all", deck.format.as_str()] {
            reports
                .entry(name.to_owned())
                .or_default()
                .record(groups, deck.family);
        }
    }
    ensure!(reports.len() == 5);
    for (name, expected) in LEARNING_TOTALS {
        let r = &reports[name];
        let (lists, families) = r.lists.totals();
        let all = r.all.totals();
        let none = r.no_basic.totals();
        ensure!((all.0, lists, families) == expected && lists == all.1 + none.0);
        let groups = r.classes.each_ref().map(Support::totals);
        ensure!(groups.iter().map(|g| g.0).sum::<u64>() == all.0);
        let [unsupported, empty, missing, single, other, mixed] = groups;
        println!(
            "basic slots {name} all={all:?} none={none:?} unsupported={unsupported:?} empty={empty:?} missing={missing:?} single={single:?} other={other:?} mixed={mixed:?}"
        );
    }
    Ok(())
}
