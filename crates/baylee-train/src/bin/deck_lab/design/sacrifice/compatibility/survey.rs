//! Count ordered roles on three distinct main-deck names within one list.
//! A broad role bit only selects candidates. Missing evidence is reported
//! separately and never used as a negative example.
use super::super::{CardProfile, ROLE_DEATH_PAYOFF, ROLE_SAC_OUTLET, ROLE_TOKENS};
use super::{CardIndex, Links, links};
use crate::synergy::TrainingMain;
use anyhow::{Context as _, Result, ensure};
use std::collections::{BTreeMap, BTreeSet};

mod combined;
mod gaps;
mod paid;
mod shapes;

#[derive(Debug, Default, PartialEq, Eq)]
struct Outcomes {
    unknown: usize,
    no: usize,
    yes: usize,
}

impl Outcomes {
    fn add(&mut self, value: Option<bool>) {
        match value {
            None => self.unknown += 1,
            Some(false) => self.no += 1,
            Some(true) => self.yes += 1,
        }
    }

    fn total(&self) -> usize {
        self.unknown + self.no + self.yes
    }
}

#[derive(Default)]
struct Support {
    lists: usize,
    families: BTreeSet<u64>,
}

impl Support {
    fn record(&mut self, family: u64) {
        self.lists += 1;
        self.families.insert(family);
    }

    fn counts(&self) -> (usize, usize) {
        (self.lists, self.families.len())
    }
}

#[derive(Default)]
struct Coverage {
    all: Support,
    proposed: Support,
    known: Support,
    matched: Support,
    roles: [usize; 3],
    creature: Outcomes,
    payment: Outcomes,
    death: Outcomes,
    compatible: Outcomes,
    gaps: gaps::Inventory,
    paid: paid::Inventory,
    matches: BTreeMap<[CardIndex; 3], BTreeSet<u64>>,
}

pub(super) fn candidates(names: &BTreeSet<CardIndex>) -> Result<[Vec<CardIndex>; 3]> {
    let mut groups = [Vec::new(), Vec::new(), Vec::new()];
    for &id in names {
        let def = baylee_cards::by_index(id).context("unknown main-deck card")?;
        let bits = CardProfile::from_def(def).roles;
        for (group, mask) in
            groups
                .iter_mut()
                .zip([ROLE_TOKENS, ROLE_SAC_OUTLET, ROLE_DEATH_PAYOFF])
        {
            if bits & mask != 0 {
                group.push(id);
            }
        }
    }
    Ok(groups)
}

impl Coverage {
    fn include(&mut self, family: u64, groups: &[Vec<CardIndex>; 3]) {
        self.all.record(family);
        for (count, group) in self.roles.iter_mut().zip(groups) {
            *count += group.len();
        }
        let before = self.compatible.total();
        let unknown = self.compatible.unknown;
        let matched = self.compatible.yes;
        let [sources, outlets, observers] = groups;
        for &source in sources {
            for &outlet in outlets {
                for &observer in observers {
                    if source == outlet || source == observer || outlet == observer {
                        continue;
                    }
                    let result = links([source, outlet, observer]);
                    self.gaps.record(family, [source, outlet, observer], result);
                    self.creature.add(result.map(|v| v.creature));
                    // Both checks need the type. An unknown source does not
                    // count against either downstream filter's coverage.
                    if let Some(value) = result {
                        self.payment.add(value.payment);
                        self.death.add(value.death);
                        self.paid.record(family, [source, outlet, observer], value);
                    }
                    let compatible = result.and_then(Links::compatible);
                    self.compatible.add(compatible);
                    if compatible == Some(true) {
                        self.matches
                            .entry([source, outlet, observer])
                            .or_default()
                            .insert(family);
                    }
                }
            }
        }
        let added = self.compatible.total() - before;
        if added != 0 {
            self.proposed.record(family);
        }
        if added > self.compatible.unknown - unknown {
            self.known.record(family);
        }
        if self.compatible.yes > matched {
            self.matched.record(family);
        }
    }

    fn print(&self, format: &str) -> Result<()> {
        ensure!(self.creature.total() == self.compatible.total());
        ensure!(self.creature.yes + self.creature.no == self.payment.total());
        ensure!(self.payment.total() == self.death.total());
        ensure!(self.compatible.unknown >= self.creature.unknown);
        println!(
            "{format} (lists, families) all={:?} proposed={:?} known={:?} matched={:?} roles={:?} triples={} creature={:?} payment={:?} death={:?} compatible={:?}",
            self.all.counts(),
            self.proposed.counts(),
            self.known.counts(),
            self.matched.counts(),
            self.roles,
            self.compatible.total(),
            self.creature,
            self.payment,
            self.death,
            self.compatible,
        );
        let unique: usize = self.matches.values().map(BTreeSet::len).sum();
        let families: BTreeSet<_> = self.matches.values().flatten().copied().collect();
        ensure!(families == self.matched.families && unique <= self.compatible.yes);
        let distinct: [usize; 3] = std::array::from_fn(|i| {
            self.matches
                .keys()
                .map(|trio| trio[i])
                .collect::<BTreeSet<_>>()
                .len()
        });
        println!(
            "supported {format} trios={} family_trios={unique} distinct_by_role={distinct:?} repeated_across_families={}",
            self.matches.len(),
            self.matches.values().filter(|v| v.len() > 1).count()
        );
        self.gaps
            .check(format, self.creature.unknown, self.payment.unknown)?;
        self.paid.check(format, self.payment.unknown)?;
        combined::Summary::read(self)?.print(format);
        Ok(())
    }
}

pub(crate) fn report<'a>(decks: impl Iterator<Item = &'a TrainingMain>) -> Result<()> {
    let mut formats = BTreeMap::<&str, Coverage>::new();
    for deck in decks {
        ensure!(deck.format != "all" && !deck.format.is_empty());
        ensure!(deck.main.values().all(|n| *n > 0));
        let groups = candidates(&deck.main.keys().copied().collect())?;
        for key in ["all", deck.format.as_str()] {
            formats
                .entry(key)
                .or_default()
                .include(deck.family, &groups);
        }
    }
    ensure!(formats.get("all").context("empty inventory")?.all.counts() == (762, 760));
    for (key, stats) in formats {
        stats.print(key)?;
    }
    Ok(())
}

#[test]
fn coverage_separates_role_collisions_and_unknowns_from_mismatches() -> Result<()> {
    use baylee_core::generated::index::{
        ATOG, BLOOD_ARTIST, CALL_OF_THE_HERD, JOEL_RESOLUTE_SURVIVOR, PITILESS_PLUNDERER,
        VISCERA_SEER,
    };
    let mut stats = Coverage::default();
    let valid = candidates(&BTreeSet::from([
        CALL_OF_THE_HERD,
        VISCERA_SEER,
        BLOOD_ARTIST,
    ]))?;
    stats.include(1, &valid);
    stats.include(1, &valid);
    stats.include(
        2,
        &candidates(&BTreeSet::from([CALL_OF_THE_HERD, ATOG, BLOOD_ARTIST]))?,
    );
    stats.include(
        3,
        &candidates(&BTreeSet::from([
            CALL_OF_THE_HERD,
            VISCERA_SEER,
            JOEL_RESOLUTE_SURVIVOR,
        ]))?,
    );
    // The Plunderer has both bits but cannot occupy two slots by itself.
    stats.include(
        4,
        &candidates(&BTreeSet::from([PITILESS_PLUNDERER, VISCERA_SEER]))?,
    );
    stats.include(
        5,
        &candidates(&BTreeSet::from([
            PITILESS_PLUNDERER,
            VISCERA_SEER,
            BLOOD_ARTIST,
        ]))?,
    );
    assert_eq!(stats.all.counts(), (6, 5));
    assert_eq!(stats.proposed.counts(), (5, 4));
    assert_eq!(stats.known.counts(), (3, 2));
    assert_eq!(stats.matched.counts(), (2, 1));
    assert_eq!(
        stats.matches,
        BTreeMap::from([(
            [CALL_OF_THE_HERD, VISCERA_SEER, BLOOD_ARTIST],
            BTreeSet::from([1])
        )])
    );
    assert_eq!(
        stats.compatible,
        Outcomes {
            unknown: 2,
            no: 1,
            yes: 2
        }
    );
    assert_eq!(stats.creature.unknown, 1);
    assert_eq!(stats.payment.total(), 4);
    assert_eq!(stats.death.unknown, 1);
    Ok(())
}
