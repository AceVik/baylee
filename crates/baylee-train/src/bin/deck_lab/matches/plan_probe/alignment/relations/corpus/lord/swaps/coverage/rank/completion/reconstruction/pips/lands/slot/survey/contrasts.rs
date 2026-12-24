//! Does printed spell demand distinguish two colours even when their
//! remaining basic-land counts are tied or point the other way? Both
//! colours must be demanded. No selection by the hidden land.
use super::{BASICS, BTreeMap, Result, Slot, Support, ensure, partition, visit};

fn contrasts(slot: &Slot) -> Result<[bool; 3]> {
    let mut colors = Vec::new();
    for &id in &slot.menu {
        let i = BASICS
            .iter()
            .position(|&b| b == id)
            .ok_or_else(|| anyhow::anyhow!("unknown basic"))?;
        ensure!(!colors.contains(&i));
        colors.push(i);
    }
    let supply = slot.features.basics;
    let demand = slot.features.demand;
    let mut tied = false;
    let mut reversed = false;
    for &i in &colors {
        for &j in &colors {
            if demand[i] > demand[j] && demand[j] > 0 {
                tied |= supply[i] == supply[j];
                reversed |= supply[i] < supply[j];
            }
        }
    }
    Ok([tied, reversed, tied || reversed])
}

#[test]
fn positive_demands_only_and_each_slot_counts_once() -> Result<()> {
    use super::super::super::{FOREST, ISLAND, Main, PLAINS};
    let mut slot = Slot {
        features: Main {
            basics: [3, 3, 0, 0, 5],
            demand: [6, 5, 0, 0, 4, 0],
            ..Main::default()
        },
        menu: vec![PLAINS, ISLAND, FOREST],
    };
    assert_eq!(contrasts(&slot)?, [true, true, true]);
    slot.menu.reverse();
    assert_eq!(contrasts(&slot)?, [true, true, true]);
    slot.features.demand[4] = 0;
    assert_eq!(contrasts(&slot)?, [true, false, true]);
    slot.features.basics[1] = 4;
    assert_eq!(contrasts(&slot)?, [false, true, true]);
    slot.features.demand[1] = 6;
    assert_eq!(contrasts(&slot)?, [false; 3]);
    slot.menu.push(ISLAND);
    assert!(contrasts(&slot).is_err());
    Ok(())
}

#[test]
#[ignore = "count demand contrasts only in the locked mixed-demand learning slots"]
fn training_basic_contrasts() -> Result<()> {
    let mut reports = BTreeMap::<String, [Support; 4]>::new();
    for (deck, _) in partition::pinned()?.learn {
        let mut counts = [0u64; 4];
        let groups = visit(&deck.main, &deck.leaders, &deck.format, |slot, n| {
            counts[0] += n;
            for (bucket, hit) in counts[1..].iter_mut().zip(contrasts(slot)?) {
                if hit {
                    *bucket += n;
                }
            }
            Ok(())
        })?;
        ensure!(counts[0] == groups[super::Class::MixedDemand as usize]);
        for name in ["all", deck.format.as_str()] {
            let r = reports.entry(name.to_owned()).or_default();
            for (bucket, n) in r.iter_mut().zip(counts) {
                bucket.record(n, deck.family);
            }
        }
    }
    ensure!(reports.len() == 5);
    for (name, pin) in [
        ("all", (12171, 558, 558)),
        ("commander", (3941, 155, 155)),
        ("constructed", (7226, 363, 363)),
        ("highlander", (1004, 40, 40)),
        ("starter_limited", (0, 0, 0)),
    ] {
        let [all, tied, reversed, either] = reports[name].each_ref().map(Support::totals);
        ensure!(all == pin && either.0 <= all.0 && tied.0 <= either.0 && reversed.0 <= either.0);
        println!(
            "basic demand {name} mixed={all:?} tied={tied:?} reversed={reversed:?} union={either:?}"
        );
    }
    Ok(())
}
