//! One registered list, three separate proposals. Pair the windows of
//! each physical exchange before counting distinct affected lists.
use super::super::super::super::super::Count;
use super::super::magnitude::{Exchange, Proposal, Relation, describe};
use super::{BTreeSet, CardIndex, Counts, Result, Rule, ensure, reach::Kind, registration};
use baylee_core::decklimits;
use registration::Evaluation;
use std::cmp::Ordering::{Equal, Greater, Less};
use std::collections::BTreeMap;

mod extended;
mod report;
mod survey;

type Join<'a> = registration::Join<'a, Methods>;
type Registered = registration::Registered<Methods>;

struct Methods {
    leaders: usize,
    even: Proposal,
    pips: Proposal,
    frozen: Proposal,
}

impl Methods {
    fn read(command: &[CardIndex], run: impl Fn(Rule) -> Result<Proposal>) -> Result<Self> {
        ensure!(command.iter().collect::<BTreeSet<_>>().len() == command.len());
        Ok(Self {
            leaders: command.len(),
            even: run(Rule::Even)?,
            pips: run(Rule::Pips)?,
            frozen: run(Rule::Frozen)?,
        })
    }
}

impl Evaluation for Methods {
    fn evaluate(rest: &Counts, places: u32, command: &[CardIndex]) -> Result<Self> {
        Self::read(command, |rule| describe(rest, places, command, rule))
    }

    fn checked_kind(&self, places: u32, leaders: usize) -> Result<Kind> {
        ensure!(leaders == self.leaders && (1..=decklimits::MAX_COMMANDERS).contains(&leaders));
        let mut fills = BTreeMap::new();
        let kind = match self.even {
            Proposal::Abstained => Kind::Abstained,
            Proposal::Forced(_) => Kind::Forced,
            Proposal::Choice { .. } => Kind::Choice,
        };
        for proposal in [&self.even, &self.pips, &self.frozen] {
            let fill = match (kind, proposal) {
                (Kind::Abstained, Proposal::Abstained) if places == 0 => continue,
                (Kind::Forced, Proposal::Forced(fill)) if proposal == &self.even => {
                    ensure!(fill.iter().filter(|&&n| n > 0).count() == 1);
                    fill
                }
                (
                    Kind::Choice,
                    Proposal::Choice {
                        original,
                        exchanges,
                    },
                ) => {
                    ensure!(!exchanges.is_empty());
                    if let Some(previous) = fills.insert(original, exchanges) {
                        ensure!(previous == exchanges);
                    }
                    original
                }
                _ => anyhow::bail!("inconsistent proposal status"),
            };
            ensure!(places > 0 && fill.iter().copied().try_fold(0, decklimits::copies)? == places);
        }
        Ok(kind)
    }
}

// Storage indices only, never a ranking.
const N: usize = 8;
impl Relation {
    fn index(self) -> usize {
        match self {
            Self::IncompleteCommand => 0,
            Self::CommandLoss => 1,
            Self::NoCommandGain => 2,
            Self::NoMainMeasurement => 3,
            Self::NoObservedMainLoss => 4,
            Self::GainAgainstLoss(Less) => 5,
            Self::GainAgainstLoss(Equal) => 6,
            Self::GainAgainstLoss(Greater) => 7,
        }
    }
}

#[derive(Default)]
struct Hits {
    swaps: usize,
    affected: Count,
}

impl Hits {
    fn add(&mut self, family: u64, places: u32, swaps: usize) {
        if swaps > 0 {
            self.swaps += swaps;
            self.affected.add(family, places);
        }
    }
}

#[derive(Default)]
struct Method {
    total: Hits,
    earlier: [Hits; N],
    later: [Hits; N],
    pairs: [[Hits; N]; N],
}

impl Method {
    fn record(
        &mut self,
        family: u64,
        places: u32,
        classes: impl Iterator<Item = (Relation, Relation)>,
    ) {
        let mut counts = [[0; N]; N];
        for (earlier, later) in classes {
            counts[earlier.index()][later.index()] += 1;
        }
        // A list can contribute multiple pairs to one marginal. Only
        // sum their swap counts, never their list or family counts.
        self.total
            .add(family, places, counts.iter().flatten().sum());
        for (i, row) in counts.iter().enumerate() {
            self.earlier[i].add(family, places, row.iter().sum());
            self.later[i].add(family, places, counts.iter().map(|r| r[i]).sum());
            for (hit, &swaps) in self.pairs[i].iter_mut().zip(row) {
                hit.add(family, places, swaps);
            }
        }
    }
}

#[derive(Default)]
struct Summary {
    all: Count,
    abstained: Count,
    forced: Count,
    choices: Count,
    even: Method,
    pips: Method,
    frozen: Method,
}

fn summarize(rows: &BTreeMap<String, Registered>) -> Result<Summary> {
    let mut out = Summary::default();
    for row in rows.values() {
        let m = &row.methods;
        ensure!(m.checked_kind(row.places, m.leaders)? == row.kind);
        out.all.add(row.family, row.places);
        match row.kind {
            Kind::Abstained => out.abstained.add(row.family, row.places),
            Kind::Forced => out.forced.add(row.family, row.places),
            Kind::Choice => {
                out.choices.add(row.family, row.places);
                for (method, proposal) in [
                    (&mut out.even, &m.even),
                    (&mut out.pips, &m.pips),
                    (&mut out.frozen, &m.frozen),
                ] {
                    let Proposal::Choice { exchanges, .. } = proposal else {
                        anyhow::bail!("missing exchanges")
                    };
                    method.record(
                        row.family,
                        row.places,
                        exchanges.values().map(Exchange::classes),
                    );
                }
            }
        }
    }
    for method in [&out.even, &out.pips, &out.frozen] {
        ensure!(method.total.affected.totals() == out.choices.totals());
        for marginals in [&method.earlier, &method.later] {
            ensure!(marginals.iter().map(|h| h.swaps).sum::<usize>() == method.total.swaps);
        }
        ensure!(
            method
                .pairs
                .iter()
                .flatten()
                .map(|h| h.swaps)
                .sum::<usize>()
                == method.total.swaps
        );
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::super::reach::fixture;
    use super::*;
    use Relation::*;

    #[test]
    fn ordered_pairs_and_marginals_count_unique_lists_independently() {
        let mut method = Method::default();
        let classes = [
            (CommandLoss, NoCommandGain),
            (CommandLoss, NoCommandGain),
            (CommandLoss, GainAgainstLoss(Equal)),
            (NoCommandGain, CommandLoss),
            (IncompleteCommand, IncompleteCommand),
        ];
        for places in [4, 6] {
            method.record(7, places, classes.into_iter());
        }
        let check = |hit: &Hits, swaps| {
            assert_eq!(hit.swaps, swaps);
            assert_eq!(hit.affected.totals(), (10, 2, 1));
        };
        let loss = CommandLoss.index();
        let flat = NoCommandGain.index();
        check(&method.earlier[loss], 6);
        check(&method.later[loss], 2);
        check(&method.pairs[loss][flat], 4);
        check(&method.pairs[flat][loss], 2);
        check(&method.earlier[IncompleteCommand.index()], 2);
        assert_eq!(
            method
                .pairs
                .iter()
                .flatten()
                .filter(|h| h.swaps == 0)
                .count(),
            60
        );
        assert_eq!(
            method.later[NoMainMeasurement.index()].affected.totals(),
            (0, 0, 0)
        );
    }

    #[test]
    fn only_a_complete_synthetic_join_contributes_all_three_methods() -> Result<()> {
        let decks = fixture();
        let mut join = Join::new(&decks)?;
        assert!(join.record(&decks[225]).is_err());
        for deck in &decks[..225] {
            join.record(deck)?;
        }
        assert!(join.record(&decks[70]).is_err());
        let s = summarize(&join.finish()?)?;
        assert_eq!(s.all.totals(), (5648, 225, 225));
        assert_eq!(s.abstained.totals(), (0, 19, 19));
        assert_eq!(s.forced.totals(), (1707, 51, 51));
        assert_eq!(s.choices.totals(), (3941, 155, 155));
        // Niv-Mizzet has no observed draw windows. The red-only
        // demand in this fixture gives Pips just one exchange.
        let missing = IncompleteCommand.index();
        assert_eq!(s.even.total.swaps, 310);
        assert_eq!(s.pips.total.swaps, 155);
        for method in [&s.even, &s.pips, &s.frozen] {
            assert_eq!(method.pairs[missing][missing].swaps, method.total.swaps);
            assert_eq!(method.earlier[NoCommandGain.index()].swaps, 0);
        }
        Ok(())
    }
}
