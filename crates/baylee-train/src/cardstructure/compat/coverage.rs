//! Which public rules use the operators a model has no weights for?
use super::{Compared, owner};
use crate::cardstructure::labels::tags_under;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

mod split;
#[cfg(test)]
mod split_tests;

#[derive(Default)]
struct Reach {
    roots: usize,
    owners: BTreeSet<String>,
}

#[derive(Debug, Default, PartialEq, Eq, Serialize)]
struct Counts {
    roots: usize,
    cards: usize,
    tokens: usize,
    reserved: usize,
}

impl Reach {
    fn add(&mut self, key: &str) {
        self.roots += 1;
        self.owners.insert(owner(key));
    }

    fn counts(self) -> Counts {
        let mut counts = Counts {
            roots: self.roots,
            ..Counts::default()
        };
        for key in self.owners {
            if key.starts_with("card/") {
                counts.cards += 1;
            } else if key.starts_with("token/") {
                counts.tokens += 1;
            } else {
                counts.reserved += 1;
            }
        }
        counts
    }
}

#[derive(Serialize)]
struct Coverage<'a> {
    any_new_tag: Counts,
    by_tag: BTreeMap<&'a str, Counts>,
}

impl Compared {
    /// Count current roots and distinct owners that use each new tag or any
    /// of them. Includes unused tags. This measures the catalog, not games.
    #[must_use]
    pub fn operator_coverage(&self) -> impl Serialize + '_ {
        self.coverage(
            self.compiled
                .roots
                .iter()
                .map(|(key, &id)| (key.as_str(), id)),
        )
    }

    fn coverage<'k>(&self, roots: impl IntoIterator<Item = (&'k str, u32)>) -> Coverage<'_> {
        let mut new: BTreeMap<_, _> = self
            .report
            .new_tags
            .iter()
            .map(|name| (name.as_str(), Reach::default()))
            .collect();
        let mut any = Reach::default();
        if !new.is_empty() {
            for (key, root) in roots {
                let mut hit = false;
                for tag in tags_under(&self.compiled, root) {
                    if let Some(reach) = new.get_mut(tag) {
                        reach.add(key);
                        hit = true;
                    }
                }
                if hit {
                    any.add(key);
                }
            }
        }
        Coverage {
            any_new_tag: any.counts(),
            by_tag: new
                .into_iter()
                .map(|(tag, reach)| (tag, reach.counts()))
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cardstructure::{Forest, compat::superset};

    #[test]
    fn count_shared_tags_once_per_root_and_owner() {
        let mut model = Forest::new();
        model.node("known", &[], vec![]);
        let mut compiled = Forest::new();
        let leaf = compiled.node("leaf", &[], vec![]);
        let pair = compiled.node("pair", &[], vec![leaf, leaf]);
        let parent = compiled.node("known", &[], vec![pair, leaf]);
        compiled.node("unreachable", &[], vec![]);
        for (key, id) in [
            ("c/1/0", parent),
            ("a/1/0/0", pair),
            ("c/2/0", leaf),
            ("ta/1/0", pair),
            ("t/1", pair),
            ("q/1", leaf),
            ("c/3/0", 0),
        ] {
            compiled.roots.insert(key.into(), id);
        }
        let report = superset(&model, &compiled);
        let compared = Compared {
            model,
            compiled,
            report,
        };
        let coverage = compared.coverage(
            compared
                .compiled
                .roots
                .iter()
                .map(|(key, &id)| (key.as_str(), id)),
        );
        assert_eq!(
            coverage.any_new_tag,
            Counts {
                roots: 6,
                cards: 2,
                tokens: 1,
                reserved: 1
            }
        );
        assert_eq!(coverage.by_tag["leaf"], coverage.any_new_tag);
        assert_eq!(
            coverage.by_tag["pair"],
            Counts {
                roots: 4,
                cards: 1,
                tokens: 1,
                reserved: 0
            }
        );
        assert_eq!(coverage.by_tag["unreachable"], Counts::default());
        assert_eq!(coverage.by_tag.len(), 3);
    }
}
