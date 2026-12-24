//! With two of each basic and only single-color spells requiring one
//! or two colored symbols, changing any required color strictly changes
//! its coverage or reserve. Other colors pay the same generic costs.
use super::super::{Counts, Rule, assess};
use super::{Direction, Menu, Result, classify};
use baylee_core::generated::index::{
    COUNTERSPELL, FOREST, ISLAND, LIGHTNING_BOLT, MOUNTAIN, PLAINS, SERRA_ANGEL, SWAMP,
    SWORDS_TO_PLOWSHARES, WASTES,
};
use std::collections::BTreeMap;

#[test]
fn all_twenty_exchanges_match_the_required_colors() -> Result<()> {
    for (third, required, expected) in [
        (COUNTERSPELL, &[PLAINS, ISLAND, MOUNTAIN][..], [6, 6, 2, 6]),
        (SERRA_ANGEL, &[PLAINS, MOUNTAIN][..], [6, 6, 6, 2]),
    ] {
        let rest = Counts::from([
            (SWORDS_TO_PLOWSHARES, 1),
            (LIGHTNING_BOLT, 1),
            (third, 1),
            (WASTES, 47),
        ]);
        let report = assess(&rest, 10, "constructed", &[], Rule::Even)?;
        let Menu::Choices(choices) = classify(report.as_ref())? else {
            anyhow::bail!("expected a choice")
        };
        let mut actual = BTreeMap::new();
        for (remove, add, direction) in choices {
            assert!(actual.insert((remove, add), direction).is_none());
        }
        let mut totals = [0; 4];
        let names = [PLAINS, ISLAND, SWAMP, MOUNTAIN, FOREST];
        for from in names {
            for to in names {
                if from == to {
                    continue;
                }
                let (index, wanted) = match (required.contains(&from), required.contains(&to)) {
                    (false, true) => (0, Direction::Gain),
                    (true, false) => (1, Direction::Loss),
                    (false, false) => (2, Direction::Unchanged),
                    (true, true) => (3, Direction::Tradeoff),
                };
                assert_eq!(actual.remove(&(from, to)), Some(wanted));
                totals[index] += 1;
            }
        }
        assert!(actual.is_empty());
        assert_eq!(totals, expected);
    }
    Ok(())
}

#[test]
fn improvement_for_bolt_cannot_hide_a_lost_five_drop() -> Result<()> {
    let rest = Counts::from([(LIGHTNING_BOLT, 1), (SERRA_ANGEL, 1), (WASTES, 48)]);
    let report = assess(&rest, 10, "constructed", &[], Rule::Even)?.unwrap();
    assert_eq!(report.draws.copies(), 1);
    let Menu::Choices(choices) = classify(Some(&report))? else {
        anyhow::bail!("missing choices")
    };
    // Only Bolt has draw windows. The Angel still requires two Plains.
    assert!(choices.contains(&(PLAINS, MOUNTAIN, Direction::Tradeoff)));
    assert!(choices.contains(&(PLAINS, FOREST, Direction::Loss)));
    assert!(choices.contains(&(FOREST, PLAINS, Direction::Gain)));
    Ok(())
}

#[test]
fn opposing_windows_do_not_cancel_even_above_float_precision() -> Result<()> {
    let n = 1u128 << 55;
    let baseline = [(n, 2 * n), (2 * n, 3 * n)];
    let candidate = [(n + 1, 2 * n), (2 * n - 1, 3 * n)];
    for (from, to) in [(baseline, candidate), (candidate, baseline)] {
        let mut result = Direction::Unchanged;
        result.windows(from, to)?;
        assert_eq!(result, Direction::Tradeoff);
    }
    for invalid in [
        [(0, 0); 2],
        [(1, 2 * n), (2 * n, 3 * n + 1)],
        [(2 * n + 1, 2 * n), (2 * n, 3 * n)],
    ] {
        assert!(Direction::Unchanged.windows(baseline, invalid).is_err());
    }
    Ok(())
}
