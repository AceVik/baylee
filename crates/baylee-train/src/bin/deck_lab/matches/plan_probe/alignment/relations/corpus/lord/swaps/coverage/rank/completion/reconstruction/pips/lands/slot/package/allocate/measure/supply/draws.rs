//! Evaluate windows only after the package proposals are fixed. The same
//! residual main is used for every method, with forced fills kept apart.
use super::{CardIndex, Comparison, Counts, DrawList, Package, Proposal, Result, compare, ensure};

mod families;

#[derive(Debug)]
struct Choice {
    even: DrawList,
    pips: DrawList,
    frozen: DrawList,
}

#[derive(Debug)]
enum Row {
    Excluded(Package),
    Forced(Box<DrawList>),
    Choice(Box<Choice>),
}

fn paired(rest: &Counts, open: u32, format: &str, leaders: &[CardIndex]) -> Result<Row> {
    from_comparison(rest, open, compare(rest, open, format, leaders)?)
}

fn from_comparison(rest: &Counts, open: u32, comparison: Comparison) -> Result<Row> {
    let read = |proposal: Proposal| {
        ensure!(proposal.fill.iter().sum::<u32>() == open);
        DrawList::read(rest, proposal.fill, &proposal.after)
    };
    Ok(match comparison {
        Comparison::Excluded(reason) => Row::Excluded(reason),
        Comparison::Forced { only, .. } => Row::Forced(Box::new(read(only)?)),
        Comparison::Choice {
            even, pips, frozen, ..
        } => {
            let lists = Choice {
                even: read(even)?,
                pips: read(pips)?,
                frozen: read(frozen)?,
            };
            ensure!(
                lists.even.same_population(&lists.pips)
                    && lists.even.same_population(&lists.frozen)
            );
            Row::Choice(Box::new(lists))
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::generated::index::{
        FIREBALL, KARN_SILVER_GOLEM, KRENKO_MOB_BOSS, LIGHTNING_BOLT, WASTES,
    };

    #[test]
    fn all_fills_cover_red_but_the_draw_counts_differ() -> Result<()> {
        let rest = Counts::from([(LIGHTNING_BOLT, 1), (WASTES, 35)]);
        let Row::Choice(lists) = paired(&rest, 24, "constructed", &[])? else {
            anyhow::bail!("missing proposals");
        };
        // One red spell, no other red sources. Holding it leaves 59
        // cards. Subtract the samples drawn entirely from non-Mountains
        // (54 for even and 35 for pips) from all samples of six or seven.
        assert_eq!(
            lists.even.counts()[0],
            [(19_230_309, 45_057_474), (164_048_886, 341_149_446)]
        );
        assert_eq!(
            lists.pips.counts()[0],
            [(43_434_314, 45_057_474), (334_424_926, 341_149_446)]
        );
        for item in [&lists.even, &lists.pips, &lists.frozen] {
            // A positive numerator in either window requires static
            // coverage, independently checked against Proposal.after.
            assert_eq!(item.copies(), 1);
            let [early, late] = item.mean().unwrap();
            assert!(0.0 < early && early < late && late < 1.0);
        }
        Ok(())
    }

    #[test]
    fn forced_missing_and_excluded_remain_distinct() -> Result<()> {
        let red = [KRENKO_MOB_BOSS];
        for (spell, expected) in [(LIGHTNING_BOLT, Some([1., 1.])), (FIREBALL, None)] {
            let rest = Counts::from([(spell, 1)]);
            let Row::Forced(only) = paired(&rest, 98, "commander", &red)? else {
                anyhow::bail!("missing forced case");
            };
            assert_eq!(only.mean(), expected);
        }
        assert!(matches!(
            paired(&Counts::new(), 99, "commander", &[KARN_SILVER_GOLEM])?,
            Row::Excluded(Package::NoEligibleBasic)
        ));
        assert!(matches!(
            paired(&Counts::new(), 0, "constructed", &[])?,
            Row::Excluded(Package::NoSlots)
        ));
        Ok(())
    }
}
