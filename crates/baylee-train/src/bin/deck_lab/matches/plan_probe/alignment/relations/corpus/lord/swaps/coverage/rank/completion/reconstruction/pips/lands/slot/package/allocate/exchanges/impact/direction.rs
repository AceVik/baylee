//! Partial order on observed supply only. A gain in one window or for
//! one spell never compensates for a loss elsewhere.
use super::{Alternative, CardIndex, Coverage, Report, Result, Window, ensure};
use std::cmp::Ordering;

mod controls;
mod leaders;
#[cfg(test)]
mod oracle;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Direction {
    Unchanged,
    Gain,
    Loss,
    Tradeoff,
}

impl Direction {
    fn windows(&mut self, before: [(u128, u128); 2], after: [(u128, u128); 2]) -> Result<()> {
        for ((n, d), (m, e)) in before.into_iter().zip(after) {
            ensure!(d == e && d > 0 && n <= d && m <= e);
            self.include(m.cmp(&n));
        }
        Ok(())
    }

    fn include(&mut self, change: Ordering) {
        use Direction::{Gain, Loss, Tradeoff, Unchanged};
        *self = match (*self, change) {
            (old, Ordering::Equal) => old,
            (Unchanged | Gain, Ordering::Greater) => Gain,
            (Unchanged | Loss, Ordering::Less) => Loss,
            _ => Tradeoff,
        };
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Menu {
    Forced,
    Abstained,
    Choices(Vec<(CardIndex, CardIndex, Direction)>),
}

fn compare(report: &Report, other: &Alternative) -> Result<Direction> {
    use Coverage::{Reserve, Unknown};
    let mut result = Direction::Unchanged;
    for change in other.changes.values() {
        result.include(match (change.before, change.after) {
            (Reserve(a), Reserve(b)) => b.cmp(&a),
            (Unknown, Reserve(_)) => Ordering::Greater,
            (Reserve(_), Unknown) => Ordering::Less,
            _ => anyhow::bail!("unexpected static change"),
        });
    }
    // Include cards whose tightest static constraint did not move.
    for (&id, &window) in &report.windows {
        if let Window::Fixed { counts, .. } = window {
            let Some(Window::Fixed { counts: after, .. }) = other.windows.get(&id) else {
                anyhow::bail!("missing matching window");
            };
            result.windows(counts, *after)?;
        }
    }
    Ok(result)
}

fn classify(report: Option<&Report>) -> Result<Menu> {
    // Preparation can abstain before an exchange exists, including
    // when the stripped list has no known colored demand.
    let Some(report) = report else {
        return Ok(Menu::Abstained);
    };
    if report.alternatives.is_empty() {
        return Ok(Menu::Forced);
    }
    if !report
        .windows
        .values()
        .any(|w| matches!(w, Window::Fixed { .. } | Window::AboveFour(_)))
    {
        return Ok(Menu::Abstained);
    }
    let mut choices = Vec::new();
    for other in &report.alternatives {
        choices.push((
            other.exchange.removed,
            other.exchange.added,
            compare(report, other)?,
        ));
    }
    Ok(Menu::Choices(choices))
}

#[cfg(test)]
mod tests {
    use super::super::{Counts, Rule, assess};
    use super::*;
    use baylee_core::generated::index::{
        AZORIUS_CHARM, FIREBALL, ISLAND, KRENKO_MOB_BOSS, LIGHTNING_BOLT, MOUNTAIN, PLAINS,
        SWORDS_TO_PLOWSHARES, WASTES,
    };

    #[test]
    fn unchanged_static_reserve_still_needs_both_draw_windows() -> Result<()> {
        let rest = Counts::from([(AZORIUS_CHARM, 1), (WASTES, 54)]);
        let report = assess(&rest, 5, "constructed", &[], Rule::Even)?.unwrap();
        let Menu::Choices(choices) = classify(Some(&report))? else {
            anyhow::bail!("missing choices")
        };
        assert!(choices.contains(&(MOUNTAIN, ISLAND, Direction::Gain)));
        assert!(choices.contains(&(ISLAND, MOUNTAIN, Direction::Loss)));
        assert!(choices.contains(&(ISLAND, PLAINS, Direction::Loss)));
        let gain = report
            .alternatives
            .iter()
            .find(|a| a.exchange.removed == MOUNTAIN && a.exchange.added == ISLAND)
            .unwrap();
        assert!(gain.changes.is_empty());
        // The extra hands include the Plains and the new Island but
        // exclude the original Island. Choose k-2 of the remaining 56.
        for ((old, new), delta) in report.draws.counts()[1]
            .into_iter()
            .zip(gain.draws.counts()[1])
            .zip([3_819_816, 32_468_436])
        {
            assert_eq!(new.0, old.0 + delta);
        }
        Ok(())
    }

    #[test]
    fn equal_totals_do_not_cancel_a_loss() -> Result<()> {
        let rest = Counts::from([(LIGHTNING_BOLT, 1), (SWORDS_TO_PLOWSHARES, 1), (WASTES, 57)]);
        let report = assess(&rest, 1, "constructed", &[], Rule::Pips)?.unwrap();
        let Menu::Choices(choices) = classify(Some(&report))? else {
            anyhow::bail!("missing choices")
        };
        assert!(choices.contains(&(PLAINS, MOUNTAIN, Direction::Tradeoff)));
        let mut folded = Direction::Unchanged;
        for order in [
            Ordering::Less,
            Ordering::Greater,
            Ordering::Equal,
            Ordering::Greater,
        ] {
            folded.include(order);
        }
        assert_eq!(folded, Direction::Tradeoff);
        Ok(())
    }

    #[test]
    fn a_forced_fill_is_not_a_neutral_swap() -> Result<()> {
        let rest = Counts::from([(FIREBALL, 1)]);
        let report = assess(&rest, 98, "commander", &[KRENKO_MOB_BOSS], Rule::Even)?;
        assert_eq!(classify(report.as_ref())?, Menu::Forced);
        let no_fixed_cost = assess(&rest, 59, "constructed", &[], Rule::Even)?;
        assert_eq!(classify(no_fixed_cost.as_ref())?, Menu::Abstained);
        Ok(())
    }
}
