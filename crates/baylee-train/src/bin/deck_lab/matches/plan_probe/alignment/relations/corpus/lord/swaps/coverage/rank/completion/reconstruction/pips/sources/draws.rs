//! Exact attribution to known single-unit lands in a uniform sample.
//! For a main-deck spell hold out one specified physical nonland copy.
//! A commander instead leaves the entire library available for draws.
//! These samples without replacement describe available mana
//! symbols, without mulligans, timing, sequencing or any gameplay claim.
use super::super::{Result, ensure};
use super::Source;
use baylee_core::decklimits::MAX_CARDS;
use std::collections::BTreeMap;

pub(super) mod extended;
mod oracle;

fn choose(n: usize, k: usize) -> u128 {
    if k > n {
        return 0;
    }
    // At most 250 cards and 15 draws including the extended probe.
    // Even the intermediate products are bounded by 250^15 < 2^128.
    (1..=k).fold(1, |a, i| a * (n + 1 - i) as u128 / i as u128)
}

// Bit j records whether some assignment covers the subset of symbols
// encoded by j. Read only the old bits so each land pays at most once.
// Keep the union of possibilities, never count separate ways to pay.
fn extend(old: u16, symbols: &[u8], source: Source) -> u16 {
    let mut next = old;
    let mut pending = old;
    while pending != 0 {
        let paid = pending.trailing_zeros();
        pending &= pending - 1;
        for (i, &symbol) in symbols.iter().enumerate() {
            if symbol & source.0 != 0 {
                next |= 1 << (paid | (1 << i));
            }
        }
    }
    next
}

pub(super) fn samples(
    main: usize,
    others: usize,
    lands: &[Source],
    fixed: [u8; 6],
    value: usize,
) -> Result<(u128, u128)> {
    ensure!(main <= usize::try_from(MAX_CARDS)? && others <= 10 && others < main);
    population(main - 1, others, lands, fixed, value)
}

/// A first cast from the command zone needs no drawn spell. Keep the
/// same total cards seen as in the main-deck windows, including the
/// draw that would otherwise have been the specified spell copy.
pub(super) fn command_zone(
    library: usize,
    lands: &[Source],
    fixed: [u8; 6],
    value: usize,
) -> Result<[(u128, u128); 2]> {
    ensure!((1..=4).contains(&value));
    Ok([
        population(library, 6 + value, lands, fixed, value)?,
        population(library, 7 + value, lands, fixed, value)?,
    ])
}

fn population(
    available: usize,
    others: usize,
    lands: &[Source],
    fixed: [u8; 6],
    value: usize,
) -> Result<(u128, u128)> {
    ensure!(available <= usize::try_from(MAX_CARDS)? && others <= 11 && others <= available);
    ensure!(lands.len() <= available && lands.iter().all(|l| (1..64).contains(&l.0)));
    ensure!(
        (1..=4).contains(&value) && fixed.iter().copied().map(usize::from).sum::<usize>() <= value
    );
    let mut symbols = Vec::new();
    for (i, n) in fixed.into_iter().enumerate() {
        symbols.extend(std::iter::repeat_n(1u8 << i, usize::from(n)));
    }
    symbols.resize(value, 63);
    let full = 1u16 << ((1 << value) - 1);
    // Each entry counts subsets of physical lands with equal reachability.
    let mut by_size = vec![BTreeMap::<u16, u128>::new(); others + 1];
    by_size[0].insert(1, 1);
    for (i, &land) in lands.iter().enumerate() {
        for n in (1..=others.min(i + 1)).rev() {
            let (before, after) = by_size.split_at_mut(n);
            for (&old, &ways) in &before[n - 1] {
                let state = extend(old, &symbols, land);
                *after[0].entry(state).or_default() += ways;
            }
        }
    }
    // Other copies of the spell remain in the population. Unmodelled
    // cards are draws too, even though we cannot credit them with mana.
    let mut hits = 0;
    let mut total = 0;
    for (n, states) in by_size.into_iter().enumerate() {
        let rest = choose(available - lands.len(), others - n);
        for (state, count) in states {
            total += count * rest;
            if state & full != 0 {
                hits += count * rest;
            }
        }
    }
    ensure!(total == choose(available, others) && total > 0 && hits <= total);
    Ok((hits, total))
}

#[test]
fn commander_draws_use_the_whole_library_without_double_counting_duals() -> Result<()> {
    let lands = [3, 1, 2].map(Source);
    // Any two of the three lands pay WU. Drawing all three is one
    // success, even though several payments are possible.
    assert_eq!(
        command_zone(12, &lands, [1, 1, 0, 0, 0, 0], 2)?,
        [(378, 495), (192, 220)]
    );
    // UU requires both the dual and the Island.
    assert_eq!(
        command_zone(12, &lands, [0, 2, 0, 0, 0, 0], 2)?,
        [(210, 495), (120, 220)]
    );
    Ok(())
}

#[test]
fn command_zone_keeps_an_all_land_library_and_supports_eleven_draws() -> Result<()> {
    let four = [0, 4, 0, 0, 0, 0];
    assert_eq!(
        command_zone(12, &[Source(2); 4], four, 4)?,
        [(28, 66), (8, 12)]
    );
    assert_eq!(
        command_zone(11, &[Source(2); 11], four, 4)?,
        [(11, 11), (1, 1)]
    );
    assert!(samples(11, 10, &[Source(2); 11], four, 4).is_err());
    assert!(command_zone(10, &[], four, 4).is_err());
    assert!(command_zone(99, &[], four, usize::MAX).is_err());
    assert!(command_zone(99, &[], four, 3).is_err());
    assert!(command_zone(99, &[Source(1); 100], four, 4).is_err());
    Ok(())
}

#[test]
fn count_subsets_once_even_when_lands_offer_choices() -> Result<()> {
    let lands = [3, 2, 1, 32].map(Source);
    let wu = [1, 1, 0, 0, 0, 0];
    for (pips, expected) in [
        (wu, 3),
        ([0, 2, 0, 0, 0, 0], 1),
        ([0, 1, 0, 0, 0, 0], 5),
        ([0, 1, 0, 0, 0, 1], 2),
        ([0; 6], 6),
    ] {
        assert_eq!(samples(6, 2, &lands, pips, 2)?, (expected, 10));
    }
    assert_eq!(samples(6, 3, &lands, wu, 2)?, (7, 10));
    assert_eq!(samples(4, 2, &[Source(3); 2], wu, 2)?, (1, 3));
    assert_eq!(samples(4, 1, &[Source(3); 2], wu, 2)?, (0, 3));
    Ok(())
}

#[test]
fn validate_sample_space_and_largest_cost() -> Result<()> {
    let four = [0, 4, 0, 0, 0, 0];
    assert_eq!(
        samples(250, 10, &[Source(2); 249], four, 4)?,
        (choose(249, 10), choose(249, 10))
    );
    assert_eq!(samples(6, 4, &[Source(2); 4], four, 4)?, (1, 5));
    assert_eq!(samples(1, 0, &[], [0; 6], 1)?, (0, 1));
    for (n, k, lands, value) in [
        (0, 0, 0, 4),
        (251, 2, 1, 4),
        (60, 11, 1, 4),
        (5, 5, 4, 4),
        (5, 2, 5, 4),
        (6, 2, 1, 0),
        (6, 2, 1, 3),
        (6, 2, 1, 5),
    ] {
        assert!(samples(n, k, &vec![Source(1); lands], four, value).is_err());
    }
    for mask in [0, 64] {
        assert!(samples(3, 2, &[Source(mask)], four, 4).is_err());
    }
    Ok(())
}
