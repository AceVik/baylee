//! Independent small check. Try every injection of ordered mana symbols
//! into individual lands. Each spare land can cover one generic symbol.
use super::{PrintedSupply, classify};

const ANY: usize = 6;

fn assign(cost: &[usize], units: &mut [usize]) -> [usize; 6] {
    let Some((&first, rest)) = cost.split_first() else {
        return [0; 6];
    };
    (0..units.len())
        .map(|pick| {
            units.swap(0, pick);
            let mut short = assign(rest, &mut units[1..]);
            if first != ANY && units[0] != first {
                short[first] += 1;
            }
            units.swap(0, pick);
            short
        })
        .min_by_key(|s| s.iter().sum::<usize>())
        .expect("at least one remaining source")
}

fn exhaustive(cost: &[usize], units: &mut [usize]) -> PrintedSupply {
    if units.len() < cost.len() {
        return PrintedSupply::TooFew(cost.len() - units.len());
    }
    match assign(cost, units) {
        [0, 0, 0, 0, 0, 0] => PrintedSupply::Covered,
        short => PrintedSupply::Missing(short),
    }
}

fn sequences(kinds: usize) -> Vec<Vec<usize>> {
    let mut out = vec![vec![]];
    let mut start = 0;
    for _ in 0..3 {
        let end = out.len();
        for row in start..end {
            for i in 0..kinds {
                let mut next = out[row].clone();
                next.push(i);
                out.push(next);
            }
        }
        start = end;
    }
    out
}

#[test]
fn every_short_ordered_cost_and_single_mana_supply() {
    let mut cases = 0;
    let mut sources = sequences(6);
    for cost in sequences(7) {
        let mut pips = [0u8; 6];
        for &kind in &cost {
            if kind != ANY {
                pips[kind] += 1;
            }
        }
        for units in &mut sources {
            let mut counts = [0usize; 6];
            for &kind in units.iter() {
                counts[kind] += 1;
            }
            assert_eq!(
                classify(pips, cost.len(), counts),
                exhaustive(&cost, units),
                "{cost:?} {units:?}"
            );
            cases += 1;
        }
    }
    assert_eq!(cases, 103_600);
}

#[test]
fn reject_contradictory_cost_or_overflow() {
    assert_eq!(
        classify([1, 1, 0, 0, 0, 0], 1, [1; 6]),
        PrintedSupply::Unknown
    );
    assert_eq!(
        classify([0; 6], 1, [usize::MAX, 0, 0, 0, 0, 1]),
        PrintedSupply::Unknown
    );
}
