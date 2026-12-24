//! Synthetic payment probe. Only the fixed WUBRGC symbols need matching.
//! Once those have distinct sources, every other recognized unit can pay
//! generic mana. Neither the old observation windows nor eligibility change.
use super::{BTreeMap, MAX_CARDS, Result, Source, choose, ensure};
use anyhow::Context;

// Bit k means the subset encoded by k is payable. Use only old states
// as inputs, even when this physical land offers multiple colours.
fn extend(old: u64, symbols: &[u8], source: Source) -> u64 {
    let mut next = old;
    let mut pending = old;
    while pending != 0 {
        let paid = pending.trailing_zeros();
        pending &= pending - 1;
        for (i, &symbol) in symbols.iter().enumerate() {
            if symbol & source.0 != 0 {
                next |= 1_u64 << (paid | (1 << i));
            }
        }
    }
    next
}

fn supported(fixed: [u8; 6], value: usize) -> Result<bool> {
    let required = fixed.into_iter().map(usize::from).sum::<usize>();
    ensure!(required <= value);
    Ok((1..=8).contains(&value) && required <= 6)
}

pub(in super::super) fn command_zone(
    library: usize,
    lands: &[Source],
    fixed: [u8; 6],
    value: usize,
) -> Result<Option<[(u128, u128); 2]>> {
    if !supported(fixed, value)? {
        return Ok(None);
    }
    ensure!(
        library >= 7 + value,
        "library too short for both commander windows"
    );
    let draw =
        |take| population(library, take, lands, fixed, value)?.context("missing supported payment");
    Ok(Some([draw(6 + value)?, draw(7 + value)?]))
}

/// None denotes an out-of-scope cost. A supported payment with no
/// successful subset still has a nonzero denominator.
fn population(
    available: usize,
    take: usize,
    lands: &[Source],
    fixed: [u8; 6],
    value: usize,
) -> Result<Option<(u128, u128)>> {
    ensure!(available <= usize::try_from(MAX_CARDS)? && take <= 15 && take <= available);
    ensure!(lands.len() <= available && lands.iter().all(|l| (1..64).contains(&l.0)));
    if !supported(fixed, value)? {
        return Ok(None);
    }
    let mut symbols = Vec::with_capacity(6);
    for (i, copies) in fixed.into_iter().enumerate() {
        symbols.extend(std::iter::repeat_n(1_u8 << i, usize::from(copies)));
    }
    // Six fixed symbols give 64 subsets, hence the highest shift is 63.
    // With no fixed symbols the empty subset (bit zero) is already paid.
    let full = 1_u64 << ((1 << symbols.len()) - 1);
    let mut by_size = vec![BTreeMap::<u64, u128>::new(); take + 1];
    by_size[0].insert(1, 1);
    for (i, &land) in lands.iter().enumerate() {
        for size in (1..=take.min(i + 1)).rev() {
            let (before, after) = by_size.split_at_mut(size);
            for (&old, &ways) in &before[size - 1] {
                let state = extend(old, &symbols, land);
                let entry = after[0].entry(state).or_default();
                *entry = entry.checked_add(ways).context("land subset overflow")?;
            }
        }
    }
    let mut hits = 0_u128;
    let mut total = 0_u128;
    for (size, states) in by_size.into_iter().enumerate() {
        let rest = choose(available - lands.len(), take - size);
        for (state, count) in states {
            let ways = count.checked_mul(rest).context("draw subset overflow")?;
            total = total.checked_add(ways).context("draw total overflow")?;
            if size >= value && state & full != 0 {
                hits = hits.checked_add(ways).context("payment total overflow")?;
            }
        }
    }
    ensure!(total == choose(available, take) && total > 0 && hits <= total);
    Ok(Some((hits, total)))
}

#[cfg(test)]
mod tests {
    use super::super::{oracle::enumerate, population as original};
    use super::*;

    #[test]
    fn every_small_draw_matches_hall_and_the_original_range() -> Result<()> {
        for masks in [
            [1, 2, 4, 8, 16, 32, 63, 3, 1, 2, 0, 0],
            [3, 3, 3, 3, 32, 32, 31, 31, 0, 0, 0, 0],
            [1, 1, 1, 1, 1, 1, 1, 2, 2, 3, 32, 63],
        ] {
            let cards = masks.map(|mask| (mask != 0).then_some(Source(mask)));
            let lands = cards.iter().copied().flatten().collect::<Vec<_>>();
            for value in 1..=8 {
                for fixed in [
                    [0; 6],
                    [0, 0, 0, 0, 0, 1],
                    [1, 1, 0, 0, 0, 0],
                    [0, 2, 0, 0, 0, 1],
                    [2, 1, 0, 0, 0, 1],
                    [3, 2, 0, 0, 0, 0],
                    [1; 6],
                    [6, 0, 0, 0, 0, 0],
                ] {
                    if fixed.into_iter().map(usize::from).sum::<usize>() > value {
                        continue;
                    }
                    for (take, expected) in enumerate(&cards, fixed, value)?.into_iter().enumerate()
                    {
                        let actual = population(cards.len(), take, &lands, fixed, value)?;
                        assert_eq!(actual, Some(expected), "{masks:?} {fixed:?} {value} {take}");
                        if value <= 4 && take <= 11 {
                            assert_eq!(
                                actual,
                                Some(original(cards.len(), take, &lands, fixed, value)?)
                            );
                        }
                    }
                }
            }
        }
        Ok(())
    }

    #[test]
    fn a_dual_cannot_pay_twice_and_fixed_payments_still_need_generic_units() -> Result<()> {
        let wu = [1, 1, 0, 0, 0, 0];
        let one_dual = [3, 32, 32, 32, 32].map(Source);
        assert_eq!(population(5, 5, &one_dual, wu, 5)?, Some((0, 1)));
        let two_duals = [3, 3, 32, 32, 32].map(Source);
        assert_eq!(population(6, 5, &two_duals, wu, 5)?, Some((1, 6)));
        assert_eq!(population(6, 6, &two_duals, wu, 6)?, Some((0, 1)));
        let colors = [Source(31); 8];
        assert_eq!(population(8, 8, &colors, [0; 6], 8)?, Some((1, 1)));
        assert_eq!(population(8, 8, &colors, [1; 6], 8)?, Some((0, 1)));
        Ok(())
    }

    #[test]
    fn largest_population_full_mask_and_excluded_costs() -> Result<()> {
        let lands = [Source(63); 250];
        let denominator = choose(250, 15);
        assert_eq!(
            population(250, 15, &lands, [1; 6], 8)?,
            Some((denominator, denominator))
        );
        assert_eq!(population(250, 15, &[], [1; 6], 8)?, Some((0, denominator)));
        assert_eq!(population(250, 15, &lands, [7, 0, 0, 0, 0, 0], 8)?, None);
        assert_eq!(population(250, 15, &lands, [0; 6], 9)?, None);
        assert_eq!(population(250, 15, &lands, [0; 6], 0)?, None);
        assert!(population(251, 15, &lands, [1; 6], 8).is_err());
        assert!(population(250, 16, &lands, [1; 6], 8).is_err());
        assert!(population(12, 13, &[], [1; 6], 8).is_err());
        assert!(population(12, 12, &[], [1; 6], 5).is_err());
        assert!(population(12, 12, &[Source(64)], [1; 6], 8).is_err());
        Ok(())
    }
}
