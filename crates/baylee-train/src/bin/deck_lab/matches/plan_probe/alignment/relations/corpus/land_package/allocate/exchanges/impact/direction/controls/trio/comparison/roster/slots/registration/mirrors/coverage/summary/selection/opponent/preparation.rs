//! Freeze the first eligible Even pair before resolving either family's
//! original registration. Only the opponent contributes an original main.
use super::super::super::super::super::super::super::super::usage::highlander_choices;
use super::super::super::super::super::super::{Counts, List, compare};
use super::super::super::super::super::{Roster, registered, tests::conditions};
use super::super::{Candidate, Method, Plan, Scope, Triples};
use super::{
    BTreeSet, Conditions, HIGHLANDER, Identity, Result, Selection, TrainingMain, ensure, pair,
};

struct Prepared {
    selected: Selection,
    conditions: Conditions,
    rows: Triples,
    shared: [[bool; 3]; 3],
}

impl Prepared {
    fn plan(&self) -> Result<Plan<'_>> {
        let scope = self.selected.scope;
        ensure!(scope.table == 2 && self.conditions.shuffle_seed == 517);
        let keys = self.selected.keys.map(|key| (Method::Even, key));
        ensure!(self.rows.keys().copied().eq(keys));
        let plan = Plan::build(scope, &self.conditions, &self.rows)?;
        // The real opponent changes every full input. The six roles
        // must still share exactly the same ordered mains in each seat.
        let [a, b] = keys.map(|k| plan.links[&k]);
        let mut common = 0;
        for (i, left) in a.iter().enumerate() {
            for (j, right) in b.iter().enumerate() {
                let same = self.shared[i][j];
                common += usize::from(same);
                for seat in 0..2 {
                    let x = plan.starts[left[seat]];
                    let y = plan.starts[right[seat]];
                    ensure!(x.seat == seat && y.seat == seat);
                    ensure!((x == y) == same && (left[seat] == right[seat]) == same);
                    ensure!(left[seat] != right[1 - seat]);
                }
            }
        }
        ensure!(common > 0 && plan.starts.len() + 2 * common == 12);
        Ok(plan)
    }

    fn second_conditions(&self) -> Conditions {
        Conditions {
            table_seed: 3,
            shuffle_seed: 518,
            ..self.conditions.clone()
        }
    }

    // Rebuild both schedules without playing. The original opponent and
    // aligned decks are frozen before either schedule is inspected.
    fn second_plan<'a>(&'a self, conditions: &'a Conditions) -> Result<Plan<'a>> {
        let first = self.plan()?;
        ensure!(
            conditions == &self.second_conditions(),
            "changed second table"
        );
        let scope = Scope {
            table: 3,
            ..first.scope
        };
        let second = Plan::build(scope, conditions, &self.rows)?;
        ensure!(first.links == second.links && first.starts.len() == second.starts.len());
        for (old, new) in first.starts.iter().zip(&second.starts) {
            ensure!(old.main == new.main && old.seat == new.seat);
            ensure!(!first.starts.contains(new), "start shared across tables");
        }
        Ok(second)
    }
}

pub(super) fn proposals(rest: &Counts, places: u32) -> Result<Triples> {
    let list = List {
        rest,
        places,
        format: HIGHLANDER,
        leaders: &[],
    };
    let source = compare(rest, places, list.format, list.leaders)?;
    registered(&Roster::build(list, &source)?, &source)
}

fn prepare(decks: &[&TrainingMain]) -> Result<Prepared> {
    // Admission checks all 762 learning IDs, the 677 choices and every
    // exclusion. Keep its exact filtered order, including empty proposals.
    let choices = highlander_choices(decks)?;
    let ordered: Vec<_> = choices
        .iter()
        .map(|&(id, family, _, _)| Identity {
            id,
            family,
            format: HIGHLANDER,
        })
        .collect();
    ensure!(ordered.len() == 43);
    ensure!(
        ordered
            .iter()
            .map(|r| r.family)
            .collect::<BTreeSet<_>>()
            .len()
            == 43
    );
    ensure!(choices.iter().map(|r| u64::from(r.3)).sum::<u64>() == 1111);
    let placeholder = conditions()?;
    for (index, (_, _, rest, places)) in choices.iter().enumerate() {
        let scope = Scope {
            list: u64::try_from(index)?,
            table: 2,
        };
        let mut rows = proposals(rest, *places)?;
        let plan = Plan::build(scope, &placeholder, &rows)?;
        let candidate = Candidate {
            conditions: &placeholder,
            rows: &rows,
            plan: &plan,
        };
        let Some(selected) = candidate.first_pair(scope)? else {
            continue;
        };
        let [a, b] = selected.keys.map(|k| plan.links[&(Method::Even, k)]);
        let shared = a.map(|left| b.map(|right| left == right));
        rows.retain(|&(method, key), _| method == Method::Even && selected.keys.contains(&key));
        let conditions = pair(selected, &ordered)?.resolve(decks.iter().copied())?;
        let prepared = Prepared {
            selected,
            conditions,
            rows,
            shared,
        };
        prepared.plan()?;
        return Ok(prepared);
    }
    anyhow::bail!("no eligible Even mirror pair")
}

#[test]
#[ignore = "one fixed learning table, 12 direct games then unique seated starts only"]
fn learning_highlander_house_mirrors() -> Result<()> {
    use super::super::super::super::super::super::super::super::super::super::super::super::super::super::partition;
    use super::super::super::super::super::results::house::learning_check;

    let learn = partition::pinned()?.learn;
    let decks: Vec<_> = learn.iter().map(|(deck, _)| deck).collect();
    let prepared = prepare(&decks)?;
    let plan = prepared.plan()?;
    learning_check(&plan, &prepared.conditions, &prepared.rows)
}

#[test]
#[ignore = "one fixed second learning table, 8 recorded starts then 12 direct references"]
fn learning_highlander_recorded_mirrors() -> Result<()> {
    use super::super::super::super::super::super::super::super::super::super::super::super::super::super::partition;
    use super::super::super::super::super::results::house::recorded_check;

    let learn = partition::pinned()?.learn;
    let decks: Vec<_> = learn.iter().map(|(deck, _)| deck).collect();
    let prepared = prepare(&decks)?;
    let conditions = prepared.second_conditions();
    let plan = prepared.second_plan(&conditions)?;
    recorded_check(&plan, &conditions, &prepared.rows)
}

#[cfg(test)]
mod tests {
    use super::super::super::super::super::super::super::super::super::usage::synthetic_learning;
    use super::*;
    use baylee_core::generated::index::{
        DELVER_OF_SECRETS, ISLAND, LIGHTNING_BOLT, MOUNTAIN, SWORDS_TO_PLOWSHARES, WASTES,
    };

    fn check_second_table(prepared: &Prepared) -> Result<()> {
        let original = prepared.plan()?;
        let conditions = prepared.second_conditions();
        let second = prepared.second_plan(&conditions)?;
        assert_eq!(
            second.scope,
            Scope {
                list: original.scope.list,
                table: 3
            }
        );
        assert_eq!((conditions.table_seed, conditions.shuffle_seed), (3, 518));
        ensure!(
            conditions.opponent == prepared.conditions.opponent,
            "changed opponent"
        );
        ensure!(second.links == original.links, "changed role bindings");
        for (key, roles) in &original.links {
            for (role, seats) in roles.iter().enumerate() {
                for (seat, &id) in seats.iter().enumerate() {
                    let new = second.starts[second.links[key][role][seat]];
                    assert!(new.main == original.starts[id].main && new.seat == seat);
                    assert!(!original.starts.contains(&new));
                }
            }
        }
        for fault in 0..4 {
            let mut changed = conditions.clone();
            match fault {
                0 => changed.table_seed = 2,
                1 => changed.shuffle_seed = 517,
                2 => changed.opponent.reverse(),
                _ => changed.opponent_policy = baylee_core::preset::AIProfile::STEADY,
            }
            assert!(prepared.second_plan(&changed).is_err());
        }
        ensure!(prepared.plan()? == original, "changed original table");
        Ok(())
    }

    #[test]
    fn admission_order_and_only_the_opponents_original_basics_matter() -> Result<()> {
        let mut data = synthetic_learning();
        let first = data
            .iter()
            .position(|row| row.format == HIGHLANDER && row.main.contains_key(&MOUNTAIN))
            .unwrap();
        // Original slots 26 + 26 + 26. Delver defers all pairs on list 0.
        data[first].main = [
            (LIGHTNING_BOLT, 1),
            (DELVER_OF_SECRETS, 1),
            (WASTES, 72),
            (MOUNTAIN, 26),
        ]
        .into();
        let tested = first + 1;
        data[tested].main = [
            (LIGHTNING_BOLT, 1),
            (SWORDS_TO_PLOWSHARES, 1),
            (WASTES, 93),
            (MOUNTAIN, 5),
        ]
        .into();
        data[tested + 1].main = [(LIGHTNING_BOLT, 1), (WASTES, 52), (MOUNTAIN, 47)].into();
        let run = |data: &[TrainingMain]| prepare(&data.iter().collect::<Vec<_>>());
        let a = run(&data)?;
        assert_eq!(a.selected.scope, Scope { list: 1, table: 2 });
        assert_eq!(
            a.conditions.opponent,
            super::super::register(&data[tested + 1].main)?[0]
        );
        assert_ne!(a.conditions.opponent, conditions()?.opponent);
        assert_eq!(a.plan()?.links.len(), 2);
        assert!(a.plan()?.starts.len() <= 10);
        check_second_table(&a)?;
        data[tested].main.remove(&MOUNTAIN);
        data[tested].main.insert(ISLAND, 5);
        let mut b = run(&data)?;
        assert_eq!(a.plan()?, b.plan()?);
        b.shared[0][0] = !b.shared[0][0];
        assert!(b.plan().is_err());
        assert!(b.second_plan(&b.second_conditions()).is_err());
        data[tested + 1].main.remove(&WASTES);
        assert!(run(&data).is_err());
        Ok(())
    }
}
