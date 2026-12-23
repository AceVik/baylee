//! Static features of the pilot's registered spells. Build once from its
//! own list, before any shuffle. A lookup needs only a visible card ID.

use super::{Designer, List, name};
use baylee_core::ids::CardIndex;
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Debug)]
pub(crate) struct Plan {
    deck_hash: String,
    spells: BTreeMap<CardIndex, [f32; 4]>,
}

impl Plan {
    pub(crate) fn build(d: &Designer<'_>, list: &List) -> Self {
        let mut ids = d.spells(list);
        // Include commanders and sum in canonical order, even when two
        // registrations enumerate the same cards in different orders.
        ids.sort_unstable();
        let roles = d.roles(&ids);
        let mut spells = BTreeMap::new();
        for copies in ids.chunk_by(|a, b| a == b) {
            let id = copies[0];
            // Designer::pair gives zero to every copy of the same ID.
            // Other spells contribute once per copy. A lone ID has zero links.
            let links = d.links(id, &ids);
            let others = u32::try_from(ids.len() - copies.len()).expect("bounded ranked list");
            let divisor = f64::from(others.max(1));
            let mut without = roles;
            without.add(d.cards[&id], -1);
            spells.insert(
                id,
                [
                    (links.learned / divisor) as f32,
                    (links.roles / divisor) as f32,
                    (links.mechanical / divisor) as f32,
                    (roles.packages() - without.packages()) as f32,
                ],
            );
        }
        Self {
            deck_hash: list.hash(),
            spells,
        }
    }

    /// Lands and names outside the pilot's list have no entry. A registered
    /// spell with no identified partners can have a valid all-zero vector.
    pub(crate) fn features(&self, id: CardIndex) -> Option<[f32; 4]> {
        self.spells.get(&id).copied()
    }

    pub(crate) fn report(&self) -> Value {
        let spells: Vec<_> = self
            .spells
            .iter()
            .map(|(&id, features)| {
                json!({"card_index":id.get(), "name":name(id), "features":features})
            })
            .collect();
        json!({
            "schema":"own_deck_plan_v1",
            "deck_hash":self.deck_hash,
            "axes":["mean_learned", "mean_role", "mean_mechanical", "package_loss_one_copy"],
            "spells":spells
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Checker, Format, Pool, synergy::Model, tests::test_facts};
    use baylee_cards::deckgen::profile::{ROLE_DEATH_PAYOFF, ROLE_SAC_OUTLET, ROLE_TOKENS};
    use baylee_core::generated::index::{BLOOD_ARTIST, FOREST, KRENKO_MOB_BOSS, VISCERA_SEER};
    use std::collections::BTreeSet;

    fn with_designer(test: impl FnOnce(&Designer<'_>)) {
        let facts = test_facts();
        let mut pool = Pool::from_cards(
            [BLOOD_ARTIST, VISCERA_SEER, KRENKO_MOB_BOSS, FOREST],
            &BTreeSet::new(),
        );
        // Isolate one sacrifice package independently of changes to the
        // card reader and the extra tags it might infer from those cards.
        for entry in &mut pool.entries {
            entry.profile.roles = match entry.card {
                BLOOD_ARTIST => ROLE_DEATH_PAYOFF,
                VISCERA_SEER => ROLE_SAC_OUTLET,
                KRENKO_MOB_BOSS => ROLE_TOKENS,
                _ => 0,
            };
        }
        test(&Designer {
            checker: &Checker::new(&facts),
            format: Format::Commander,
            now: &facts.fetched,
            model: &Model::default(),
            pool: &pool,
            cards: pool.entries.iter().map(|e| (e.card, &e.profile)).collect(),
        });
    }

    #[test]
    fn count_other_copies_but_remove_only_one_for_package_loss() {
        with_designer(|d| {
            let mut list = List {
                name: String::new(),
                main: vec![BLOOD_ARTIST, VISCERA_SEER, FOREST, BLOOD_ARTIST],
                leaders: vec![KRENKO_MOB_BOSS],
            };
            let plan = Plan::build(d, &list);
            assert!(plan.features(FOREST).is_none());
            let leader = plan.features(KRENKO_MOB_BOSS).unwrap();
            let expected = (2.0 * d.pair(KRENKO_MOB_BOSS, BLOOD_ARTIST).mechanical
                + d.pair(KRENKO_MOB_BOSS, VISCERA_SEER).mechanical)
                / 3.0;
            assert!((f64::from(leader[2]) - expected).abs() < 1e-6);
            assert!((leader[3] - 2.0).abs() < 1e-6);
            let artist = plan.features(BLOOD_ARTIST).unwrap();
            let expected = d
                .pair(BLOOD_ARTIST, VISCERA_SEER)
                .mechanical
                .midpoint(d.pair(BLOOD_ARTIST, KRENKO_MOB_BOSS).mechanical);
            assert!((f64::from(artist[2]) - expected).abs() < 1e-6);
            assert!(artist[3].abs() < 1e-6);
            list.main.reverse();
            assert_eq!(plan.report(), Plan::build(d, &list).report());
        });
    }

    #[test]
    fn no_other_spell_is_distinct_from_an_unknown_spell() {
        with_designer(|d| {
            let list = List {
                name: String::new(),
                main: vec![VISCERA_SEER, VISCERA_SEER, FOREST],
                leaders: vec![],
            };
            let plan = Plan::build(d, &list);
            let known = plan.features(VISCERA_SEER).unwrap();
            assert!(known.iter().all(|v| v.abs() < f32::EPSILON));
            assert!(plan.features(BLOOD_ARTIST).is_none());
        });
    }
}
