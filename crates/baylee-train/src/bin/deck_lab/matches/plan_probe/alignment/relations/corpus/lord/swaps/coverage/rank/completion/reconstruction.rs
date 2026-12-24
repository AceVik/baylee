//! Candidate provenance for masked-slot reconstruction. This module never
//! feeds the answer, donor frequencies, card IDs or order into a model.
use super::{
    BTreeMap, BTreeSet, CardIndex, Pool, Result, TrainingMain, Zones, ensure, partition::Partition,
    printed,
};

mod baseline;
mod context;
mod coverage;
mod pips;
mod sacrifice;
mod tests;

struct Donors(Pool);

#[derive(Debug, PartialEq, Eq)]
enum Trial {
    Ineligible,
    MissingTarget,
    NoAlternative,
    Ready {
        // For coverage and the frequency baseline only. Uniformly count
        // independent families for every option, including the answer.
        options: BTreeMap<CardIndex, usize>,
        target: CardIndex,
    },
}

impl Donors {
    fn new(split: &Partition) -> Result<Self> {
        let learn: BTreeSet<_> = split.learn.iter().map(|(deck, _)| deck.family).collect();
        ensure!(
            split
                .diagnose
                .iter()
                .all(|(deck, _)| !learn.contains(&deck.family)),
            "family appears on both sides"
        );
        let mut pool = Pool::default();
        for (deck, _) in &split.learn {
            pool.insert(deck);
        }
        Ok(Self(pool))
    }

    fn trial(&self, deck: &TrainingMain, zones: &Zones, observed: CardIndex) -> Result<Trial> {
        if deck.main.get(&observed) != Some(&1) || zones.outside_main.contains(&observed) {
            return Ok(Trial::Ineligible);
        }
        let Some((mana, colors, _)) = printed::key(observed) else {
            return Ok(Trial::Ineligible);
        };
        let mut occupied = zones.occupied.clone();
        ensure!(occupied.remove(&observed), "missing original slot");
        let options = self.options(&deck.format, mana, colors, deck.family, &occupied);
        if !options.contains_key(&observed) {
            return Ok(Trial::MissingTarget);
        }
        if options.len() == 1 {
            return Ok(Trial::NoAlternative);
        }
        Ok(Trial::Ready {
            options,
            target: observed,
        })
    }

    // Only the residual set and matching criteria are visible here.
    // In particular, never inject a name just because it is the answer.
    fn options(
        &self,
        format: &str,
        mana: u32,
        colors: u8,
        family: u64,
        occupied: &BTreeSet<CardIndex>,
    ) -> BTreeMap<CardIndex, usize> {
        let mut options = BTreeMap::new();
        if let Some(group) = self.0.groups.get(&(format.to_owned(), mana, colors)) {
            for (&(_, id), families) in group {
                let independent = families.len() - usize::from(families.contains(&family));
                if independent != 0 && !occupied.contains(&id) {
                    options.insert(id, independent);
                }
            }
        }
        options
    }
}
