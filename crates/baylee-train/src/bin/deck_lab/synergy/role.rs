//! Learn affinities between roles across distinct spells, including the
//! commander. One deck contributes one unit of mass, shared equally among
//! ordered pairs of tagged spells, then among their role combinations.
//! Unseen cards can use these statistics through their compiled profiles.

use super::List;
use anyhow::{Context as _, Result};
use baylee_cards::deckgen::CardProfile;
use serde_json::{Value, json};

const N: usize = 24;
const MASK: u32 = (1 << N) - 1;
const PRIOR: f64 = 4.0;

fn bits(mut mask: u32) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        if mask == 0 {
            return None;
        }
        let bit = mask.trailing_zeros();
        mask &= mask - 1;
        Some(bit as usize)
    })
}

#[derive(Default)]
pub(super) struct Counts {
    joint: [[f64; N]; N],
    decks: u32,
    tagged: u64,
}

impl Counts {
    pub(super) fn learn(&mut self, list: &List) -> Result<()> {
        let mut masks = Vec::new();
        for &id in list.keys() {
            let def = baylee_cards::by_index(id).context("missing deck card in registry")?;
            let profile = CardProfile::from_def(def);
            let mask = profile.roles & MASK;
            if !profile.land && mask != 0 {
                masks.push(mask);
            }
        }
        self.observe(&masks);
        Ok(())
    }

    fn observe(&mut self, masks: &[u32]) {
        if masks.len() < 2 {
            return;
        }
        self.decks += 1;
        self.tagged += masks.len() as u64;
        // The list is keyed by a u32 CardIndex and therefore deck-sized.
        let n = f64::from(masks.len() as u32);
        let pair = 1.0 / (n * (n - 1.0));
        for (i, &left) in masks.iter().enumerate() {
            for &right in &masks[..i] {
                let mass = pair / f64::from(left.count_ones() * right.count_ones());
                for a in bits(left) {
                    for b in bits(right) {
                        self.joint[a][b] += mass;
                        self.joint[b][a] += mass;
                    }
                }
            }
        }
    }

    pub(super) fn table(&self) -> Table {
        let marginal = self.joint.map(|row| row.iter().sum::<f64>());
        let decks = f64::from(self.decks.max(1));
        Table(std::array::from_fn(|a| {
            std::array::from_fn(|b| {
                let expected = marginal[a] * marginal[b] / decks;
                let seen = self.joint[a][b];
                (seen - expected) / (seen + expected + PRIOR)
            })
        }))
    }

    pub(super) fn report(&self) -> Value {
        json!({
            "method": "distinct_spell_role_lift_v1", "prior_decks": PRIOR,
            "train_decks_with_pairs": self.decks, "tagged_spell_entries": self.tagged,
            "observed_roles": self.joint.iter().filter(|row| row.iter().any(|&v| v > 0.0)).count()
        })
    }
}

#[derive(Default)]
pub(super) struct Table([[f64; N]; N]);

impl Table {
    pub(super) fn score(&self, left: u32, right: u32) -> f64 {
        let (left, right) = (left & MASK, right & MASK);
        if left == 0 || right == 0 {
            return 0.0;
        }
        let mut sum = 0.0;
        for a in bits(left) {
            for b in bits(right) {
                sum += self.0[a][b];
            }
        }
        sum / f64::from(left.count_ones() * right.count_ones())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_self_links_and_split_mass_for_multiple_roles() {
        let mut counts = Counts::default();
        counts.observe(&[3]);
        counts.observe(&[3, 4]);
        assert_eq!(counts.decks, 1);
        assert!(counts.joint[0][1].abs() < 1e-12);
        assert!((counts.joint[0][2] - 0.25).abs() < 1e-12);
        assert!((counts.joint.iter().flatten().sum::<f64>() - 1.0).abs() < 1e-12);
    }

    #[test]
    fn related_spells_score_above_unrelated_and_roleless_are_neutral() {
        let mut counts = Counts::default();
        counts.observe(&[1, 2]);
        counts.observe(&[4, 8]);
        let table = counts.table();
        assert!(table.score(1, 2) > 0.0 && table.score(1, 2) < 1.0);
        assert!(table.score(1, 4) < 0.0);
        assert!((table.score(1, 2) - table.score(2, 1)).abs() < 1e-12);
        assert!(table.score(0, 1).abs() < 1e-12);
        assert!(table.score(1, 1 << 31).abs() < 1e-12);
    }
}
