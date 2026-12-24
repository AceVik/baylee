//! Fix the partner from admission metadata alone. Resolve the original
//! opponent main afterwards. No proposal receives a historical allocation.
use super::super::super::super::super::register;
use super::{Conditions, Result, Selection, ensure};
use crate::synergy::TrainingMain;
use baylee_cards::formats::HIGHLANDER;
use baylee_core::preset::{AIProfile, FormatId, HouseRules};
use std::collections::BTreeSet;

mod preparation;
mod schedule;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Identity<'a> {
    id: &'a str,
    family: u64,
    format: &'a str,
}

struct Pair<'a> {
    selection: Selection,
    tested: Identity<'a>,
    opponent: Identity<'a>,
}

fn pair<'a>(selection: Selection, ordered: &[Identity<'a>]) -> Result<Pair<'a>> {
    ensure!(ordered.len() == 43 && selection.scope.table == 2);
    ensure!(selection.keys[0] < selection.keys[1]);
    let mut ids = BTreeSet::new();
    for row in ordered {
        ensure!(row.format == HIGHLANDER);
        ensure!(!row.id.is_empty() && !row.id.contains(char::is_whitespace) && ids.insert(row.id));
    }
    let index = usize::try_from(selection.scope.list)?;
    let tested = *ordered
        .get(index)
        .ok_or_else(|| anyhow::anyhow!("unknown list position"))?;
    let opponent = ordered[index + 1..]
        .iter()
        .chain(&ordered[..index])
        .find(|row| row.family != tested.family)
        .copied()
        .ok_or_else(|| anyhow::anyhow!("no other family"))?;
    Ok(Pair {
        selection,
        tested,
        opponent,
    })
}

impl Pair<'_> {
    fn resolve<'a>(
        &self,
        sources: impl IntoIterator<Item = &'a TrainingMain>,
    ) -> Result<Conditions> {
        let mut tested = false;
        let mut opponent = None;
        for row in sources {
            if row.deck_hash == self.tested.id {
                ensure!(!tested && row.family == self.tested.family && row.format == HIGHLANDER);
                ensure!(row.leaders.is_empty());
                tested = true;
            } else if row.deck_hash == self.opponent.id {
                ensure!(opponent.is_none() && row.family == self.opponent.family);
                ensure!(row.format == HIGHLANDER && row.leaders.is_empty());
                opponent = Some(&row.main);
            }
        }
        ensure!(tested, "selected registration missing");
        let main = opponent.ok_or_else(|| anyhow::anyhow!("opponent registration missing"))?;
        // register verifies the submitted and reversed rows, including
        // canonical copy order, reference prints, counts and empty zones.
        let [opponent, _] = register(main)?;
        Ok(Conditions {
            opponent,
            format: FormatId::Highlander,
            rules: HouseRules::ranked(),
            pilot: AIProfile::EXPERT,
            opponent_policy: AIProfile::EXPERT,
            shuffle_seed: 517,
            table_seed: self.selection.scope.table,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::Scope;
    use super::*;
    use baylee_core::generated::index::{FOREST, ISLAND, LIGHTNING_BOLT, PLAINS, SWAMP};

    fn selected(list: u64) -> Selection {
        let mut keys = [(ISLAND, PLAINS, FOREST), (ISLAND, PLAINS, SWAMP)];
        keys.sort();
        Selection {
            scope: Scope { list, table: 2 },
            keys,
        }
    }

    fn fixture() -> Vec<TrainingMain> {
        (0..43u32)
            .map(|i| TrainingMain {
                deck_hash: format!("synthetic-{}", 43 - i),
                family: u64::from(i),
                format: HIGHLANDER.to_owned(),
                leaders: Vec::new(),
                main: [(LIGHTNING_BOLT, 1), (FOREST, i + 1), (ISLAND, 98 - i)].into(),
            })
            .collect()
    }

    fn identities(rows: &[TrainingMain]) -> Vec<Identity<'_>> {
        rows.iter()
            .map(|row| Identity {
                id: &row.deck_hash,
                family: row.family,
                format: &row.format,
            })
            .collect()
    }

    #[test]
    fn wrap_uses_admitted_order_and_the_original_opponent_library() -> Result<()> {
        let mut rows = fixture();
        rows[0].family = rows[42].family;
        let p = pair(selected(42), &identities(&rows))?;
        assert_eq!(p.opponent.id, rows[1].deck_hash);
        let c = p.resolve(rows.iter().rev())?;
        let expected = baylee_cards::ranked::registration(
            HIGHLANDER,
            &[
                "97 Island".into(),
                "2 Forest".into(),
                "1 Lightning Bolt".into(),
            ],
            &[],
            &[],
        )
        .map_err(anyhow::Error::msg)?;
        assert_eq!(c.opponent, expected.deck.main);
        assert_eq!((c.table_seed, c.shuffle_seed), (2, 517));
        assert_eq!(
            (c.pilot, c.opponent_policy),
            (AIProfile::EXPERT, AIProfile::EXPERT)
        );
        assert_eq!(
            (c.format, c.rules),
            (FormatId::Highlander, HouseRules::ranked())
        );
        Ok(())
    }

    #[test]
    fn invalid_order_metadata_has_no_partner() {
        let rows = fixture();
        let mut ordered = identities(&rows);
        assert!(pair(selected(43), &ordered).is_err());
        assert!(pair(selected(0), &ordered[..42]).is_err());
        let saved = ordered[42];
        ordered[42].id = "";
        assert!(pair(selected(0), &ordered).is_err());
        ordered[42] = ordered[1];
        assert!(pair(selected(0), &ordered).is_err());
        ordered[42] = Identity {
            format: "constructed",
            ..saved
        };
        assert!(pair(selected(0), &ordered).is_err());
        ordered[42] = saved;
        for row in &mut ordered {
            row.family = 1;
        }
        assert!(pair(selected(0), &ordered).is_err());
    }

    #[test]
    fn a_missing_foreign_or_unregistrable_partner_is_never_replaced() -> Result<()> {
        let rows = fixture();
        let p = pair(selected(0), &identities(&rows))?;
        assert_eq!(p.opponent.id, rows[1].deck_hash);
        assert!(p.resolve(rows.iter().skip(1)).is_err());
        assert!(p.resolve(rows.iter().chain([&rows[1]])).is_err());
        let mut sources = fixture();
        sources[1].deck_hash = "foreign".to_owned();
        assert!(p.resolve(&sources).is_err());
        sources[1].deck_hash.clone_from(&rows[1].deck_hash);
        sources[1].family += 1;
        assert!(p.resolve(&sources).is_err());
        sources[1].family = rows[1].family;
        sources[1].format = "standard".to_owned();
        assert!(p.resolve(&sources).is_err());
        sources[1].format = HIGHLANDER.to_owned();
        sources[1].main.remove(&ISLAND);
        assert!(register(&sources[2].main).is_ok());
        assert!(p.resolve(&sources).is_err());
        Ok(())
    }
}
