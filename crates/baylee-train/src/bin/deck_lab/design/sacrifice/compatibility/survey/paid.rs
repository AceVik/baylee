//! Separate counts for a known token and a printed mana requirement.
//! No assertion about mana available in a particular position.
use super::{BTreeMap, BTreeSet, CardIndex, Links, Outcomes, Result, ensure};

#[derive(Default)]
pub(super) struct Inventory {
    by_cost: BTreeMap<String, Outcomes>,
    compatible: Outcomes,
    families: BTreeSet<u64>,
    pub(super) readable: BTreeSet<u64>,
    pub(super) matches: BTreeMap<[CardIndex; 3], BTreeSet<u64>>,
}

impl Inventory {
    pub(super) fn record(&mut self, family: u64, trio: [CardIndex; 3], links: Links) {
        let Some((mana, filter)) = links.paid else {
            return;
        };
        assert!(links.payment.is_none());
        let result = links.compatible_with(filter);
        self.compatible.add(result);
        self.by_cost
            .entry(mana.to_string())
            .or_default()
            .add(result);
        self.families.insert(family);
        if result.is_some() {
            self.readable.insert(family);
        }
        if result == Some(true) {
            self.matches.entry(trio).or_default().insert(family);
        }
    }

    pub(super) fn check(&self, format: &str, masked_free: usize) -> Result<()> {
        let total = self.compatible.total();
        ensure!(total <= masked_free);
        ensure!(self.by_cost.values().map(Outcomes::total).sum::<usize>() == total);
        let matched: BTreeSet<_> = self.matches.values().flatten().copied().collect();
        ensure!(matched.is_subset(&self.readable) && self.readable.is_subset(&self.families));
        let unique: usize = self.matches.values().map(BTreeSet::len).sum();
        ensure!(unique <= self.compatible.yes);
        println!(
            "paid {format} triples={total} families={} readable_families={} matched_families={} trios={} family_trios={unique} repeated_across_families={} compatible={:?}",
            self.families.len(),
            self.readable.len(),
            matched.len(),
            self.matches.len(),
            self.matches.values().filter(|v| v.len() > 1).count(),
            self.compatible
        );
        if format == "all" {
            for (mana, counts) in &self.by_cost {
                println!("paid {format} mana={mana} compatible={counts:?}");
            }
        }
        Ok(())
    }
}

#[test]
fn fixed_mana_does_not_turn_masked_filters_into_misses_or_free_payments() -> Result<()> {
    use super::Coverage;
    use baylee_core::generated::index::{
        BLOOD_ARTIST, CORRUPTED_HARVESTER, GOBLIN_INSTIGATOR, JOEL_RESOLUTE_SURVIVOR,
        MIDNIGHT_REAPER, SAILOR_OF_MEANS, VAMPIRIC_RITES, VISCERA_SEER,
    };
    let mut stats = Coverage::default();
    for (family, source, outlet, observer) in [
        (1, GOBLIN_INSTIGATOR, CORRUPTED_HARVESTER, BLOOD_ARTIST),
        (1, GOBLIN_INSTIGATOR, CORRUPTED_HARVESTER, BLOOD_ARTIST),
        (2, GOBLIN_INSTIGATOR, CORRUPTED_HARVESTER, BLOOD_ARTIST),
        (3, GOBLIN_INSTIGATOR, VAMPIRIC_RITES, MIDNIGHT_REAPER),
        (4, SAILOR_OF_MEANS, VAMPIRIC_RITES, BLOOD_ARTIST),
        (5, GOBLIN_INSTIGATOR, VAMPIRIC_RITES, JOEL_RESOLUTE_SURVIVOR),
        (6, GOBLIN_INSTIGATOR, VISCERA_SEER, BLOOD_ARTIST),
    ] {
        stats.include(family, &[vec![source], vec![outlet], vec![observer]]);
    }
    assert_eq!(
        stats.compatible,
        Outcomes {
            unknown: 6,
            no: 0,
            yes: 1
        }
    );
    let paid = stats.paid;
    assert_eq!(
        paid.compatible,
        Outcomes {
            unknown: 1,
            no: 2,
            yes: 3
        }
    );
    assert_eq!(paid.by_cost["{B}"].yes, 3);
    assert_eq!(paid.by_cost["{1}{B}"].unknown, 1);
    assert_eq!(paid.families.len(), 5);
    assert_eq!(paid.readable.len(), 4);
    assert_eq!(paid.matches.len(), 1);
    assert_eq!(
        paid.matches[&[GOBLIN_INSTIGATOR, CORRUPTED_HARVESTER, BLOOD_ARTIST]],
        BTreeSet::from([1, 2])
    );
    assert!(paid.check("fixture", 5).is_err());
    paid.check("fixture", stats.payment.unknown)
}
