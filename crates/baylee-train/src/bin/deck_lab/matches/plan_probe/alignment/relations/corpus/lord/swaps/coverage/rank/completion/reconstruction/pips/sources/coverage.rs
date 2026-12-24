//! How many arbitrary known land copies can disappear while every
//! fixed symbol can still be assigned to its own source?
use super::super::{Result, ensure};
use super::{Source, source};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in super::super) enum Coverage {
    NoCost,
    Unknown,
    Reserve(usize),
}

pub(super) fn coverage(supply: &[Source], pips: [u8; 6], value: usize) -> Result<Coverage> {
    ensure!(supply.iter().all(|s| (1..64).contains(&s.0)));
    let fixed = pips.map(usize::from);
    ensure!(fixed.iter().sum::<usize>() <= value);
    if value == 0 {
        return Ok(Coverage::NoCost);
    }
    // Any generic symbol can use any source. The tightest constraint
    // including generic symbols therefore accounts for the whole cost.
    let Some(mut reserve) = supply.len().checked_sub(value) else {
        return Ok(Coverage::Unknown);
    };
    let mut required = 0u8;
    for (i, &n) in fixed.iter().enumerate() {
        if n != 0 {
            required |= 1 << i;
        }
    }
    // Hall's condition. Symbols of the same kind have identical
    // neighbours, so the tightest subset takes all copies of each
    // included kind. Removing one land can reduce any bound by one.
    let mut subset = required;
    while subset != 0 {
        let needed = fixed
            .iter()
            .enumerate()
            .filter_map(|(i, &n)| (subset & (1 << i) != 0).then_some(n))
            .sum::<usize>();
        let available = supply.iter().filter(|s| s.0 & subset != 0).count();
        let Some(spare) = available.checked_sub(needed) else {
            return Ok(Coverage::Unknown);
        };
        reserve = reserve.min(spare);
        subset = (subset - 1) & required;
    }
    Ok(Coverage::Reserve(reserve))
}

#[test]
fn shared_choices_and_generic_units_compete_for_physical_copies() -> Result<()> {
    use Coverage::{NoCost, Reserve, Unknown};
    use baylee_core::generated::index::{TUNDRA, WASTES};
    let dual = source(TUNDRA).unwrap();
    let colorless = source(WASTES).unwrap();
    let wu = [1, 1, 0, 0, 0, 0];
    let c = [0, 0, 0, 0, 0, 1];
    let lands = [dual, dual, colorless];
    assert_eq!(coverage(&[dual], wu, 2)?, Unknown);
    assert_eq!(coverage(&[dual, colorless], wu, 2)?, Unknown);
    assert_eq!(coverage(&lands, wu, 2)?, Reserve(0));
    assert_eq!(coverage(&lands, wu, 3)?, Reserve(0));
    assert_eq!(coverage(&lands, wu, 4)?, Unknown);
    assert_eq!(coverage(&[dual; 3], wu, 2)?, Reserve(1));
    assert_eq!(coverage(&[dual; 3], c, 1)?, Unknown);
    assert_eq!(coverage(&lands, c, 1)?, Reserve(0));
    assert_eq!(coverage(&lands, [0; 6], 1)?, Reserve(2));
    assert_eq!(coverage(&[], [0; 6], 0)?, NoCost);
    assert!(coverage(&lands, wu, 1).is_err());
    assert!(coverage(&[Source(0)], c, 1).is_err());
    assert!(coverage(&[Source(64)], c, 1).is_err());
    Ok(())
}

// Independent small oracle. Try every way to pay and every set of lost
// copies. Each generic symbol is represented as a six-way choice.
fn assign(supply: &[Source], symbols: &[u8], used: usize) -> bool {
    let Some((&symbol, rest)) = symbols.split_first() else {
        return true;
    };
    supply.iter().enumerate().any(|(i, s)| {
        used & (1 << i) == 0 && s.0 & symbol != 0 && assign(supply, rest, used | (1 << i))
    })
}

fn brute(supply: &[Source], symbols: &[u8]) -> Coverage {
    if symbols.is_empty() {
        return Coverage::NoCost;
    }
    let lost = (0..1usize << supply.len())
        .filter(|&removed| !assign(supply, symbols, removed))
        .map(|mask| mask.count_ones() as usize)
        .min()
        .unwrap();
    lost.checked_sub(1)
        .map_or(Coverage::Unknown, Coverage::Reserve)
}

#[test]
fn every_small_supply_matches_exhaustive_removal_and_payment() -> Result<()> {
    // All ordered supplies of up to three copies drawn from W, U, W/U
    // and C. Include repeated pips and costs larger than the supply.
    let mut cases = 0;
    for count in 0..=3 {
        for code in 0..4usize.pow(count) {
            let lands = (0..count)
                .map(|i| Source([1, 2, 3, 32][(code >> (2 * i)) & 3]))
                .collect::<Vec<_>>();
            for cost in 0..256 {
                let [w, u, c, generic] = [0, 2, 4, 6].map(|i| ((cost >> i) & 3) as u8);
                let mut symbols = Vec::new();
                for (n, mask) in [(w, 1), (u, 2), (c, 32), (generic, 63)] {
                    symbols.extend(std::iter::repeat_n(mask, usize::from(n)));
                }
                let actual = coverage(&lands, [w, u, 0, 0, 0, c], symbols.len())?;
                assert_eq!(actual, brute(&lands, &symbols), "{lands:?} {symbols:?}");
                cases += 1;
            }
        }
    }
    assert_eq!(cases, 21760);
    Ok(())
}
