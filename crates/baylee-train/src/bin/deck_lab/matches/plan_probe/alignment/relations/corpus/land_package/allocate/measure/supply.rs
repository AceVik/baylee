//! Compare the existing proposals on one stripped main. A capacity is a
//! bound for an individual spell if every verified source is available.
//! No hand, probability of drawing a source or model preference is inferred.
use super::super::super::super::super::{
    channels::{Inventory, Places},
    sources::{Coverage, capacities},
};
use super::{
    CardIndex, Counts, Main, Package, Result, Rule, checked_fill, ensure, prepare, without_symbol,
};
use std::collections::BTreeMap;

#[cfg(test)]
use super::super::super::super::super::sources::DrawList;
#[cfg(test)]
mod draws;
mod paired;

type Spells = BTreeMap<CardIndex, Coverage>;

#[derive(Debug, PartialEq, Eq)]
struct Proposal {
    fill: [u32; 5],
    places: Places,
    after: Spells,
}

#[derive(Debug, PartialEq, Eq)]
enum Comparison {
    Excluded(Package),
    Forced {
        before: Spells,
        only: Proposal,
    },
    Choice {
        before: Spells,
        even: Proposal,
        pips: Proposal,
        frozen: Proposal,
    },
}

fn compare(rest: &Counts, open: u32, format: &str, leaders: &[CardIndex]) -> Result<Comparison> {
    let package = prepare(rest, open, format, leaders)?;
    if !matches!(package, Package::Forced(_) | Package::Choice(_)) {
        return Ok(Comparison::Excluded(package));
    }
    let features = Main::read(rest)?;
    let inventory = Inventory::read(rest, leaders)?;
    let before = capacities(rest, [0; 5])?;
    let represented: u64 = before.keys().map(|id| u64::from(rest[id])).sum();
    ensure!(represented == features.spells);
    let measure = |rule| -> Result<Proposal> {
        let fill = checked_fill(&package, rest, open, format, leaders, rule)?
            .ok_or_else(|| anyhow::anyhow!("eligible list lacks fill"))?;
        let places = inventory.count(fill)?;
        let other = places.main_only + places.leaders_only + places.both + places.unobserved;
        ensure!(other == without_symbol(&features, fill) && places.fixed_main + other == open);
        let after = capacities(rest, fill)?;
        ensure!(before.keys().eq(after.keys()));
        for (old, new) in before.values().zip(after.values()) {
            use Coverage::{NoCost, Reserve, Unknown};
            ensure!(
                match (old, new) {
                    (Unknown, Unknown | Reserve(_)) | (NoCost, NoCost) => true,
                    (Reserve(a), Reserve(b)) => a <= b && b - a <= usize::try_from(open)?,
                    _ => false,
                },
                "adding basics decreased capacity or changed the printed cost"
            );
        }
        Ok(Proposal {
            fill,
            places,
            after,
        })
    };
    if matches!(package, Package::Forced(_)) {
        return Ok(Comparison::Forced {
            only: measure(Rule::Even)?,
            before,
        });
    }
    Ok(Comparison::Choice {
        even: measure(Rule::Even)?,
        pips: measure(Rule::Pips)?,
        frozen: measure(Rule::Frozen)?,
        before,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use Coverage::{NoCost, Reserve, Unknown};
    use baylee_core::generated::index::{
        AZORIUS_CHARM, COUNTERSPELL, FIREBALL, KARN_SILVER_GOLEM, KRENKO_MOB_BOSS, LIGHTNING_BOLT,
        ORNITHOPTER, SNOW_COVERED_MOUNTAIN, THOUGHT_KNOT_SEER, TUNDRA, WASTES,
    };

    #[test]
    fn one_dual_and_one_new_basic_limit_two_distinct_costs() -> Result<()> {
        let rest = Counts::from([
            (TUNDRA, 1),
            (AZORIUS_CHARM, 1),
            (COUNTERSPELL, 1),
            (WASTES, 56),
        ]);
        let Comparison::Choice {
            before,
            even,
            pips,
            frozen,
        } = compare(&rest, 1, "constructed", &[])?
        else {
            anyhow::bail!("missing comparison");
        };
        assert_eq!(
            before,
            Spells::from([(AZORIUS_CHARM, Unknown), (COUNTERSPELL, Unknown)])
        );
        assert_eq!(even.fill, [1, 0, 0, 0, 0]);
        assert_eq!(even.after[&AZORIUS_CHARM], Reserve(0));
        assert_eq!(even.after[&COUNTERSPELL], Unknown);
        for proposal in [pips, frozen] {
            assert_eq!(proposal.fill, [0, 1, 0, 0, 0]);
            assert_eq!(proposal.after[&AZORIUS_CHARM], Reserve(0));
            assert_eq!(proposal.after[&COUNTERSPELL], Reserve(0));
        }
        Ok(())
    }

    #[test]
    fn original_allocations_and_symbol_totals_are_unchanged() -> Result<()> {
        let rest = Counts::from([
            (COUNTERSPELL, 1),
            (LIGHTNING_BOLT, 2),
            (WASTES, 13),
            (SNOW_COVERED_MOUNTAIN, 18),
            (ORNITHOPTER, 1),
            (THOUGHT_KNOT_SEER, 1),
        ]);
        let Comparison::Choice {
            before,
            even,
            pips,
            frozen,
        } = compare(&rest, 24, "constructed", &[])?
        else {
            anyhow::bail!("missing menu");
        };
        assert_eq!(before[&LIGHTNING_BOLT], Reserve(17));
        assert_eq!(before[&THOUGHT_KNOT_SEER], Reserve(12));
        assert_eq!(before[&COUNTERSPELL], Unknown);
        for (item, expected, missing) in [
            (even, [5, 5, 5, 5, 4], 14),
            (pips, [0, 12, 0, 12, 0], 0),
            (frozen, [3, 8, 3, 8, 2], 8),
        ] {
            assert_eq!(item.fill, expected);
            assert_eq!(item.places.unobserved, missing);
            assert_eq!(item.after[&ORNITHOPTER], NoCost);
            assert_eq!(item.after[&THOUGHT_KNOT_SEER], Reserve(12));
            assert_eq!(
                item.after[&COUNTERSPELL],
                Reserve(usize::try_from(expected[1])? - 2)
            );
            assert_eq!(
                item.after[&LIGHTNING_BOLT],
                Reserve(17 + usize::try_from(expected[3])?)
            );
        }
        Ok(())
    }

    #[test]
    fn forced_fills_count_once_and_keep_leader_symbols_separate() -> Result<()> {
        let red = [KRENKO_MOB_BOSS];
        let rest = Counts::from([(FIREBALL, 1)]);
        let Comparison::Forced { before, only } = compare(&rest, 98, "commander", &red)? else {
            anyhow::bail!("missing forced fill");
        };
        assert!(before.is_empty() && only.after.is_empty());
        assert_eq!(only.fill, [0, 0, 0, 98, 0]);
        assert_eq!(only.places.both, 98);
        assert_eq!(only.places.fixed_main, 0);
        let blank = Counts::new();
        assert_eq!(
            compare(&blank, 99, "commander", &[KARN_SILVER_GOLEM])?,
            Comparison::Excluded(Package::NoEligibleBasic)
        );
        assert!(capacities(&rest, [0, 0, u32::MAX, 0, 0]).is_err());
        Ok(())
    }
}
