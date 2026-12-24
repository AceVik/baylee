//! Classify each directed exchange within its own proposal. Equal
//! proposals are checked for consistency, never deduplicated across rules.
use super::super::super::magnitude::{Classified, describe_extended};
use super::{
    BTreeMap, CardIndex, Counts, Evaluation, Kind, Methods, Proposal, Result, ensure, registration,
};

mod summary;

type Join<'a> = registration::Join<'a, Extended>;
type Exchanges = BTreeMap<(CardIndex, CardIndex), Classified>;

#[derive(Debug, PartialEq, Eq)]
enum Grouped {
    Abstained,
    Forced([u32; 5]),
    Choice {
        original: [u32; 5],
        exchanges: Exchanges,
    },
}

impl Grouped {
    fn read(proposal: Proposal, command: &[CardIndex]) -> Result<Self> {
        Ok(match proposal {
            Proposal::Abstained => Self::Abstained,
            Proposal::Forced(fill) => Self::Forced(fill),
            Proposal::Choice {
                original,
                exchanges,
            } => {
                let mut out = Exchanges::new();
                for (key, entry) in exchanges {
                    let classified = entry.classify_extended(command)?;
                    ensure!((classified.earlier, classified.later) == entry.classes());
                    ensure!(out.insert(key, classified).is_none());
                }
                Self::Choice {
                    original,
                    exchanges: out,
                }
            }
        })
    }
}

struct Extended {
    command: Vec<CardIndex>,
    places: u32,
    kind: Kind,
    even: Grouped,
    pips: Grouped,
    frozen: Grouped,
}

impl Evaluation for Extended {
    fn evaluate(rest: &Counts, places: u32, command: &[CardIndex]) -> Result<Self> {
        let methods = Methods::read(command, |rule| {
            describe_extended(rest, places, command, rule)
        })?;
        // Check full exchange identities and measurements for matching
        // starting fills before projecting to groups and classes.
        let kind = methods.checked_kind(places, command.len())?;
        Ok(Self {
            command: command.to_vec(),
            places,
            kind,
            even: Grouped::read(methods.even, command)?,
            pips: Grouped::read(methods.pips, command)?,
            frozen: Grouped::read(methods.frozen, command)?,
        })
    }

    fn checked_kind(&self, places: u32, leaders: usize) -> Result<Kind> {
        ensure!(self.places == places && self.command.len() == leaders);
        Ok(self.kind)
    }

    fn checked_registration(&self, places: u32, command: &[CardIndex]) -> Result<Kind> {
        ensure!(self.command == command);
        self.checked_kind(places, command.len())
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::super::magnitude::Group::*;
    use super::super::super::reach::fixture;
    use super::super::Relation::{CommandLoss, IncompleteCommand};
    use super::*;
    use baylee_core::generated::index::{
        AKROMA_VISION_OF_IXIDOR as AKROMA, ALENA_KESSIG_TRAPPER as ALENA, COUNTERSPELL,
        ESIOR_WARDWING_FAMILIAR as ESIOR, GLACIAN_POWERSTONE_ENGINEER as GLACIAN, ISLAND,
        KRENKO_MOB_BOSS as KRENKO, LIGHTNING_BOLT as BOLT, PLAINS, WASTES,
    };

    #[test]
    fn identical_even_and_pips_keep_their_own_directed_pairs() -> Result<()> {
        let rest = Counts::from([(COUNTERSPELL, 1), (BOLT, 1), (WASTES, 94)]);
        let methods = Extended::evaluate(&rest, 2, &[ESIOR, ALENA])?;
        assert_eq!(methods.even, methods.pips);
        assert_eq!(
            methods.checked_registration(2, &[ESIOR, ALENA])?,
            Kind::Choice
        );
        assert!(methods.checked_registration(2, &[GLACIAN, ALENA]).is_err());
        assert!(methods.checked_registration(3, &[ESIOR, ALENA]).is_err());
        let reverse = Extended::evaluate(&rest, 2, &[ALENA, ESIOR])?;
        for (one, other) in [
            (&methods.even, &reverse.even),
            (&methods.pips, &reverse.pips),
            (&methods.frozen, &reverse.frozen),
        ] {
            assert_eq!(one, other);
            let Grouped::Choice { exchanges, .. } = one else {
                anyhow::bail!("missing exchanges")
            };
            for entry in exchanges.values() {
                assert_eq!(entry.group, CompleteWithAdded);
                assert_eq!((entry.earlier, entry.later), (CommandLoss, CommandLoss));
            }
        }
        Ok(())
    }

    #[test]
    fn missing_partner_and_new_measurements_remain_distinct() -> Result<()> {
        let rest = Counts::from([(COUNTERSPELL, 1), (WASTES, 95)]);
        for (blue, group) in [(ESIOR, IncompleteWithoutAdded), (GLACIAN, PartialWithAdded)] {
            let methods = Extended::evaluate(&rest, 2, &[blue, AKROMA])?;
            let Grouped::Choice { exchanges, .. } = methods.even else {
                anyhow::bail!("missing proposal")
            };
            let incomplete = exchanges[&(PLAINS, ISLAND)];
            assert_eq!(incomplete.group, group);
            assert_eq!(
                (incomplete.earlier, incomplete.later),
                (IncompleteCommand, IncompleteCommand)
            );
            assert_eq!(exchanges[&(ISLAND, PLAINS)].group, CompleteWithAdded);
            let Grouped::Choice { exchanges, .. } = methods.pips else {
                anyhow::bail!("missing Pips")
            };
            assert_eq!(exchanges.len(), 1);
        }
        Ok(())
    }

    #[test]
    fn exact_registration_including_abstentions_and_forced_fills() -> Result<()> {
        let decks = fixture();
        let mut join = Join::new(&decks)?;
        let wrong = Extended::evaluate(&Counts::new(), 0, &[KRENKO])?;
        assert!(join.accept(&decks[0].deck_hash, wrong).is_err());
        for deck in &decks[..225] {
            join.record(deck)?;
        }
        assert!(join.record(&decks[19]).is_err());
        let rows = join.finish()?;
        assert_eq!(rows.len(), 225);
        let counts = summary::summarize(&rows)?;
        assert_eq!(counts.all.totals(), (5648, 225, 225));
        assert_eq!(counts.abstained.totals(), (0, 19, 19));
        assert_eq!(counts.forced.totals(), (1707, 51, 51));
        assert_eq!(counts.choices.totals(), (3941, 155, 155));
        assert_eq!(counts.even.all.total.swaps, 310);
        assert_eq!(counts.pips.all.total.swaps, 155);
        let text = counts.render()?;
        assert_eq!(text, counts.render()?);
        let mut lines: Vec<_> = text.lines().collect();
        assert_eq!(lines.len(), 1 + 4 + 3 * 6 * 81);
        let mut unique = std::collections::BTreeSet::new();
        for line in &lines[1..] {
            let columns: Vec<_> = line.split('\t').collect();
            assert_eq!(columns.len(), 8);
            assert!(unique.insert(columns[..4].to_vec()));
        }
        assert_eq!(lines[5], "even\tall\t*\t*\t310\t3941\t155\t155");
        assert_eq!(
            lines[5 + 2 * 81],
            "even\tcomplete_original\t*\t*\t0\t0\t0\t0"
        );
        assert_eq!(lines[5 + 6 * 81], "pips\tall\t*\t*\t155\t3941\t155\t155");
        assert!(
            counts
                .verify_table(&lines[..lines.len() - 1].join("\n"))
                .is_err()
        );
        lines.swap(6, 7);
        assert!(counts.verify_table(&lines.join("\n")).is_err());
        lines[6] = lines[7];
        assert!(counts.verify_table(&lines.join("\n")).is_err());
        for (index, expected) in [
            (0, Grouped::Abstained),
            (19, Grouped::Forced([0, 0, 0, 34, 0])),
        ] {
            let methods = &rows[&decks[index].deck_hash].methods;
            assert_eq!(methods.command, decks[index].leaders);
            for group in [&methods.even, &methods.pips, &methods.frozen] {
                assert_eq!(group, &expected);
            }
        }
        Ok(())
    }
}
