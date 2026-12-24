//! One fixed proposal per rule. Keep both windows and the resulting fill
//! together under the directed exchange within that proposal.
use super::super::super::super::super::super::super::super::super::super::super::printed_cost;
use super::super::super::super::{
    Counts, Rule,
    batch::{Batch, batch_using},
};
use super::super::super::{Delta, exact, extended::extended_batch};
use super::super::{BTreeMap, Effect, Greater, Less};
use super::{CardIndex, Changes, Contrast, Description, Ordering, Relation, Result, ensure};

mod coverage;
mod extended;

pub(in super::super::super::super) use coverage::{Classified, Group};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Scope {
    Outside,
    Zero,
    Original,
    Added,
    Static,
}

fn scope(id: CardIndex) -> Scope {
    match printed_cost(id) {
        None => Scope::Outside,
        Some((_, 0)) => Scope::Zero,
        Some((_, 1..=4)) => Scope::Original,
        Some((fixed, 5..=8)) if fixed.into_iter().map(usize::from).sum::<usize>() <= 6 => {
            Scope::Added
        }
        Some(_) => Scope::Static,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Observation {
    Original(Delta),
    Added(Delta),
}

#[derive(Debug, PartialEq, Eq)]
struct Windows {
    earlier: Observation,
    later: Observation,
}

// Keep even non-extremal measurements and exact ties. Availability of
// the two windows depends only on the leader's own printed cost.
fn retain(id: CardIndex, effect: Effect<Changes>) -> Result<Effect<Windows>> {
    Ok(match effect {
        Effect::Outside => Effect::Outside,
        Effect::ZeroValue => Effect::ZeroValue,
        Effect::StaticOnly(order) => Effect::StaticOnly(order),
        Effect::Unconfirmed => Effect::Unconfirmed,
        Effect::Measured { reserve, draws } => {
            let mark: fn(Delta) -> Observation = match scope(id) {
                Scope::Original => Observation::Original,
                Scope::Added => Observation::Added,
                _ => anyhow::bail!("unsupported commander measurement"),
            };
            Effect::Measured {
                reserve,
                draws: Windows {
                    earlier: mark(draws.earlier),
                    later: mark(draws.later),
                },
            }
        }
    })
}

#[derive(Debug, PartialEq, Eq)]
pub(in super::super::super::super) struct Exchange {
    fill: [u32; 5],
    description: Description,
    command: BTreeMap<CardIndex, Effect<Windows>>,
}

impl Exchange {
    pub(in super::super::super::super) fn classes(&self) -> (Relation, Relation) {
        (self.description.earlier, self.description.later)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(in super::super::super::super) enum Proposal {
    Abstained,
    Forced([u32; 5]),
    Choice {
        original: [u32; 5],
        exchanges: BTreeMap<(CardIndex, CardIndex), Exchange>,
    },
}

// Independently check the classification against the original per-card
// signs retained by exact(). Smaller changes are still present here.
fn check_window<D>(
    row: &Contrast<D>,
    direction: fn(&D) -> Ordering,
    relation: Relation,
) -> Result<()> {
    let sign = |effect: &Effect<D>| match effect {
        Effect::Measured { draws, .. } => Some(direction(draws)),
        _ => None,
    };
    let mut command = row.command.values().map(sign);
    let mut main = row.main.values().filter_map(sign);
    let agrees = if command.clone().any(|s| s.is_none()) {
        relation == Relation::IncompleteCommand
    } else if command.clone().any(|s| s == Some(Less)) {
        relation == Relation::CommandLoss
    } else if !command.any(|s| s == Some(Greater)) {
        relation == Relation::NoCommandGain
    } else if main.clone().any(|s| s == Less) {
        matches!(relation, Relation::GainAgainstLoss(_))
    } else if main.next().is_some() {
        relation == Relation::NoObservedMainLoss
    } else {
        relation == Relation::NoMainMeasurement
    };
    ensure!(
        agrees,
        "window classification disagrees with observed directions"
    );
    Ok(())
}

pub(in super::super::super::super) fn describe(
    rest: &Counts,
    places: u32,
    command: &[CardIndex],
    rule: Rule,
) -> Result<Proposal> {
    describe_batch(batch_using(rest, places, command, rule, exact)?, command)
}

pub(in super::super::super::super) fn describe_extended(
    rest: &Counts,
    places: u32,
    command: &[CardIndex],
    rule: Rule,
) -> Result<Proposal> {
    describe_batch(extended_batch(rest, places, command, rule)?, command)
}

fn describe_batch(input: Batch<Changes>, command: &[CardIndex]) -> Result<Proposal> {
    // batch_using verifies original fill, legality, cardinality and every
    // exchange against generate() before evaluating the alternatives.
    let (original, rows) = match input {
        Batch::Abstained => return Ok(Proposal::Abstained),
        Batch::Forced(fill) => return Ok(Proposal::Forced(fill)),
        Batch::Choice { original, rows } => (original, rows),
    };
    let mut exchanges = BTreeMap::new();
    let expected = rows.len();
    for (swap, row) in rows {
        let description = row.describe(command)?;
        check_window(&row, |d: &Changes| d.earlier.direction, description.earlier)?;
        check_window(&row, |d: &Changes| d.later.direction, description.later)?;
        let entry = Exchange {
            fill: swap.fill,
            description,
            command: row
                .command
                .into_iter()
                .map(|(id, effect)| Ok((id, retain(id, effect)?)))
                .collect::<Result<_>>()?,
        };
        ensure!(
            exchanges
                .insert((swap.removed, swap.added), entry)
                .is_none()
        );
    }
    ensure!(expected > 0 && exchanges.len() == expected);
    Ok(Proposal::Choice {
        original,
        exchanges,
    })
}

#[cfg(test)]
mod tests {
    use super::super::super::super::super::{Draws, batch::batch_windows};
    use super::*;
    use baylee_core::generated::index::{
        AZORIUS_CHARM, ESIOR_WARDWING_FAMILIAR as ESIOR, KEDISS_EMBERCLAW_FAMILIAR as KEDISS,
        KRENKO_MOB_BOSS as KRENKO, LIGHTNING_BOLT as BOLT, TOLABOW_LOCH_RASCAL as TOLABOW, WASTES,
    };

    #[test]
    fn match_each_original_direction_by_exchange_identity() -> Result<()> {
        let rest = Counts::from([(AZORIUS_CHARM, 1), (WASTES, 93)]);
        let command = &[TOLABOW];
        for rule in [Rule::Even, Rule::Pips, Rule::Frozen] {
            let Proposal::Choice {
                original,
                mut exchanges,
            } = describe(&rest, 5, command, rule)?
            else {
                anyhow::bail!("missing descriptions")
            };
            let Batch::Choice {
                original: prior,
                rows,
            } = batch_windows(&rest, 5, command, rule)?
            else {
                anyhow::bail!("missing direction checks")
            };
            assert_eq!(original, prior);
            assert_eq!(exchanges.len(), rows.len());
            for (swap, row) in rows.into_iter().rev() {
                let entry = exchanges.remove(&(swap.removed, swap.added)).unwrap();
                assert_eq!(entry.fill, swap.fill);
                check_window(&row, |d| d.earlier, entry.description.earlier)?;
                check_window(&row, |d| d.later, entry.description.later)?;
            }
            assert!(exchanges.is_empty());
        }
        Ok(())
    }

    #[test]
    fn directions_cannot_cross_between_windows_or_partners() -> Result<()> {
        let measured = |earlier, later| Effect::Measured {
            reserve: Ordering::Equal,
            draws: Draws { earlier, later },
        };
        let row = Contrast {
            main: BTreeMap::from([(BOLT, measured(Greater, Less))]),
            command: BTreeMap::from([
                (ESIOR, measured(Greater, Greater)),
                (KEDISS, measured(Less, Ordering::Equal)),
            ]),
        };
        let loss = Relation::CommandLoss;
        let compared = Relation::GainAgainstLoss(Ordering::Equal);
        check_window(&row, |d| d.earlier, loss)?;
        check_window(&row, |d| d.later, compared)?;
        assert!(check_window(&row, |d| d.earlier, compared).is_err());
        assert!(check_window(&row, |d| d.later, loss).is_err());
        Ok(())
    }

    #[test]
    fn no_exchange_when_the_rule_abstains_or_the_fill_is_forced() -> Result<()> {
        let red = Counts::from([(BOLT, 1)]);
        for rule in [Rule::Even, Rule::Pips, Rule::Frozen] {
            assert_eq!(describe(&red, 0, &[KRENKO], rule)?, Proposal::Abstained);
            assert_eq!(
                describe(&red, 98, &[KRENKO], rule)?,
                Proposal::Forced([0, 0, 0, 98, 0])
            );
        }
        Ok(())
    }
}
