//! Match a proposed change to every neutral exchange of the same donor.
//! Neutrality is limited to the inspected mana channels. It says nothing
//! about actual games, card interactions or the current ranked catalog.
use super::super::super::super::super::super::super::channels::{Inventory, OtherDemand};
use super::super::{Counts, Exchange, Rule, assess};
use super::{CardIndex, Direction, Menu, Result, classify, ensure};

mod tally;
mod trio;

#[derive(Debug, PartialEq, Eq)]
enum Controls {
    FixedDemand,
    Deferred(OtherDemand),
    Missing,
    Matched(Vec<Exchange>),
}

#[derive(Debug, PartialEq, Eq)]
struct Candidate {
    gain: Exchange,
    controls: Controls,
}

#[derive(Debug, PartialEq, Eq)]
enum Cases {
    Abstained,
    Forced,
    Choices {
        original: [u32; 5],
        candidates: Vec<Candidate>,
    },
}

fn cases(
    rest: &Counts,
    places: u32,
    format: &str,
    leaders: &[CardIndex],
    rule: Rule,
) -> Result<Cases> {
    let report = assess(rest, places, format, leaders, rule)?;
    let choices = match classify(report.as_ref())? {
        Menu::Abstained => return Ok(Cases::Abstained),
        Menu::Forced => return Ok(Cases::Forced),
        Menu::Choices(choices) => choices,
    };
    let report = report.ok_or_else(|| anyhow::anyhow!("missing supply report"))?;
    ensure!(choices.len() == report.alternatives.len());
    let inventory = Inventory::read(rest, leaders)?;
    let mut gains = Vec::new();
    let mut neutral = Vec::new();
    for ((removed, added, direction), alt) in choices.into_iter().zip(report.alternatives) {
        let swap = alt.exchange;
        ensure!(removed == swap.removed && added == swap.added && removed != added);
        match direction {
            Direction::Gain => gains.push(swap),
            Direction::Unchanged => {
                // Require exact equality per spell, even when aggregate
                // counts and the number of covered spells would agree.
                ensure!(alt.changes.is_empty() && alt.windows == report.windows);
                if inventory.other_demand(added)? == OtherDemand::NotObserved
                    && !inventory.fixed_in_main(added)?
                {
                    neutral.push(swap);
                }
            }
            Direction::Loss | Direction::Tradeoff => {}
        }
    }

    let mut candidates = Vec::with_capacity(gains.len());
    for gain in gains {
        let controls = match inventory.other_demand(gain.removed)? {
            // Going from one Island to zero looks unchanged for UU if
            // neither package covers the cost. Protect that source too.
            OtherDemand::NotObserved if inventory.fixed_in_main(gain.removed)? => {
                Controls::FixedDemand
            }
            OtherDemand::NotObserved => {
                let matched: Vec<_> = neutral
                    .iter()
                    .copied()
                    .filter(|swap| swap.removed == gain.removed && swap.added != gain.added)
                    .collect();
                if matched.is_empty() {
                    Controls::Missing
                } else {
                    Controls::Matched(matched)
                }
            }
            reason => Controls::Deferred(reason),
        };
        candidates.push(Candidate { gain, controls });
    }
    Ok(Cases::Choices {
        original: report.fill,
        candidates,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::generated::index::{
        BIRDS_OF_PARADISE, COUNTERSPELL, CRYPTIC_COMMAND, DELVER_OF_SECRETS, FIREBALL, FOREST,
        GITAXIAN_PROBE, ISLAND, KENRITH_THE_RETURNED_KING, KRENKO_MOB_BOSS, LIGHTNING_BOLT,
        MOUNTAIN, PLAINS, SWAMP, SWORDS_TO_PLOWSHARES, WASTES,
    };
    use std::collections::BTreeSet;

    #[test]
    fn exhaust_all_pairs_and_protect_other_uses_on_both_sides() -> Result<()> {
        for protect_blue in [false, true] {
            let mut rest =
                Counts::from([(LIGHTNING_BOLT, 1), (SWORDS_TO_PLOWSHARES, 1), (WASTES, 53)]);
            if protect_blue {
                rest.insert(GITAXIAN_PROBE, 1);
                rest.insert(WASTES, 52);
            }
            let Cases::Choices {
                original,
                candidates,
            } = cases(&rest, 5, "constructed", &[], Rule::Even)?
            else {
                anyhow::bail!("missing proposals")
            };
            assert_eq!(original, [1; 5]);
            assert_eq!(candidates.len(), 6);
            let mut triples = BTreeSet::new();
            let mut deferred = BTreeSet::new();
            for candidate in candidates {
                let gain = candidate.gain;
                let Controls::Matched(controls) = candidate.controls else {
                    assert!(protect_blue);
                    assert_eq!(
                        candidate.controls,
                        Controls::Deferred(OtherDemand::Observed)
                    );
                    assert_eq!(gain.removed, ISLAND);
                    assert!(deferred.insert(gain.added));
                    continue;
                };
                assert_eq!(controls.len(), if protect_blue { 1 } else { 2 });
                for control in controls {
                    assert_eq!(gain.removed, control.removed);
                    assert_ne!(gain.fill, control.fill);
                    assert!(triples.insert((gain.removed, gain.added, control.added)));
                }
            }
            assert_eq!(
                deferred,
                if protect_blue {
                    BTreeSet::from([PLAINS, MOUNTAIN])
                } else {
                    BTreeSet::new()
                }
            );
            let neutral = if protect_blue {
                &[SWAMP, FOREST][..]
            } else {
                &[ISLAND, SWAMP, FOREST][..]
            };
            for &donor in neutral {
                for &control in neutral {
                    if donor != control {
                        for added in [PLAINS, MOUNTAIN] {
                            assert!(triples.remove(&(donor, added, control)));
                        }
                    }
                }
            }
            assert!(triples.is_empty());
        }
        Ok(())
    }

    #[test]
    fn unresolved_main_or_commander_demand_defers_every_gain() -> Result<()> {
        for (extra, leaders, reason) in [
            (DELVER_OF_SECRETS, &[][..], OtherDemand::Unresolved),
            (
                WASTES,
                &[KENRITH_THE_RETURNED_KING][..],
                OtherDemand::Observed,
            ),
        ] {
            let (format, n) = if leaders.is_empty() {
                ("constructed", 53)
            } else {
                ("commander", 92)
            };
            let mut rest = Counts::from([(LIGHTNING_BOLT, 1), (WASTES, n)]);
            *rest.entry(extra).or_default() += 1;
            let Cases::Choices { candidates, .. } = cases(&rest, 5, format, leaders, Rule::Even)?
            else {
                anyhow::bail!("missing proposals")
            };
            assert_eq!(candidates.len(), 4);
            assert!(
                candidates
                    .iter()
                    .all(|c| c.controls == Controls::Deferred(reason))
            );
        }
        Ok(())
    }

    #[test]
    fn two_islands_are_not_a_neutral_control_for_three_blue_symbols() -> Result<()> {
        let rest = Counts::from([(LIGHTNING_BOLT, 1), (CRYPTIC_COMMAND, 1), (WASTES, 53)]);
        let Cases::Choices { candidates, .. } = cases(&rest, 5, "constructed", &[], Rule::Even)?
        else {
            anyhow::bail!("missing proposals")
        };
        assert_eq!(candidates.len(), 4);
        for candidate in candidates {
            if candidate.gain.removed == ISLAND {
                assert_eq!(candidate.controls, Controls::FixedDemand);
            } else {
                let Controls::Matched(controls) = candidate.controls else {
                    anyhow::bail!("missing control")
                };
                assert_eq!(controls.len(), 2);
                assert!(controls.iter().all(|c| c.added != ISLAND));
            }
        }
        Ok(())
    }

    #[test]
    fn different_reasons_for_no_pair_stay_distinct() -> Result<()> {
        // Only black is unused. There is no second neutral color.
        let four = Counts::from([
            (LIGHTNING_BOLT, 1),
            (SWORDS_TO_PLOWSHARES, 1),
            (COUNTERSPELL, 1),
            (BIRDS_OF_PARADISE, 1),
            (WASTES, 51),
        ]);
        let Cases::Choices { candidates, .. } = cases(&four, 5, "constructed", &[], Rule::Even)?
        else {
            anyhow::bail!("expected a choice")
        };
        // Four changes from Swamp genuinely gain. Three changes from
        // Island look one-sided only because UU is already uncovered.
        assert_eq!(candidates.len(), 7);
        assert_eq!(
            candidates
                .iter()
                .filter(|c| c.gain.removed == SWAMP && c.controls == Controls::Missing)
                .count(),
            4
        );
        assert_eq!(
            candidates
                .iter()
                .filter(|c| c.gain.removed == ISLAND && c.controls == Controls::FixedDemand)
                .count(),
            3
        );
        let bolt = Counts::from([(LIGHTNING_BOLT, 1)]);
        assert_eq!(
            cases(&bolt, 98, "commander", &[KRENKO_MOB_BOSS], Rule::Pips)?,
            Cases::Forced
        );
        assert_eq!(
            cases(
                &Counts::from([(FIREBALL, 1)]),
                59,
                "constructed",
                &[],
                Rule::Even
            )?,
            Cases::Abstained
        );
        assert_eq!(
            cases(&bolt, 59, "constructed", &[], Rule::Pips)?,
            Cases::Choices {
                original: [0, 0, 0, 59, 0],
                candidates: vec![]
            }
        );
        Ok(())
    }
}
