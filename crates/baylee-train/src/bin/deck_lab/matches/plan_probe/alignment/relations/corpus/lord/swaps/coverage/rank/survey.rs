//! Historical training lists only. Support counts are not preference labels.
use super::pairs::{Classes, count};
use anyhow::{Result, ensure};
use baylee_train::working::repo_root;
use baylee_train_ops::files::{hex, sha256};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub(super) struct Support {
    pairs: usize,
    lists: usize,
    families: BTreeSet<u64>,
}

impl Support {
    pub(super) fn record(&mut self, n: usize, family: u64) {
        self.pairs += n;
        if n > 0 {
            self.lists += 1;
            self.families.insert(family);
        }
    }

    pub(super) fn totals(&self) -> (usize, usize, usize) {
        (self.pairs, self.lists, self.families.len())
    }
}

fn measures(classes: &Classes) -> [usize; 4] {
    [
        classes.no_known,
        classes.unchanged_only,
        classes.balanced,
        classes.unequal,
    ]
}

#[derive(Default)]
struct Group {
    lists: usize,
    families: BTreeSet<u64>,
    with_pairs: Support,
    outgoing: [Support; 4],
    incoming: [Support; 4],
    joint: [Support; 6],
    contrasts: Support,
}

#[test]
#[ignore = "read only the pinned 963 train_active registrations"]
fn training_rank_pair_support() -> Result<()> {
    let path = repo_root().join("data/decks/manifest.v4.json");
    let source = "97892f5a86a5c1708a9bf82de040c5ae7415cec8034e81318a73e518fcb4cdf9";
    ensure!(sha256(&path)? == source);
    let (lists, training) = crate::synergy::training_mains()?;
    ensure!(sha256(&path)? == source && lists.len() == 963);
    ensure!(
        hex(&Sha256::digest(training))
            == "6c33e238ed1ad2cd31ac9b1d9d8898578e952fa3bf854beb0f29e633e25336a3"
    );
    let mut groups = BTreeMap::<String, Group>::new();
    for list in lists {
        let row = count(&list.main)?;
        let contrasts = row.joint[2..].iter().sum::<usize>();
        ensure!(row.joint.iter().sum::<usize>() == row.pairs);
        ensure!(row.joint[2] + row.joint[4] + row.joint[5] <= row.outgoing.unequal);
        ensure!(row.joint[3] + row.joint[4] + row.joint[5] <= row.incoming.unequal);
        ensure!(list.format != "all");
        for key in ["all", list.format.as_str()] {
            let group = groups.entry(key.to_owned()).or_default();
            group.lists += 1;
            group.families.insert(list.family);
            group.with_pairs.record(row.pairs, list.family);
            group.contrasts.record(contrasts, list.family);
            for (counter, n) in group.joint.iter_mut().zip(row.joint) {
                counter.record(n, list.family);
            }
            for (bucket, classes) in [
                (&mut group.outgoing, &row.outgoing),
                (&mut group.incoming, &row.incoming),
            ] {
                for (counter, n) in bucket.iter_mut().zip(measures(classes)) {
                    counter.record(n, list.family);
                }
            }
        }
    }
    ensure!(groups["all"].families.len() == 961);
    println!(
        "Each triple counts pairs, lists and families. Classes are masked, unchanged only, balanced, unequal. A list or family may span classes."
    );
    println!(
        "Joint classes are either masked, both net zero, outgoing only, incoming only, same sign, opposite signs. Contrasts require both axes available and at least one nonzero net change."
    );
    for (name, g) in groups {
        for axis in [&g.outgoing, &g.incoming] {
            ensure!(axis.iter().map(|s| s.pairs).sum::<usize>() == g.with_pairs.pairs);
        }
        println!(
            "{name} lists={} families={} with_pairs={:?} outgoing={:?} incoming={:?}",
            g.lists,
            g.families.len(),
            g.with_pairs.totals(),
            g.outgoing.each_ref().map(Support::totals),
            g.incoming.each_ref().map(Support::totals)
        );
        println!(
            "{name} joint={:?} contrasts={:?}",
            g.joint.each_ref().map(Support::totals),
            g.contrasts.totals()
        );
    }
    Ok(())
}
