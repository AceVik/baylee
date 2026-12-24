//! Exhaust physical subsets directly and use Hall's criterion on each.
//! No shared state transitions or binomial arithmetic with the sampler.
use super::super::coverage::{Coverage, coverage};
use super::{Result, Source, command_zone, samples};

pub(super) fn enumerate(
    population: &[Option<Source>],
    pips: [u8; 6],
    value: usize,
) -> Result<Vec<(u128, u128)>> {
    assert!(population.len() <= 12);
    let mut by_draw = vec![(0u128, 0u128); population.len() + 1];
    let mut drawn = Vec::new();
    for subset in 0..(1usize << population.len()) {
        drawn.clear();
        for (i, &card) in population.iter().enumerate() {
            if subset & (1 << i) != 0 {
                drawn.extend(card);
            }
        }
        let (hits, total) = &mut by_draw[subset.count_ones() as usize];
        *total += 1;
        if matches!(coverage(&drawn, pips, value)?, Coverage::Reserve(_)) {
            *hits += 1;
        }
    }
    Ok(by_draw)
}

fn check(population: &[Option<Source>], pips: [u8; 6], value: usize) -> Result<usize> {
    let by_draw = enumerate(population, pips, value)?;
    let lands = population.iter().copied().flatten().collect::<Vec<_>>();
    let main = population.len() + 1;
    for (k, expected) in by_draw.into_iter().enumerate() {
        assert_eq!(
            samples(main, k, &lands, pips, value)?,
            expected,
            "population={population:?} k={k} pips={pips:?} value={value}"
        );
    }
    Ok(main)
}

#[test]
fn commander_windows_match_physical_subsets_without_holding_out_a_spell() -> Result<()> {
    // Include repeated physical sources, non-sources, explicit colorless
    // and a library where every card can be a source.
    let libraries = [
        [1, 1, 2, 2, 3, 32, 32, 0, 0, 0, 0, 0],
        [1, 2, 4, 8, 16, 32, 31, 63, 0, 0, 0, 0],
        [3, 3, 3, 17, 18, 19, 32, 32, 5, 6, 8, 8],
    ];
    let mut cases = 0;
    for masks in libraries {
        let population = masks.map(|mask| (mask != 0).then_some(Source(mask)));
        let lands = population.into_iter().flatten().collect::<Vec<_>>();
        let mut verify = |pips, value| -> Result<()> {
            let expected = enumerate(&population, pips, value)?;
            let actual = command_zone(population.len(), &lands, pips, value)?;
            assert_eq!(
                actual,
                [expected[6 + value], expected[7 + value]],
                "library={masks:?} pips={pips:?} value={value}"
            );
            cases += 1;
            Ok(())
        };
        for value in 1u8..=4 {
            for w in 0..=value {
                for u in 0..=value - w {
                    for c in 0..=value - w - u {
                        verify([w, u, 0, 0, 0, c], usize::from(value))?;
                    }
                }
            }
        }
        verify([1, 1, 1, 1, 0, 0], 4)?;
        verify([0, 0, 1, 1, 1, 1], 4)?;
        verify([0, 0, 0, 1, 2, 0], 3)?;
    }
    assert_eq!(cases, 3 * (69 + 3));
    Ok(())
}

#[test]
fn all_small_ordered_populations_and_costs_match_hall() -> Result<()> {
    // One non-source, W, U, W/U and C. Every sequence includes its
    // reverse in the enumeration. Repeated entries are distinct copies.
    let cards = [
        None,
        Some(Source(1)),
        Some(Source(2)),
        Some(Source(3)),
        Some(Source(32)),
    ];
    let mut cases = 0;
    for size in 0..=4 {
        for mut code in 0..cards.len().pow(size) {
            let population = (0..size)
                .map(|_| {
                    let card = cards[code % cards.len()];
                    code /= cards.len();
                    card
                })
                .collect::<Vec<_>>();
            // Any unallocated units of the price are generic.
            for value in 1u8..=4 {
                for w in 0..=value {
                    for u in 0..=value - w {
                        for c in 0..=value - w - u {
                            cases += check(&population, [w, u, 0, 0, 0, c], usize::from(value))?;
                        }
                    }
                }
            }
        }
    }
    // 69 costs times sum((n+1)*5^n, n=0..4).
    assert_eq!(cases, 256_059);
    Ok(())
}

#[test]
fn overlapping_sources_and_all_six_symbols_at_larger_sizes() -> Result<()> {
    // Flexible sources and distinct mana requirements also reach the
    // highest bit in the sampler's set of payment possibilities.
    let mut population =
        [1, 2, 4, 8, 16, 32, 31, 63, 0, 0].map(|mask| (mask != 0).then_some(Source(mask)));
    for _ in 0..2 {
        for pips in [
            [1, 1, 1, 1, 0, 0],
            [0, 0, 1, 1, 1, 1],
            [0, 0, 0, 0, 1, 2],
            [0, 0, 0, 0, 0, 4],
            [0; 6],
        ] {
            check(&population, pips, 4)?;
        }
        population.reverse();
    }
    Ok(())
}
