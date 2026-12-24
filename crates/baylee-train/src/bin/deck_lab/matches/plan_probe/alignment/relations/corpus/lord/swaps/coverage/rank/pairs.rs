//! Within-list support for two distinct printed creature options.
//! Each option reserves one copy. Every other copy remains a potential partner.
use super::{Axis, CardIndex, Input, Known, direct, printed_creature};
use anyhow::{Result, ensure};
use std::collections::BTreeMap;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Classes {
    pub no_known: usize,
    pub unchanged_only: usize,
    pub balanced: usize,
    pub unequal: usize,
}

impl Classes {
    fn record(&mut self, axis: &Axis) {
        match &axis.known {
            None => self.no_known += 1,
            Some(k) if k.gained != k.lost => self.unequal += 1,
            Some(k) if k.gained != 0 => self.balanced += 1,
            Some(_) => self.unchanged_only += 1,
        }
    }

    fn total(&self) -> usize {
        self.no_known + self.unchanged_only + self.balanced + self.unequal
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub eligible_names: usize,
    pub eligible_copies: usize,
    pub excluded_copies: usize,
    pub pairs: usize,
    pub outgoing: Classes,
    pub incoming: Classes,
    /// Masked, both tied, outgoing only, incoming only, same sign, opposite signs.
    pub joint: [usize; 6],
}

// Compare signs within the same pair. Reversing the options reverses both
// signs together, so the category is independent of the order of the names.
pub(super) fn joint_class(input: &Input) -> usize {
    use std::cmp::Ordering::Equal;

    let (Some(out), Some(inc)) = (&input.outgoing.known, &input.incoming.known) else {
        return 0;
    };
    match (out.gained.cmp(&out.lost), inc.gained.cmp(&inc.lost)) {
        (Equal, Equal) => 1,
        (_, Equal) => 2,
        (Equal, _) => 3,
        (a, b) if a == b => 4,
        _ => 5,
    }
}

struct Cache {
    names: Vec<(CardIndex, usize)>,
    edges: Vec<Vec<Option<bool>>>,
    excluded: usize,
}

impl Cache {
    fn new(main: &BTreeMap<CardIndex, u32>) -> Result<Self> {
        let mut names = Vec::new();
        let mut excluded = 0;
        for (&id, &copies) in main {
            ensure!(copies != 0, "empty main-deck entry");
            let copies = usize::try_from(copies)?;
            if printed_creature(id).is_some() {
                names.push((id, copies));
            } else {
                excluded += copies;
            }
        }
        // The diagonal represents two different physical copies of one name.
        let mut edges = Vec::with_capacity(names.len());
        for &(source, _) in &names {
            let row = names
                .iter()
                .map(|&(recipient, _)| direct::edge(source, recipient))
                .collect::<Result<Vec<_>>>()?;
            edges.push(row);
        }
        Ok(Self {
            names,
            edges,
            excluded,
        })
    }

    fn input(&self, first: usize, second: usize) -> Input {
        let axis = |incoming: bool| {
            let mut gained = 0;
            let mut lost = 0;
            let mut unchanged = 0;
            let mut unknown = 0;
            for (partner, &(_, copies)) in self.names.iter().enumerate() {
                let remaining = copies - usize::from(partner == first || partner == second);
                let edge = |option: usize| {
                    if incoming {
                        self.edges[partner][option]
                    } else {
                        self.edges[option][partner]
                    }
                };
                match edge(first).zip(edge(second)) {
                    Some((false, true)) => gained += remaining,
                    Some((true, false)) => lost += remaining,
                    Some(_) => unchanged += remaining,
                    None => unknown += remaining,
                }
            }
            Axis {
                known: (gained + lost + unchanged != 0).then_some(Known {
                    gained,
                    lost,
                    unchanged,
                }),
                unknown,
            }
        };
        Input {
            outgoing: axis(false),
            incoming: axis(true),
            excluded: self.excluded,
        }
    }
}

/// Pass the main-deck multiset alone. No commander or sideboard slots enter.
pub fn count(main: &BTreeMap<CardIndex, u32>) -> Result<Counts> {
    let cache = Cache::new(main)?;
    let n = cache.names.len();
    let mut result = Counts {
        eligible_names: n,
        eligible_copies: cache.names.iter().map(|&(_, copies)| copies).sum(),
        excluded_copies: cache.excluded,
        ..Counts::default()
    };
    for first in 0..n {
        for second in first + 1..n {
            let input = cache.input(first, second);
            result.outgoing.record(&input.outgoing);
            result.incoming.record(&input.incoming);
            result.joint[joint_class(&input)] += 1;
            result.pairs += 1;
        }
    }
    ensure!(result.pairs == n * n.saturating_sub(1) / 2);
    ensure!(result.outgoing.total() == result.pairs && result.incoming.total() == result.pairs);
    ensure!(result.joint.iter().sum::<usize>() == result.pairs);
    Ok(result)
}

mod tests {
    use super::super::{List, compare, list};
    use super::{Cache, Classes, Counts, Result, count, joint_class};
    use baylee_cards::deckgen::strategy::compute_multiset;
    use baylee_core::generated::index::{
        ELVISH_ARCHDRUID, FOREST, GENERAL_KUDRO_OF_DRANNITH as KUDRO, NORWOOD_RANGER as RANGER,
        SHADY_INFORMANT, TRAINED_JACKAL, VETERAN_ARMORSMITH, WOODLAND_DRUID,
    };

    fn checked(base: &List) -> Result<Counts> {
        let main = compute_multiset(&base.main, &[]);
        let cache = Cache::new(&main)?;
        assert!(cache.names.windows(2).all(|p| p[0].0 < p[1].0));
        let mut joint = [0; 6];
        for (i, &(first, _)) in cache.names.iter().enumerate() {
            let mut shorter = base.clone();
            let slot = shorter.main.iter().position(|&id| id == first).unwrap();
            shorter.main.remove(slot);
            for (j, &(second, _)) in cache.names.iter().enumerate().skip(i + 1) {
                let slot = shorter.main.iter().position(|&id| id == second).unwrap();
                let reference = compare(&shorter, slot, first, second)?;
                assert_eq!(cache.input(i, j), reference);
                let reverse = compare(&shorter, slot, second, first)?;
                assert_eq!(cache.input(j, i), reverse);
                assert_eq!(joint_class(&reference), joint_class(&reverse));
                joint[joint_class(&reference)] += 1;
            }
        }
        let counts = count(&main)?;
        assert_eq!(counts.joint, joint);
        Ok(counts)
    }

    fn classes(no_known: usize, unchanged_only: usize, balanced: usize, unequal: usize) -> Classes {
        Classes {
            no_known,
            unchanged_only,
            balanced,
            unequal,
        }
    }

    #[test]
    fn rank_pairs_count_each_name_pair_once_and_preserve_balance() -> Result<()> {
        let mut base = list(&[ELVISH_ARCHDRUID, KUDRO, RANGER, WOODLAND_DRUID]);
        let counts = checked(&base)?;
        assert_eq!(counts.pairs, 6);
        assert_eq!(counts.outgoing, classes(0, 3, 1, 2));
        assert_eq!(counts.incoming, classes(0, 3, 1, 2));
        // A balanced exchange and no changes both have zero net difference.
        // Ranger versus Kudro and Archdruid versus Druid have opposing signs.
        assert_eq!(counts.joint, [0, 4, 0, 0, 0, 2]);
        base.main.reverse();
        assert_eq!(checked(&base)?, counts);
        Ok(())
    }

    #[test]
    fn rank_pairs_joint_distinguishes_one_direction_same_sign_and_missing() -> Result<()> {
        let one_way = checked(&list(&[ELVISH_ARCHDRUID, RANGER, TRAINED_JACKAL]))?;
        assert_eq!(one_way.joint, [0, 1, 1, 1, 0, 0]);

        // The spare Archdruid both receives and grants the Elf bonus.
        let both = checked(&list(&[ELVISH_ARCHDRUID, ELVISH_ARCHDRUID, TRAINED_JACKAL]))?;
        assert_eq!(both.joint, [0, 0, 0, 0, 1, 0]);

        // The Armorsmith's unsupported modifier masks one direction even
        // when the other direction has a nonzero difference.
        let partial = checked(&list(&[VETERAN_ARMORSMITH, KUDRO, RANGER]))?;
        assert_eq!(partial.outgoing.unequal, 1);
        assert_eq!(partial.incoming.unequal, 1);
        assert_eq!(partial.joint, [3, 0, 0, 0, 0, 0]);
        Ok(())
    }

    #[test]
    fn rank_pairs_reserve_one_copy_each_and_keep_the_diagonal() -> Result<()> {
        let mut base = list(&[ELVISH_ARCHDRUID, RANGER, FOREST, SHADY_INFORMANT]);
        base.leaders.push(KUDRO);
        let empty = checked(&base)?;
        assert_eq!(empty.outgoing, classes(1, 0, 0, 0));
        assert_eq!(empty.incoming, classes(1, 0, 0, 0));
        assert_eq!(empty.joint, [1, 0, 0, 0, 0, 0]);
        base.main.extend([ELVISH_ARCHDRUID, ELVISH_ARCHDRUID]);
        let counts = checked(&base)?;
        assert_eq!((counts.eligible_names, counts.eligible_copies), (2, 4));
        assert_eq!((counts.pairs, counts.excluded_copies), (1, 2));
        assert_eq!(counts.outgoing, classes(0, 0, 0, 1));
        assert_eq!(counts.incoming, classes(0, 1, 0, 0));
        Ok(())
    }

    #[test]
    fn rank_pairs_mask_unsupported_sources_and_handle_tiny_lists() -> Result<()> {
        let counts = checked(&list(&[VETERAN_ARMORSMITH, RANGER, TRAINED_JACKAL]))?;
        assert_eq!(counts.outgoing, classes(2, 1, 0, 0));
        assert_eq!(counts.incoming, classes(1, 2, 0, 0));
        assert_eq!(checked(&list(&[]))?, Counts::default());
        assert_eq!(checked(&list(&[RANGER, RANGER]))?.pairs, 0);
        Ok(())
    }
}
