//! Concentration of printed matches across families. Only combine complete
//! triples observed together in one list. Never pool cards across lists.
use super::{BTreeMap, BTreeSet, CardIndex, Coverage, Result, ensure};

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Summary {
    both: usize,
    matched: usize,
    no_candidate: usize,
    only_unknown: usize,
    readable_without_match: usize,
    family_trios: usize,
    median_twice: Option<usize>,
    maximum: Option<usize>,
    distinct: [usize; 3],
    reused: [usize; 3],
}

impl Summary {
    pub(super) fn read(stats: &Coverage) -> Result<Self> {
        let free = &stats.matched.families;
        let paid: BTreeSet<_> = stats.paid.matches.values().flatten().copied().collect();
        let readable: BTreeSet<_> = stats
            .known
            .families
            .union(&stats.paid.readable)
            .copied()
            .collect();
        let candidates = &stats.proposed.families;
        ensure!(candidates.is_subset(&stats.all.families) && readable.is_subset(candidates));
        ensure!(free.is_subset(&readable) && paid.is_subset(&readable));
        let mut sizes = BTreeMap::<u64, usize>::new();
        let mut roles: [BTreeMap<CardIndex, BTreeSet<u64>>; 3] = Default::default();
        for (trio, families) in stats.matches.iter().chain(&stats.paid.matches) {
            ensure!(!families.is_empty());
            // A single printed outlet cannot be both free and paid.
            ensure!(!(stats.matches.contains_key(trio) && stats.paid.matches.contains_key(trio)));
            for &family in families {
                *sizes.entry(family).or_default() += 1;
            }
            for (role, &card) in roles.iter_mut().zip(trio) {
                role.entry(card).or_default().extend(families);
            }
        }
        ensure!(sizes.keys().copied().eq(free.union(&paid).copied()));
        let mut counts: Vec<_> = sizes.into_values().collect();
        counts.sort_unstable();
        let n = counts.len();
        Ok(Self {
            both: free.intersection(&paid).count(),
            matched: n,
            no_candidate: stats.all.families.len() - candidates.len(),
            only_unknown: candidates.len() - readable.len(),
            readable_without_match: readable.len() - n,
            family_trios: counts.iter().sum(),
            median_twice: (n != 0).then(|| counts[(n - 1) / 2] + counts[n / 2]),
            maximum: counts.last().copied(),
            distinct: roles.each_ref().map(BTreeMap::len),
            reused: roles.map(|role| role.values().filter(|families| families.len() > 1).count()),
        })
    }

    pub(super) fn print(&self, format: &str) {
        let median = self
            .median_twice
            .map_or_else(|| "none".into(), |n| format!("{}.{}", n / 2, n % 2 * 5));
        println!(
            "combined {format} both={} matched={} no_candidate={} only_unknown={} readable_without_match={} family_trios={} median={median} max={:?} distinct_by_role={:?} reused_by_role={:?}",
            self.both,
            self.matched,
            self.no_candidate,
            self.only_unknown,
            self.readable_without_match,
            self.family_trios,
            self.maximum,
            self.distinct,
            self.reused,
        );
    }
}

#[test]
fn repeats_do_not_inflate_roles_or_family_sizes() -> Result<()> {
    use baylee_core::generated::index::{
        BLOOD_ARTIST, CORRUPTED_HARVESTER, GOBLIN_INSTIGATOR, JOEL_RESOLUTE_SURVIVOR,
        MIDNIGHT_REAPER, VISCERA_SEER,
    };
    let mut stats = Coverage::default();
    assert_eq!(Summary::read(&stats)?, Summary::default());
    for (family, outlet, observer) in [
        (1, VISCERA_SEER, BLOOD_ARTIST),
        (1, VISCERA_SEER, BLOOD_ARTIST),
        (1, CORRUPTED_HARVESTER, BLOOD_ARTIST),
        (2, CORRUPTED_HARVESTER, BLOOD_ARTIST),
        (3, VISCERA_SEER, MIDNIGHT_REAPER),
        (4, VISCERA_SEER, JOEL_RESOLUTE_SURVIVOR),
        (5, VISCERA_SEER, VISCERA_SEER),
    ] {
        stats.include(
            family,
            &[vec![GOBLIN_INSTIGATOR], vec![outlet], vec![observer]],
        );
    }
    assert_eq!(
        Summary::read(&stats)?,
        Summary {
            both: 1,
            matched: 2,
            no_candidate: 1,
            only_unknown: 1,
            readable_without_match: 1,
            family_trios: 3,
            median_twice: Some(3),
            maximum: Some(2),
            distinct: [1, 2, 1],
            reused: [1, 1, 1],
        }
    );
    stats.include(
        6,
        &[
            vec![GOBLIN_INSTIGATOR],
            vec![VISCERA_SEER],
            vec![BLOOD_ARTIST],
        ],
    );
    let odd = Summary::read(&stats)?;
    assert_eq!(odd.median_twice, Some(2));
    assert_eq!(odd.reused, [1, 2, 1]);
    Ok(())
}
