//! One list, one opponent and identical starting conditions. Reusing an
//! identical main can save an evaluation, never a comparison or a role.
use super::super::Overlap;
use super::{Comparison, Links, Result, Roster, ensure};

mod summary;
pub(super) use summary::{highlander_choices, synthetic_learning};

#[derive(Debug, Default, PartialEq, Eq)]
struct Keys<T = usize> {
    even_only: T,
    frozen_only: T,
    same_baseline: T,
    different_baselines: T,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Uses {
    baseline: usize,
    gain: usize,
    control: usize,
}

impl Uses {
    fn slots(self) -> usize {
        self.baseline + self.gain + self.control
    }

    fn roles(self) -> [bool; 3] {
        [self.baseline > 0, self.gain > 0, self.control > 0]
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Method {
    pairs: usize,
    slots: usize,
    distinct: usize,
    repeated_same_role: usize,
    // Positions refer to the unchanged, list-local roster.
    by_main: Vec<Uses>,
}

fn method(links: &Links, size: usize) -> Result<Method> {
    let pairs = links.len();
    let mut by_main = vec![Uses::default(); size];
    for refs in links.values() {
        // Roster::check has already resolved all three references.
        by_main[refs.baseline].baseline += 1;
        by_main[refs.gain].gain += 1;
        by_main[refs.control].control += 1;
    }
    ensure!(by_main.iter().map(|u| u.baseline).sum::<usize>() == pairs);
    ensure!(by_main.iter().map(|u| u.gain).sum::<usize>() == pairs);
    ensure!(by_main.iter().map(|u| u.control).sum::<usize>() == pairs);
    let slots = by_main.iter().map(|u| u.slots()).sum::<usize>();
    ensure!(slots == 3 * pairs);
    Ok(Method {
        pairs,
        slots,
        distinct: by_main.iter().filter(|u| u.slots() > 0).count(),
        repeated_same_role: by_main
            .iter()
            .filter(|u| u.baseline > 1 || u.gain > 1 || u.control > 1)
            .count(),
        by_main,
    })
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Mains<T = usize> {
    even_only: T,
    frozen_only: T,
    shared_same_role: T,
    shared_changed_role: T,
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Usage {
    keys: Keys,
    even: Method,
    frozen: Method,
    mains: Mains,
    distinct: usize,
    saved: usize,
}

fn usage(roster: &Roster<'_>, source: &Comparison) -> Result<Usage> {
    roster.check(roster.list, source)?;
    let distinct = roster.decks.len();
    let even = method(&roster.even, distinct)?;
    let frozen = method(&roster.frozen, distinct)?;
    let mut keys = Keys::default();
    for status in source.overlap.values() {
        match status {
            Overlap::EvenOnly => keys.even_only += 1,
            Overlap::FrozenOnly => keys.frozen_only += 1,
            Overlap::SameBaseline => keys.same_baseline += 1,
            Overlap::DifferentBaselines => keys.different_baselines += 1,
        }
    }
    let common = keys.same_baseline + keys.different_baselines;
    ensure!(keys.even_only + keys.frozen_only + common == source.overlap.len());
    ensure!(keys.even_only + common == even.pairs && keys.frozen_only + common == frozen.pairs);

    let mut mains = Mains::default();
    let mut saved = 0;
    for (a, b) in even.by_main.iter().zip(&frozen.by_main) {
        // Compare role presence, not multiplicity. A deck can be used
        // repeatedly within one rule and change roles across rules.
        match (a.slots(), b.slots()) {
            (0, 0) => anyhow::bail!("unused main"),
            (_, 0) => mains.even_only += 1,
            (0, _) => mains.frozen_only += 1,
            _ if a.roles() == b.roles() => mains.shared_same_role += 1,
            _ => mains.shared_changed_role += 1,
        }
        saved += a.slots() + b.slots() - 1;
    }
    let shared = mains.shared_same_role + mains.shared_changed_role;
    ensure!(mains.even_only + shared == even.distinct);
    ensure!(mains.frozen_only + shared == frozen.distinct);
    ensure!(mains.even_only + mains.frozen_only + shared == distinct);
    ensure!(distinct + saved == 3 * (even.pairs + frozen.pairs));
    Ok(Usage {
        keys,
        even,
        frozen,
        mains,
        distinct,
        saved,
    })
}

#[cfg(test)]
mod tests {
    use super::super::tests::{fixture, rest};
    use super::*;
    use baylee_core::generated::index::{FOREST, ISLAND, MOUNTAIN, PLAINS, SWAMP};

    #[test]
    fn same_decks_do_not_multiply_when_controls_repeat() -> Result<()> {
        let rest = rest(5);
        let (list, source) = fixture(&rest, 5)?;
        let roster = Roster::build(list, &source)?;
        let u = usage(&roster, &source)?;
        assert_eq!(
            u.keys,
            Keys {
                same_baseline: 12,
                ..Keys::default()
            }
        );
        assert_eq!(u.even, u.frozen);
        assert_eq!(
            (u.even.pairs, u.even.slots, u.even.repeated_same_role),
            (12, 36, 13)
        );
        assert_eq!(
            u.mains,
            Mains {
                shared_same_role: 13,
                ..Mains::default()
            }
        );
        assert_eq!((u.distinct, u.saved), (13, 59));
        let r = roster.even[&(ISLAND, PLAINS, FOREST)];
        assert_eq!(u.even.by_main[r.baseline].baseline, 12);
        assert_eq!(u.even.by_main[r.gain].gain, 2);
        assert_eq!(u.even.by_main[r.control].control, 2);
        Ok(())
    }

    #[test]
    fn different_baselines_share_two_mains_in_different_roles() -> Result<()> {
        let rest = rest(3);
        let (list, source) = fixture(&rest, 3)?;
        let roster = Roster::build(list, &source)?;
        let u = usage(&roster, &source)?;
        assert_eq!(
            u.keys,
            Keys {
                even_only: 4,
                different_baselines: 4,
                ..Keys::default()
            }
        );
        assert_eq!((u.even.pairs, u.even.slots, u.even.distinct), (8, 24, 9));
        assert_eq!(
            (u.frozen.pairs, u.frozen.slots, u.frozen.distinct),
            (4, 12, 5)
        );
        assert_eq!(
            u.mains,
            Mains {
                even_only: 7,
                frozen_only: 3,
                shared_same_role: 0,
                shared_changed_role: 2
            }
        );
        assert_eq!((u.distinct, u.saved), (12, 24));
        let id = roster.even[&(ISLAND, MOUNTAIN, SWAMP)].gain;
        assert_eq!(u.even.by_main[id].gain, 2);
        assert_eq!(u.frozen.by_main[id].control, 2);
        Ok(())
    }

    #[test]
    fn empty_is_valid_but_unreferenced_or_invalid_decks_are_not() -> Result<()> {
        let empty = rest(0);
        let (list, source) = fixture(&empty, 0)?;
        let mut roster = Roster::build(list, &source)?;
        assert_eq!(usage(&roster, &source)?, Usage::default());
        roster.decks.push(empty.clone());
        assert!(usage(&roster, &source).is_err());
        let rest = rest(3);
        let (list, source) = fixture(&rest, 3)?;
        let mut roster = Roster::build(list, &source)?;
        roster.frozen.values_mut().next().unwrap().gain = usize::MAX;
        assert!(usage(&roster, &source).is_err());
        Ok(())
    }
}
