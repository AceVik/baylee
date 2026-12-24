//! Resolve original mains solely for the opponent seats. No proposal or
//! availability filter participates in admission or changes the schedule.
use super::super::{AIProfile, Conditions, FormatId, HouseRules, TrainingMain};
use super::{HIGHLANDER, Identity, LISTS, Result, Schedule, ensure};
use std::collections::BTreeMap;

mod admission;
mod copies;
pub(super) use copies::Copies;

impl Schedule<'_> {
    pub(super) fn resolve<'a>(
        &self,
        ordered: &[Identity<'_>],
        sources: impl IntoIterator<Item = &'a TrainingMain>,
    ) -> Result<Vec<Conditions>> {
        Ok(self.resolve_bound(ordered, sources, Copies::Fixture)?.0)
    }

    pub(super) fn resolve_bound<'a>(
        &self,
        ordered: &[Identity<'_>],
        sources: impl IntoIterator<Item = &'a TrainingMain>,
        copies: Copies,
    ) -> Result<(Vec<Conditions>, String)> {
        self.check(ordered)?;
        let wanted: BTreeMap<_, _> = ordered.iter().map(|r| (r.id, r.family)).collect();
        let mut found = BTreeMap::new();
        for row in sources {
            let id = row.deck_hash.as_str();
            let Some(&family) = wanted.get(id) else {
                continue;
            };
            ensure!(row.family == family && row.format == HIGHLANDER && row.leaders.is_empty());
            ensure!(found.insert(id, row).is_none(), "duplicate opponent source");
        }
        ensure!(found.len() == LISTS, "missing opponent source");

        // Register each requested library once, including the reversed-row
        // cross-check. Both appearances use that same registered order.
        let inputs = ordered.iter().map(|row| found[row.id]).collect::<Vec<_>>();
        let (mains, digest) = copies.register(&inputs)?;
        let libraries: BTreeMap<_, _> = ordered.iter().map(|row| row.id).zip(mains).collect();
        let conditions = self
            .tables
            .iter()
            .map(|t| Conditions {
                opponent: libraries[t.opponent.id].clone(),
                format: FormatId::Highlander,
                rules: HouseRules::ranked(),
                pilot: AIProfile::EXPERT,
                opponent_policy: AIProfile::EXPERT,
                table_seed: t.scope.table,
                shuffle_seed: t.shuffle_seed,
            })
            .collect();
        Ok((conditions, digest))
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::super::tests::identities;
    use super::*;
    use baylee_core::generated::index::{FOREST, ISLAND};

    pub(in super::super) fn sources(ordered: &[Identity<'_>]) -> Vec<TrainingMain> {
        ordered
            .iter()
            .zip(1..=43u32)
            .map(|(row, n)| TrainingMain {
                deck_hash: row.id.into(),
                family: row.family,
                format: HIGHLANDER.into(),
                leaders: vec![],
                main: [(FOREST, n), (ISLAND, 100 - n)].into(),
            })
            .collect()
    }

    #[test]
    fn both_appearances_use_the_original_library_regardless_of_source_order() -> Result<()> {
        let ids: Vec<_> = (0..43).rev().map(|i| format!("test-{i}")).collect();
        let ordered = identities(&ids);
        let schedule = Schedule::build(&ordered)?;
        let data = sources(&ordered);
        let conditions = schedule.resolve(&ordered, &data)?;
        let extra = TrainingMain {
            deck_hash: "unrelated".into(),
            family: ordered[0].family,
            format: "constructed".into(),
            leaders: vec![],
            main: [(FOREST, 60)].into(),
        };
        let reversed = schedule.resolve(&ordered, [&extra].into_iter().chain(data.iter().rev()))?;
        assert!(conditions == reversed && conditions.len() == 86);
        for (i, c) in conditions.iter().enumerate() {
            let source = (i / 2 + [7, 19][i % 2]) % 43;
            let n = c
                .opponent
                .iter()
                .filter(|card| card.index == FOREST)
                .count();
            assert!(n == source + 1 && c.opponent.len() == 100);
            assert!(c.format == FormatId::Highlander && c.rules == HouseRules::ranked());
            assert!(c.pilot == AIProfile::EXPERT && c.opponent_policy == AIProfile::EXPERT);
            assert_eq!(c.table_seed, 4 + u32::try_from(i)?);
            assert_eq!(c.shuffle_seed, 519 + u64::try_from(i)?);
        }
        Ok(())
    }

    #[test]
    fn a_bad_source_or_changed_schedule_blocks_the_entire_round() -> Result<()> {
        let ids: Vec<_> = (0..43).map(|i| format!("test-{i}")).collect();
        let ordered = identities(&ids);
        let mut schedule = Schedule::build(&ordered)?;
        let data = sources(&ordered);
        assert!(schedule.resolve(&ordered, &data[..42]).is_err());
        assert!(
            schedule
                .resolve(&ordered, data.iter().chain([&data[0]]))
                .is_err()
        );
        for fault in 0..5 {
            let mut bad = sources(&ordered);
            let last = &mut bad[42];
            match fault {
                0 => last.family = ordered[0].family,
                1 => last.format = "commander".into(),
                2 => last.leaders.push(ISLAND),
                3 => last.deck_hash = "unrelated".into(),
                _ => *last.main.get_mut(&FOREST).unwrap() -= 1,
            }
            assert!(schedule.resolve(&ordered, &bad).is_err());
        }
        let mut reordered = ordered.clone();
        reordered.swap(0, 1);
        assert!(schedule.resolve(&reordered, &data).is_err());
        schedule.tables[85].opponent = ordered[0];
        assert!(schedule.resolve(&ordered, &data).is_err());
        Ok(())
    }
}
