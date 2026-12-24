//! One observation per stripped list and proposal rule. A neutral change
//! may be paired with several gains, but the list still counts just once.
use super::super::super::super::BASICS;
use super::{CardIndex, Cases, Controls, Exchange, OtherDemand, Result, ensure};
use std::collections::{BTreeMap, BTreeSet};

mod proposals;

#[derive(Debug, Default, PartialEq, Eq)]
struct Changes {
    gains: usize,
    fixed: usize,
    observed: usize,
    unresolved: usize,
    missing: usize,
    matched: usize,
    distinct_controls: usize,
    pairs: usize,
}

#[derive(Debug, PartialEq, Eq)]
enum Tally {
    Abstained,
    Forced,
    Choices(Changes),
}

impl Tally {
    fn covered(&self) -> bool {
        matches!(self, Self::Choices(changes) if changes.matched > 0)
    }
}

fn key(original: [u32; 5], swap: Exchange) -> Result<(CardIndex, CardIndex)> {
    ensure!(swap.removed != swap.added);
    let position = |land| {
        BASICS
            .iter()
            .position(|&id| id == land)
            .ok_or_else(|| anyhow::anyhow!("unknown basic in exchange"))
    };
    let from = position(swap.removed)?;
    let to = position(swap.added)?;
    let mut expected = original;
    ensure!(expected[from] > 0 && expected[to] < u32::MAX);
    expected[from] -= 1;
    expected[to] += 1;
    ensure!(swap.fill == expected);
    Ok((swap.removed, swap.added))
}

fn tally(input: &Cases) -> Result<Tally> {
    let (original, candidates) = match input {
        Cases::Abstained => return Ok(Tally::Abstained),
        Cases::Forced => return Ok(Tally::Forced),
        Cases::Choices {
            original,
            candidates,
        } => (*original, candidates),
    };
    let mut changes = Changes::default();
    let mut gains = BTreeSet::new();
    let mut controls = BTreeSet::new();
    let mut pairs = BTreeSet::new();
    let mut donors = BTreeMap::new();
    for candidate in candidates {
        let gain = key(original, candidate.gain)?;
        ensure!(gains.insert(gain), "duplicate gain");
        // The donor determines both the deferral reason and the entire
        // neutral menu. Gains can never be neutral for that same donor.
        if let Some(previous) = donors.insert(gain.0, &candidate.controls) {
            match (previous, &candidate.controls) {
                (Controls::Matched(a), Controls::Matched(b)) => {
                    ensure!(a.len() == b.len() && a.iter().all(|swap| b.contains(swap)));
                }
                (a, b) => ensure!(a == b, "inconsistent donor status"),
            }
        }
        match &candidate.controls {
            Controls::FixedDemand => changes.fixed += 1,
            Controls::Deferred(OtherDemand::Observed) => changes.observed += 1,
            Controls::Deferred(OtherDemand::Unresolved) => changes.unresolved += 1,
            Controls::Deferred(OtherDemand::NotObserved) => anyhow::bail!("missing reason"),
            Controls::Missing => changes.missing += 1,
            Controls::Matched(swaps) => {
                ensure!(!swaps.is_empty());
                changes.matched += 1;
                for &swap in swaps {
                    let control = key(original, swap)?;
                    ensure!(gain.0 == control.0 && gain.1 != control.1);
                    ensure!(pairs.insert((gain.0, gain.1, control.1)), "duplicate pair");
                    controls.insert(control);
                }
            }
        }
    }
    ensure!(gains.is_disjoint(&controls));
    changes.gains = gains.len();
    changes.distinct_controls = controls.len();
    changes.pairs = pairs.len();
    ensure!(
        changes.gains
            == changes.fixed
                + changes.observed
                + changes.unresolved
                + changes.missing
                + changes.matched
    );
    ensure!(changes.matched <= changes.pairs && changes.distinct_controls <= changes.pairs);
    Ok(Tally::Choices(changes))
}

pub(super) fn pair_count(input: &Cases) -> Result<usize> {
    Ok(match tally(input)? {
        Tally::Abstained | Tally::Forced => 0,
        Tally::Choices(changes) => changes.pairs,
    })
}

#[cfg(test)]
mod tests {
    use super::super::{Candidate, Counts, Rule, cases};
    use super::*;
    use baylee_core::generated::index::{
        BIRDS_OF_PARADISE, COUNTERSPELL, DELVER_OF_SECRETS, FIREBALL, FOREST, GITAXIAN_PROBE,
        ISLAND, KRENKO_MOB_BOSS, LIGHTNING_BOLT, MOUNTAIN, PLAINS, SWAMP, SWORDS_TO_PLOWSHARES,
        WASTES,
    };

    #[test]
    fn reused_controls_do_not_multiply_reach() -> Result<()> {
        let mut rest = Counts::from([(LIGHTNING_BOLT, 1), (SWORDS_TO_PLOWSHARES, 1), (WASTES, 53)]);
        for (extra, observed, matched, distinct_controls, pairs) in
            [(None, 0, 6, 6, 12), (Some(GITAXIAN_PROBE), 2, 4, 2, 4)]
        {
            if let Some(card) = extra {
                rest.insert(card, 1);
                rest.insert(WASTES, 52);
            }
            let result = tally(&cases(&rest, 5, "constructed", &[], Rule::Even)?)?;
            assert!(result.covered());
            assert_eq!(
                result,
                Tally::Choices(Changes {
                    gains: 6,
                    observed,
                    matched,
                    distinct_controls,
                    pairs,
                    ..Changes::default()
                })
            );
        }
        Ok(())
    }

    #[test]
    fn no_reach_keeps_the_reason_and_denominator() -> Result<()> {
        let four = Counts::from([
            (LIGHTNING_BOLT, 1),
            (SWORDS_TO_PLOWSHARES, 1),
            (COUNTERSPELL, 1),
            (BIRDS_OF_PARADISE, 1),
            (WASTES, 51),
        ]);
        let unknown = Counts::from([(LIGHTNING_BOLT, 1), (DELVER_OF_SECRETS, 1), (WASTES, 53)]);
        let bolt = Counts::from([(LIGHTNING_BOLT, 1)]);
        let fireball = Counts::from([(FIREBALL, 1)]);
        for (input, expected) in [
            (
                cases(&four, 5, "constructed", &[], Rule::Even)?,
                Tally::Choices(Changes {
                    gains: 7,
                    fixed: 3,
                    missing: 4,
                    ..Changes::default()
                }),
            ),
            (
                cases(&unknown, 5, "constructed", &[], Rule::Even)?,
                Tally::Choices(Changes {
                    gains: 4,
                    unresolved: 4,
                    ..Changes::default()
                }),
            ),
            (
                cases(&bolt, 59, "constructed", &[], Rule::Pips)?,
                Tally::Choices(Changes::default()),
            ),
            (
                cases(&bolt, 98, "commander", &[KRENKO_MOB_BOSS], Rule::Frozen)?,
                Tally::Forced,
            ),
            (
                cases(&fireball, 59, "constructed", &[], Rule::Even)?,
                Tally::Abstained,
            ),
        ] {
            let result = tally(&input)?;
            assert_eq!(result, expected);
            assert!(!result.covered());
        }
        Ok(())
    }

    #[test]
    fn same_donor_requires_the_same_status_and_full_set_of_controls() -> Result<()> {
        let swamp = Exchange {
            removed: ISLAND,
            added: SWAMP,
            fill: [1, 0, 2, 1, 1],
        };
        let forest = Exchange {
            removed: ISLAND,
            added: FOREST,
            fill: [1, 0, 1, 1, 2],
        };
        let input = |a, b| Cases::Choices {
            original: [1; 5],
            candidates: vec![
                Candidate {
                    gain: Exchange {
                        removed: ISLAND,
                        added: PLAINS,
                        fill: [2, 0, 1, 1, 1],
                    },
                    controls: a,
                },
                Candidate {
                    gain: Exchange {
                        removed: ISLAND,
                        added: MOUNTAIN,
                        fill: [1, 0, 1, 2, 1],
                    },
                    controls: b,
                },
            ],
        };
        let both = || Controls::Matched(vec![swamp, forest]);
        let reversed = Controls::Matched(vec![forest, swamp]);
        assert_eq!(
            tally(&input(both(), reversed))?,
            Tally::Choices(Changes {
                gains: 2,
                matched: 2,
                distinct_controls: 2,
                pairs: 4,
                ..Changes::default()
            })
        );
        for other in [
            Controls::Missing,
            Controls::Matched(vec![swamp]),
            Controls::FixedDemand,
        ] {
            assert!(tally(&input(both(), other)).is_err());
        }
        assert!(
            tally(&input(
                Controls::Deferred(OtherDemand::Observed),
                Controls::Deferred(OtherDemand::Unresolved)
            ))
            .is_err()
        );
        Ok(())
    }

    #[test]
    fn malformed_pairs_are_errors_even_when_totals_look_plausible() {
        let gain = Exchange {
            removed: ISLAND,
            added: PLAINS,
            fill: [2, 0, 1, 1, 1],
        };
        let control = Exchange {
            removed: ISLAND,
            added: SWAMP,
            fill: [1, 0, 2, 1, 1],
        };
        let other = Exchange {
            removed: MOUNTAIN,
            added: SWAMP,
            fill: [1, 1, 2, 0, 1],
        };
        let rejected = |candidates| {
            assert!(
                tally(&Cases::Choices {
                    original: [1; 5],
                    candidates
                })
                .is_err()
            );
        };
        for controls in [
            Controls::Deferred(OtherDemand::NotObserved),
            Controls::Matched(vec![]),
            Controls::Matched(vec![control, control]),
            Controls::Matched(vec![gain]),
            Controls::Matched(vec![other]),
            Controls::Matched(vec![Exchange {
                fill: gain.fill,
                ..control
            }]),
        ] {
            rejected(vec![Candidate { gain, controls }]);
        }
        for duplicate in [gain, control] {
            rejected(vec![
                Candidate {
                    gain,
                    controls: Controls::Matched(vec![control]),
                },
                Candidate {
                    gain: duplicate,
                    controls: Controls::Missing,
                },
            ]);
        }
    }
}
