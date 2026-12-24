//! Exact attribution to known single-unit lands in a uniform sample.
//! Condition on holding one specified physical nonland copy. Take up to
//! ten other cards without replacement. This describes available mana
//! symbols, without mulligans, timing, sequencing or any gameplay claim.
use super::super::{Result, ensure};
use super::Source;
use baylee_core::decklimits::MAX_CARDS;
use std::collections::BTreeMap;

mod oracle;

fn choose(n: usize, k: usize) -> u128 {
    if k > n {
        return 0;
    }
    // Called only for n <= MAX_CARDS and k <= 10. Even the intermediate
    // products are at most 250^10.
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
    ensure!(lands.len() < main && lands.iter().all(|l| (1..64).contains(&l.0)));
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
        let rest = choose(main - 1 - lands.len(), others - n);
        for (state, count) in states {
            total += count * rest;
            if state & full != 0 {
                hits += count * rest;
            }
        }
    }
    ensure!(total == choose(main - 1, others) && total > 0 && hits <= total);
    Ok((hits, total))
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
