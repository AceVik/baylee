//! Descriptive coverage only. Pips assigns basics exclusively to colors
//! with fixed demand, so the donor guard rules out every matched Pips gain.
//! Differences in reach cannot rank the quality of these proposals.
use super::super::super::super::super::{
    Count, LEARNING_TOTALS, Package, partition, prepare, strip_basics,
};
use super::super::{Counts, Rule, cases};
use super::{CardIndex, Changes, Result, Tally, ensure, tally};

mod summary;

#[derive(Debug, PartialEq, Eq)]
enum Proposals {
    Abstained(Package),
    Forced,
    Choice {
        even: Changes,
        pips: Changes,
        frozen: Changes,
    },
}

fn proposals(rest: &Counts, places: u32, format: &str, leaders: &[CardIndex]) -> Result<Proposals> {
    let package = prepare(rest, places, format, leaders)?;
    let run = |rule| tally(&cases(rest, places, format, leaders, rule)?);
    let results = [run(Rule::Even)?, run(Rule::Pips)?, run(Rule::Frozen)?];
    match (package, results) {
        (Package::Forced(_), [Tally::Forced, Tally::Forced, Tally::Forced]) => {
            Ok(Proposals::Forced)
        }
        (
            Package::Choice(_),
            [
                Tally::Choices(even),
                Tally::Choices(pips),
                Tally::Choices(frozen),
            ],
        ) => {
            ensure!(
                pips.matched == 0 && pips.missing == 0,
                "unprotected Pips donor"
            );
            Ok(Proposals::Choice { even, pips, frozen })
        }
        (Package::Choice(_) | Package::Forced(_), _) => {
            anyhow::bail!("proposal eligibility mismatch")
        }
        (reason, [Tally::Abstained, Tally::Abstained, Tally::Abstained]) => {
            Ok(Proposals::Abstained(reason))
        }
        _ => anyhow::bail!("proposal for an excluded list"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::generated::index::{
        FIREBALL, ISLAND, KRENKO_MOB_BOSS, LIGHTNING_BOLT, SWORDS_TO_PLOWSHARES, WASTES,
    };

    #[test]
    fn compare_same_stripped_input_without_pooling_rules() -> Result<()> {
        let rest = Counts::from([(LIGHTNING_BOLT, 1), (SWORDS_TO_PLOWSHARES, 1), (WASTES, 53)]);
        let Proposals::Choice { even, pips, frozen } = proposals(&rest, 5, "constructed", &[])?
        else {
            anyhow::bail!("expected choice")
        };
        assert_eq!((even.matched, even.pairs), (6, 12));
        assert_eq!((pips.matched, pips.missing), (0, 0));
        for (changes, rule) in [
            (even, Rule::Even),
            (pips, Rule::Pips),
            (frozen, Rule::Frozen),
        ] {
            assert_eq!(
                Tally::Choices(changes),
                tally(&cases(&rest, 5, "constructed", &[], rule)?)?
            );
        }
        Ok(())
    }

    #[test]
    fn keep_exclusion_reasons_and_forced_separate() -> Result<()> {
        let mut rest = Counts::from([(LIGHTNING_BOLT, 1)]);
        assert_eq!(
            proposals(&rest, 98, "commander", &[KRENKO_MOB_BOSS])?,
            Proposals::Forced
        );
        assert_eq!(
            proposals(&rest, 0, "constructed", &[])?,
            Proposals::Abstained(Package::NoSlots)
        );
        assert_eq!(
            proposals(&rest, 5, "constructed", &[])?,
            Proposals::Abstained(Package::WrongSize)
        );
        assert_eq!(
            proposals(&Counts::from([(FIREBALL, 1)]), 59, "constructed", &[])?,
            Proposals::Abstained(Package::NoKnownDemand)
        );
        rest.insert(ISLAND, 1);
        assert!(proposals(&rest, 58, "constructed", &[]).is_err());
        Ok(())
    }
}
