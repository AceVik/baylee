//! Two separate denominators for one list. Count proposed basic places
//! by observed cost channel. Count capacity changes by physical copies of
//! positive fixed spells in the same main, queried one spell at a time.
use super::{
    CardIndex, Comparison, Counts, Coverage, Main, Package, Places, Proposal, Result, Spells,
    compare, ensure,
};

mod families;

#[derive(Debug, PartialEq, Eq)]
struct Base {
    open: u32,
    covered: u32,
    unresolved: u32,
    free: u32,
    // Retained lands and cards without an eligible fixed printed cost.
    outside: u32,
}

impl Base {
    fn read(rest: &Counts, open: u32, before: &Spells) -> Result<Self> {
        let main = Main::read(rest)?;
        let mut out = Self {
            open,
            covered: 0,
            unresolved: 0,
            free: 0,
            outside: 0,
        };
        for (id, &copies) in rest {
            match before.get(id) {
                Some(Coverage::Reserve(_)) => out.covered += copies,
                Some(Coverage::Unknown) => out.unresolved += copies,
                Some(Coverage::NoCost) => out.free += copies,
                None => out.outside += copies,
            }
        }
        ensure!(open > 0 && main.basics == [0; 5]);
        ensure!(before.keys().all(|id| rest.contains_key(id)));
        ensure!(
            u64::from(out.positive() + out.free) == main.spells
                && u64::from(out.outside) == main.other
        );
        Ok(out)
    }

    fn positive(&self) -> u32 {
        self.covered + self.unresolved
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Outcome {
    places: Places,
    newly_covered: u32,
    still_unresolved: u32,
}

impl Outcome {
    fn read(rest: &Counts, before: &Spells, base: &Base, proposal: Proposal) -> Result<Self> {
        use Coverage::{NoCost, Reserve, Unknown};
        let Proposal {
            fill,
            places,
            after,
        } = proposal;
        ensure!(fill.iter().sum::<u32>() == base.open && before.keys().eq(after.keys()));
        let mut out = Self {
            places,
            newly_covered: 0,
            still_unresolved: 0,
        };
        ensure!(out.without_fixed() + out.places.fixed_main == base.open);
        for (id, old) in before {
            match (old, after[id]) {
                (Unknown, Reserve(_)) => out.newly_covered += rest[id],
                (Unknown, Unknown) => out.still_unresolved += rest[id],
                (NoCost, NoCost) | (Reserve(_), Reserve(_)) => {}
                _ => anyhow::bail!("inconsistent capacity transition"),
            }
        }
        ensure!(out.newly_covered + out.still_unresolved == base.unresolved);
        Ok(out)
    }

    fn without_fixed(&self) -> u32 {
        self.places.main_only + self.places.leaders_only + self.places.both + self.places.unobserved
    }

    /// Keep a missing denominator distinct from an observed zero.
    fn covered_after(&self, base: &Base) -> Option<(u32, u32)> {
        let n = base.positive();
        (n > 0).then_some((base.covered + self.newly_covered, n))
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Row {
    Excluded(Package),
    Forced {
        base: Base,
        only: Outcome,
    },
    Choice {
        base: Base,
        even: Outcome,
        pips: Outcome,
        frozen: Outcome,
    },
}

fn paired(rest: &Counts, open: u32, format: &str, leaders: &[CardIndex]) -> Result<Row> {
    Ok(match compare(rest, open, format, leaders)? {
        Comparison::Excluded(reason) => Row::Excluded(reason),
        Comparison::Forced { before, only } => {
            let base = Base::read(rest, open, &before)?;
            Row::Forced {
                only: Outcome::read(rest, &before, &base, only)?,
                base,
            }
        }
        Comparison::Choice {
            before,
            even,
            pips,
            frozen,
        } => {
            let base = Base::read(rest, open, &before)?;
            let evaluate = |item| Outcome::read(rest, &before, &base, item);
            let even = evaluate(even)?;
            let pips = evaluate(pips)?;
            let frozen = evaluate(frozen)?;
            ensure!(base.positive() > 0 && pips.without_fixed() == 0);
            Row::Choice {
                base,
                even,
                pips,
                frozen,
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::super::super::{Observation, observe};
    use super::*;
    use baylee_core::generated::index::{
        AZORIUS_CHARM, COUNTERSPELL, FIREBALL, KARN_SILVER_GOLEM, KENRITH_THE_RETURNED_KING,
        KRENKO_MOB_BOSS, LIGHTNING_BOLT, LINGERING_SOULS, ORNITHOPTER, SNOW_COVERED_MOUNTAIN,
        SOL_RING, THOUGHT_KNOT_SEER, TUNDRA, WASTES,
    };

    #[test]
    fn one_place_can_cover_multiple_separate_spells() -> Result<()> {
        let rest = Counts::from([
            (TUNDRA, 1),
            (AZORIUS_CHARM, 1),
            (COUNTERSPELL, 1),
            (WASTES, 56),
        ]);
        let Row::Choice {
            base,
            even,
            pips,
            frozen,
        } = paired(&rest, 1, "constructed", &[])?
        else {
            anyhow::bail!("no proposals")
        };
        assert_eq!(
            base,
            Base {
                open: 1,
                covered: 0,
                unresolved: 2,
                free: 0,
                outside: 57
            }
        );
        assert_eq!(even.covered_after(&base), Some((1, 2)));
        assert_eq!(even.still_unresolved, 1);
        for other in [pips, frozen] {
            assert_eq!(other.covered_after(&base), Some((2, 2)));
            assert_eq!(other.newly_covered, 2);
        }
        Ok(())
    }

    #[test]
    fn positive_copies_share_the_same_denominator_across_rules() -> Result<()> {
        let rest = Counts::from([
            (COUNTERSPELL, 1),
            (LIGHTNING_BOLT, 2),
            (WASTES, 12),
            (SNOW_COVERED_MOUNTAIN, 18),
            (ORNITHOPTER, 1),
            (THOUGHT_KNOT_SEER, 1),
            (SOL_RING, 1),
        ]);
        let Row::Choice {
            base,
            even,
            pips,
            frozen,
        } = paired(&rest, 24, "constructed", &[])?
        else {
            anyhow::bail!("no proposals")
        };
        assert_eq!(
            base,
            Base {
                open: 24,
                covered: 4,
                unresolved: 1,
                free: 1,
                outside: 30
            }
        );
        let Observation::Choice {
            places,
            even: a,
            pips: b,
            frozen: c,
            ..
        } = observe(&rest, 24, "constructed", &[])?
        else {
            anyhow::bail!("missing original observation")
        };
        assert_eq!(places, base.open);
        assert_eq!((a, b, c), (14, 0, 8));
        for (out, missing) in [(even, a), (pips, b), (frozen, c)] {
            assert_eq!(out.without_fixed(), missing);
            assert_eq!(out.places.unobserved, missing);
            assert_eq!(out.covered_after(&base), Some((5, 5)));
        }
        Ok(())
    }

    #[test]
    fn distinguish_zero_coverage_from_absent_denominator() -> Result<()> {
        let leaders = [KRENKO_MOB_BOSS];
        let Row::Forced { base, only } =
            paired(&Counts::from([(FIREBALL, 1)]), 98, "commander", &leaders)?
        else {
            anyhow::bail!("no forced allocation")
        };
        assert_eq!(only.covered_after(&base), None);
        assert_eq!(only.places.both, 98);
        assert_eq!(base.outside, 1);
        let rest = Counts::from([(COUNTERSPELL, 1), (WASTES, 58)]);
        let Row::Choice { base, even, .. } = paired(&rest, 1, "constructed", &[])? else {
            anyhow::bail!("no proposals")
        };
        assert_eq!(even.covered_after(&base), Some((0, 1)));
        assert_eq!(
            paired(&Counts::new(), 99, "commander", &[KARN_SILVER_GOLEM])?,
            Row::Excluded(Package::NoEligibleBasic)
        );
        Ok(())
    }

    #[test]
    fn leader_and_optional_symbols_partition_the_unmatched_places() -> Result<()> {
        let rest = Counts::from([(LINGERING_SOULS, 1), (FIREBALL, 1)]);
        let Row::Choice { base, even, .. } =
            paired(&rest, 97, "commander", &[KENRITH_THE_RETURNED_KING])?
        else {
            anyhow::bail!("no commander menu")
        };
        assert_eq!(
            even.places,
            Places {
                fixed_main: 20,
                main_only: 0,
                leaders_only: 39,
                both: 38,
                unobserved: 0
            }
        );
        assert_eq!(even.without_fixed(), 77);
        assert_eq!(even.covered_after(&base), Some((1, 1)));
        Ok(())
    }
}
