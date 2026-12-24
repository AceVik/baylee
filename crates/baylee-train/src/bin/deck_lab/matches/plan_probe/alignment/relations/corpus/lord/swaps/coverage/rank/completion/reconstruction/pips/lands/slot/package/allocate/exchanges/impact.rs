//! Compare each single exchange against its own unchanged starting package.
//! Keep opposite effects on different spells even when the totals cancel.
use super::super::super::super::super::sources::{Coverage, DrawList, capacities};
use super::{CardIndex, Counts, Exchange, Result, Rule, ensure, generate};
use std::collections::BTreeMap;

#[derive(Debug, PartialEq, Eq)]
struct Change {
    copies: u32,
    before: Coverage,
    after: Coverage,
}

#[derive(Debug)]
struct Alternative {
    exchange: Exchange,
    changes: BTreeMap<CardIndex, Change>,
    draws: DrawList,
}

#[derive(Debug)]
struct Report {
    fill: [u32; 5],
    draws: DrawList,
    alternatives: Vec<Alternative>,
}

fn assess(
    rest: &Counts,
    places: u32,
    format: &str,
    leaders: &[CardIndex],
    rule: Rule,
) -> Result<Option<Report>> {
    use Coverage::{NoCost, Reserve, Unknown};
    let Some(options) = generate(rest, places, format, leaders, rule)? else {
        return Ok(None);
    };
    let fill = options.original;
    let base = capacities(rest, fill)?;
    let draws = DrawList::read(rest, fill, &base)?;
    let mut alternatives = Vec::with_capacity(options.alternatives.len());
    for exchange in options.alternatives {
        let next = capacities(rest, exchange.fill)?;
        ensure!(base.keys().eq(next.keys()));
        let other = DrawList::read(rest, exchange.fill, &next)?;
        ensure!(draws.same_population(&other));
        let mut changes = BTreeMap::new();
        for (&id, &before) in &base {
            let after = next[&id];
            // A single replacement changes any source subset by at most
            // one. Crossing the coverage threshold leaves no spare unit.
            match (before, after) {
                (Unknown, Unknown) | (NoCost, NoCost) => continue,
                (Reserve(a), Reserve(b)) if a == b => continue,
                (Reserve(a), Reserve(b)) => ensure!(a.abs_diff(b) == 1),
                (Unknown, Reserve(0)) | (Reserve(0), Unknown) => {}
                _ => anyhow::bail!("inconsistent one-land change"),
            }
            changes.insert(
                id,
                Change {
                    copies: rest[&id],
                    before,
                    after,
                },
            );
        }
        alternatives.push(Alternative {
            exchange,
            changes,
            draws: other,
        });
    }
    Ok(Some(Report {
        fill,
        draws,
        alternatives,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use Coverage::{Reserve, Unknown};
    use baylee_core::generated::index::{
        COUNTERSPELL, FIREBALL, ISLAND, KRENKO_MOB_BOSS, LIGHTNING_BOLT, MOUNTAIN, PLAINS,
        SWORDS_TO_PLOWSHARES, WASTES,
    };

    fn find(report: &Report, removed: CardIndex, added: CardIndex) -> &Alternative {
        report
            .alternatives
            .iter()
            .find(|alt| alt.exchange.removed == removed && alt.exchange.added == added)
            .unwrap()
    }

    #[test]
    fn sixth_mountain_changes_draws_without_unlocking_a_spell() -> Result<()> {
        let rest = Counts::from([(LIGHTNING_BOLT, 1), (WASTES, 35)]);
        let report = assess(&rest, 24, "constructed", &[], Rule::Even)?.unwrap();
        assert_eq!(report.fill, [5, 5, 5, 5, 4]);
        assert_eq!(report.alternatives.len(), 20);
        let swap = find(&report, PLAINS, MOUNTAIN);
        let change = &swap.changes[&LIGHTNING_BOLT];
        assert_eq!((change.before, change.after), (Reserve(4), Reserve(5)));
        // The extra hits contain the replacement and no original Mountain.
        // Choose k-1 other cards among 53, holding the Bolt aside.
        for ((old, new), (gain, total)) in report.draws.counts()[0]
            .into_iter()
            .zip(swap.draws.counts()[0])
            .zip([(2_869_685, 45_057_474), (22_957_480, 341_149_446)])
        {
            assert_eq!(old.1, total);
            assert_eq!(new, (old.0 + gain, total));
        }
        let neutral = find(&report, PLAINS, ISLAND);
        assert!(neutral.changes.is_empty());
        assert_eq!(neutral.draws, report.draws);
        Ok(())
    }

    #[test]
    fn equal_window_counts_can_hide_a_lost_spell() -> Result<()> {
        let rest = Counts::from([(LIGHTNING_BOLT, 2), (SWORDS_TO_PLOWSHARES, 2), (WASTES, 55)]);
        let report = assess(&rest, 1, "constructed", &[], Rule::Pips)?.unwrap();
        let swap = find(&report, PLAINS, MOUNTAIN);
        assert_eq!(report.draws.copies(), 4);
        assert_eq!(swap.draws, report.draws);
        assert_eq!(
            swap.changes,
            BTreeMap::from([
                (
                    SWORDS_TO_PLOWSHARES,
                    Change {
                        copies: 2,
                        before: Reserve(0),
                        after: Unknown
                    }
                ),
                (
                    LIGHTNING_BOLT,
                    Change {
                        copies: 2,
                        before: Unknown,
                        after: Reserve(0)
                    }
                ),
            ])
        );
        Ok(())
    }

    #[test]
    fn second_island_gains_a_double_symbol_at_the_expense_of_red() -> Result<()> {
        let rest = Counts::from([(LIGHTNING_BOLT, 1), (COUNTERSPELL, 1), (WASTES, 56)]);
        let report = assess(&rest, 2, "constructed", &[], Rule::Pips)?.unwrap();
        let swap = find(&report, MOUNTAIN, ISLAND);
        assert_eq!(swap.changes[&COUNTERSPELL].after, Reserve(0));
        assert_eq!(swap.changes[&LIGHTNING_BOLT].after, Unknown);
        for (mv, gains) in [(0, false), (1, true)] {
            for ((before, d), (after, e)) in report.draws.counts()[mv]
                .into_iter()
                .zip(swap.draws.counts()[mv])
            {
                assert!(d > 0 && d == e);
                assert_eq!((before > 0, after > 0), (!gains, gains));
            }
        }
        Ok(())
    }

    #[test]
    fn no_slots_no_alternatives_and_no_window_are_distinct() -> Result<()> {
        let rest = Counts::from([(FIREBALL, 1)]);
        assert!(assess(&rest, 0, "constructed", &[], Rule::Even)?.is_none());
        let forced = assess(&rest, 98, "commander", &[KRENKO_MOB_BOSS], Rule::Frozen)?.unwrap();
        assert!(forced.alternatives.is_empty());
        assert_eq!(forced.draws.mean(), None);
        Ok(())
    }
}
