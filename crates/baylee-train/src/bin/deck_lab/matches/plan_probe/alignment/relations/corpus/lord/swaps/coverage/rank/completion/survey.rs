//! Paired coverage of a deterministic unobserved alternative. The two
//! options have no preference labels and the counts never affect selection.
use super::super::{pairs::joint_class, survey::Support};
use super::{
    BTreeMap, BTreeSet, CardIndex, Choice, Pool, Result, TrainingMain, Zones, contrast, ensure,
};
use crate::synergy::zones::available;

#[derive(Default)]
struct Group {
    lists: usize,
    families: BTreeSet<u64>,
    names: usize,
    choices: [Support; 3],
    joint: [Support; 6],
    contrasts: Support,
    alternatives: BTreeMap<CardIndex, usize>,
}

impl Group {
    fn check(&self) -> Result<()> {
        let matched = self.choices[2].totals().0;
        ensure!(self.choices.iter().map(|s| s.totals().0).sum::<usize>() == self.names);
        ensure!(self.joint.iter().map(|s| s.totals().0).sum::<usize>() == matched);
        ensure!(self.alternatives.values().sum::<usize>() == matched);
        ensure!(
            self.joint[2..].iter().map(|s| s.totals().0).sum::<usize>()
                == self.contrasts.totals().0
        );
        Ok(())
    }

    fn concentration(&self) -> (usize, usize) {
        (
            self.alternatives.len(),
            self.alternatives
                .values()
                .copied()
                .max()
                .unwrap_or_default(),
        )
    }
}

fn survey(rows: &[(TrainingMain, Zones)]) -> Result<BTreeMap<String, Group>> {
    let mut pool = Pool::default();
    for (list, _) in rows {
        pool.insert(list);
    }
    let mut groups = BTreeMap::<String, Group>::new();
    for (list, zones) in rows {
        ensure!(!list.format.is_empty() && list.format != "all");
        let mut choices = [0; 3];
        let mut joint = [0; 6];
        let mut alternatives = Vec::new();
        for &observed in list.main.keys() {
            match pool.choose(list, zones, observed) {
                Choice::Ineligible => choices[0] += 1,
                Choice::Unmatched => choices[1] += 1,
                Choice::Matched(other) => {
                    let input = contrast(list, observed, other)?;
                    joint[joint_class(&input)] += 1;
                    choices[2] += 1;
                    alternatives.push(other);
                }
            }
        }
        ensure!(choices.iter().sum::<usize>() == list.main.len());
        ensure!(joint.iter().sum::<usize>() == choices[2]);
        for key in ["all", list.format.as_str()] {
            let group = groups.entry(key.to_owned()).or_default();
            group.lists += 1;
            group.families.insert(list.family);
            group.names += list.main.len();
            for (counter, n) in group.choices.iter_mut().zip(choices) {
                counter.record(n, list.family);
            }
            for (counter, n) in group.joint.iter_mut().zip(joint) {
                counter.record(n, list.family);
            }
            group.contrasts.record(joint[2..].iter().sum(), list.family);
            for &id in &alternatives {
                *group.alternatives.entry(id).or_default() += 1;
            }
        }
    }
    for g in groups.values() {
        g.check()?;
    }
    Ok(groups)
}

#[test]
fn completion_counts_each_name_once_and_deduplicates_families_per_class() -> Result<()> {
    use super::tests::row;
    use baylee_core::generated::index::{
        ELVISH_ARCHDRUID, FOREST, NORWOOD_RANGER as RANGER, WOODLAND_DRUID,
    };
    let mut separate = row(3, &[RANGER], &[]);
    separate.0.format = "constructed".into();
    let mut rows = vec![
        row(1, &[RANGER, ELVISH_ARCHDRUID, FOREST], &[]),
        row(1, &[RANGER, FOREST, FOREST], &[]),
        row(2, &[WOODLAND_DRUID], &[]),
        separate,
    ];
    for _ in 0..2 {
        let groups = survey(&rows)?;
        let all = &groups["all"];
        assert_eq!((all.names, all.lists, all.families.len()), (7, 4, 3));
        assert_eq!(
            all.choices.each_ref().map(Support::totals),
            [(2, 2, 1), (2, 2, 2), (3, 3, 2)]
        );
        assert_eq!(all.joint[0].totals(), (2, 2, 2));
        assert_eq!(all.joint[3].totals(), (1, 1, 1));
        assert_eq!(all.contrasts.totals(), (1, 1, 1));
        assert_eq!(all.concentration(), (2, 2));
        assert_eq!(groups["commander"].choices[2].totals(), (3, 3, 2));
        assert_eq!(groups["constructed"].choices[1].totals(), (1, 1, 1));
        assert_eq!(groups["constructed"].concentration(), (0, 0));
        rows.reverse();
    }
    Ok(())
}

#[test]
#[ignore = "read only eligible registrations from the pinned training inventory"]
fn training_completion_coverage() -> Result<()> {
    let groups = survey(&available()?)?;
    ensure!(groups["all"].lists == 952);
    println!(
        "Triples count distinct names per list, lists and families. Choices are ineligible, unmatched, matched."
    );
    println!(
        "Joint classes are masked, both net zero, outgoing only, incoming only, same sign, opposite signs. Alternatives count distinct cards and maximum uses."
    );
    for (key, g) in groups {
        println!(
            "{key} lists={} families={} names={} choices={:?} joint={:?} contrasts={:?} alternatives={:?}",
            g.lists,
            g.families.len(),
            g.names,
            g.choices.each_ref().map(Support::totals),
            g.joint.each_ref().map(Support::totals),
            g.contrasts.totals(),
            g.concentration()
        );
    }
    Ok(())
}
