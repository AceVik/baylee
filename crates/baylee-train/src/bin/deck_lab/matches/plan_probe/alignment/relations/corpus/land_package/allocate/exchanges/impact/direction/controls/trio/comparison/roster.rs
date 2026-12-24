//! A catalog belongs to one stripped list. Only complete mains are
//! interned. Every method, key and role keeps its own reference.
use super::super::check_shape;
use super::{
    BASICS, BTreeMap, CardIndex, Comparison, Counts, Key, Pairs, Result, ensure, strip_basics,
};
use std::collections::BTreeSet;

mod slots;
mod usage;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct List<'a> {
    rest: &'a Counts,
    places: u32,
    format: &'a str,
    leaders: &'a [CardIndex],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Roles {
    baseline: usize,
    gain: usize,
    control: usize,
}

type Links = BTreeMap<Key, Roles>;

#[derive(Debug, PartialEq, Eq)]
struct Roster<'a> {
    list: List<'a>,
    decks: Vec<Counts>,
    even: Links,
    frozen: Links,
}

fn links(decks: &[Counts], pairs: &Pairs) -> Result<Links> {
    let id = |deck| {
        decks
            .binary_search(deck)
            .map_err(|_| anyhow::anyhow!("unknown main"))
    };
    let mut out = Links::new();
    for (&key, row) in pairs {
        let roles = Roles {
            baseline: id(&row.baseline)?,
            gain: id(&row.gain)?,
            control: id(&row.control)?,
        };
        ensure!(out.insert(key, roles).is_none());
    }
    Ok(out)
}

impl<'a> Roster<'a> {
    fn build(list: List<'a>, source: &Comparison) -> Result<Self> {
        let decks: Vec<_> = source
            .even
            .values()
            .chain(source.frozen.values())
            .flat_map(|row| [&row.baseline, &row.gain, &row.control])
            .collect::<BTreeSet<_>>()
            .into_iter()
            .cloned()
            .collect();
        let out = Self {
            list,
            even: links(&decks, &source.even)?,
            frozen: links(&decks, &source.frozen)?,
            decks,
        };
        out.check(list, source)?;
        Ok(out)
    }

    fn check(&self, list: List<'_>, source: &Comparison) -> Result<()> {
        source.check()?;
        ensure!(self.list == list);
        ensure!(
            self.decks.windows(2).all(|p| p[0] < p[1]),
            "repeated or unordered main"
        );
        for deck in &self.decks {
            let (rest, places) = strip_basics(deck)?;
            ensure!(&rest == list.rest && places == list.places);
            let fill = BASICS.map(|id| deck.get(&id).copied().unwrap_or_default());
            check_shape(&rest, places, list.format, list.leaders, fill)?;
        }
        let mut used = BTreeSet::new();
        for (refs, pairs) in [(&self.even, &source.even), (&self.frozen, &source.frozen)] {
            ensure!(refs.keys().eq(pairs.keys()), "wrong per-rule keys");
            for (&key, roles) in refs {
                let expected = &pairs[&key];
                ensure!(
                    key == (
                        expected.donor,
                        expected.gain_target,
                        expected.control_target
                    )
                );
                let Roles {
                    baseline,
                    gain,
                    control,
                } = *roles;
                ensure!(baseline != gain && baseline != control && gain != control);
                for (id, deck) in [
                    (baseline, &expected.baseline),
                    (gain, &expected.gain),
                    (control, &expected.control),
                ] {
                    ensure!(
                        self.decks.get(id) == Some(deck),
                        "role does not reconstruct its main"
                    );
                    used.insert(id);
                }
            }
        }
        ensure!(used.len() == self.decks.len(), "unreferenced main");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::compare;
    use super::*;
    use baylee_core::generated::index::{
        FOREST, ISLAND, LIGHTNING_BOLT, MOUNTAIN, PLAINS, SWAMP, SWORDS_TO_PLOWSHARES, WASTES,
    };

    pub(super) fn rest(places: u32) -> Counts {
        Counts::from([
            (LIGHTNING_BOLT, 1),
            (SWORDS_TO_PLOWSHARES, 1),
            (WASTES, 58 - places),
        ])
    }

    pub(super) fn fixture(rest: &Counts, places: u32) -> Result<(List<'_>, Comparison)> {
        let list = List {
            rest,
            places,
            format: "constructed",
            leaders: &[],
        };
        Ok((list, compare(rest, places, list.format, list.leaders)?))
    }

    #[test]
    fn identical_proposals_preserve_each_role_and_each_rule() -> Result<()> {
        let rest = rest(5);
        let (list, source) = fixture(&rest, 5)?;
        let out = Roster::build(list, &source)?;
        assert_eq!(out, Roster::build(list, &source)?);
        assert_eq!(out.even.len(), 12);
        assert_eq!(out.even, out.frozen);
        // One proposal, six gains and six controls, shared by both methods.
        assert_eq!(out.decks.len(), 13);
        let a = out.even[&(ISLAND, PLAINS, FOREST)];
        let b = out.even[&(ISLAND, MOUNTAIN, FOREST)];
        assert_eq!(a.baseline, b.baseline);
        assert_eq!(a.control, b.control);
        assert_ne!(a.gain, b.gain);
        Ok(())
    }

    #[test]
    fn different_proposals_reuse_complete_mains_across_roles() -> Result<()> {
        let rest = rest(3);
        let (list, source) = fixture(&rest, 3)?;
        let out = Roster::build(list, &source)?;
        assert_eq!((out.even.len(), out.frozen.len()), (8, 4));
        let key = (ISLAND, MOUNTAIN, SWAMP);
        let (even, frozen) = (out.even[&key], out.frozen[&key]);
        assert_ne!(even.baseline, frozen.baseline);
        assert_eq!(frozen.baseline, out.even[&(SWAMP, MOUNTAIN, FOREST)].gain);
        assert_eq!(even.gain, frozen.control);
        Ok(())
    }

    #[test]
    fn no_pairs_require_an_empty_catalog() -> Result<()> {
        let rest = rest(0);
        let (list, source) = fixture(&rest, 0)?;
        let mut out = Roster::build(list, &source)?;
        assert!(out.decks.is_empty() && out.even.is_empty() && out.frozen.is_empty());
        out.decks.push(rest.clone());
        assert!(out.check(list, &source).is_err());
        Ok(())
    }

    #[test]
    fn invalid_links_duplicate_mains_and_changed_input_fail() -> Result<()> {
        let rest = rest(5);
        let (list, source) = fixture(&rest, 5)?;
        let mut out = Roster::build(list, &source)?;
        let key = (ISLAND, PLAINS, FOREST);
        let roles = out.even.remove(&key).unwrap();
        assert!(out.check(list, &source).is_err());
        for bad in [
            Roles {
                gain: roles.control,
                control: roles.gain,
                ..roles
            },
            Roles {
                gain: roles.baseline,
                ..roles
            },
            Roles {
                baseline: usize::MAX,
                ..roles
            },
        ] {
            out.even.insert(key, bad);
            assert!(out.check(list, &source).is_err());
        }
        out.even.insert(key, roles);
        out.check(list, &source)?;
        assert!(
            out.check(
                List {
                    format: "highlander",
                    ..list
                },
                &source
            )
            .is_err()
        );
        out.decks.push(out.decks.last().unwrap().clone());
        assert!(out.check(list, &source).is_err());
        Ok(())
    }
}
