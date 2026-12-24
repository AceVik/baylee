//! Largest observed gains and losses for one exchange. A tie keeps
//! every identity with its own unreduced physical sample counts.
use super::super::{BTreeMap, CardIndex, Contrast, ensure};
use super::{Changes, Delta, Effect, Ordering, Result};
use Ordering::{Equal, Greater, Less};
use std::collections::BTreeSet;

pub(super) mod comparison;

impl Delta {
    fn check(self) -> Result<()> {
        ensure!(self.possible > 0 && self.changed_hits <= self.possible);
        ensure!((self.direction == Equal) == (self.changed_hits == 0));
        Ok(())
    }

    fn compare_size(self, other: Self) -> Result<Ordering> {
        self.check()?;
        other.check()?;
        let (mut left_num, mut left_den) = (self.changed_hits, self.possible);
        let (mut right_num, mut right_den) = (other.changed_hits, other.possible);
        let mut reversed = false;
        // Compare continued fractions. Reciprocating two positive
        // remainders reverses their order and decreases both divisors.
        loop {
            let order = (left_num / left_den).cmp(&(right_num / right_den));
            let left_rem = left_num % left_den;
            let right_rem = right_num % right_den;
            if order != Equal || left_rem == 0 || right_rem == 0 {
                let result = order.then_with(|| left_rem.cmp(&right_rem));
                return Ok(if reversed { result.reverse() } else { result });
            }
            (left_num, left_den) = (left_den, left_rem);
            (right_num, right_den) = (right_den, right_rem);
            reversed = !reversed;
        }
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Window {
    gains: BTreeMap<CardIndex, Delta>,
    losses: BTreeMap<CardIndex, Delta>,
    unchanged: BTreeSet<CardIndex>,
}

impl Window {
    fn observe(&mut self, id: CardIndex, change: Delta) -> Result<()> {
        change.check()?;
        let largest = match change.direction {
            Greater => &mut self.gains,
            Less => &mut self.losses,
            Equal => {
                self.unchanged.insert(id);
                return Ok(());
            }
        };
        if let Some(&best) = largest.values().next() {
            match change.compare_size(best)? {
                Less => return Ok(()),
                Equal => {}
                Greater => largest.clear(),
            }
        }
        largest.insert(id, change);
        Ok(())
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Zone {
    earlier: Window,
    later: Window,
    // Both windows are absent together. Preserve why, including a
    // possible static observation that does not measure either window.
    missing: BTreeMap<CardIndex, Effect<()>>,
}

impl Zone {
    fn read(cards: &BTreeMap<CardIndex, Effect<Changes>>) -> Result<Self> {
        let mut zone = Self::default();
        for (&id, row) in cards {
            let missing = match row {
                Effect::Measured { draws, .. } => {
                    zone.earlier.observe(id, draws.earlier)?;
                    zone.later.observe(id, draws.later)?;
                    continue;
                }
                Effect::Outside => Effect::Outside,
                Effect::ZeroValue => Effect::ZeroValue,
                Effect::Unconfirmed => Effect::Unconfirmed,
                Effect::StaticOnly(order) => Effect::StaticOnly(*order),
            };
            zone.missing.insert(id, missing);
        }
        Ok(zone)
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Extrema {
    main: Zone,
    command: Zone,
}

impl Contrast<Changes> {
    fn extrema(&self) -> Result<Extrema> {
        Ok(Extrema {
            main: Zone::read(&self.main)?,
            command: Zone::read(&self.command)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::generated::index::{
        COUNTERSPELL, ESIOR_WARDWING_FAMILIAR as ESIOR, KARN_SILVER_GOLEM as KARN,
        KEDISS_EMBERCLAW_FAMILIAR as KEDISS, LIGHTNING_BOLT as BOLT, ORNITHOPTER,
        SWORDS_TO_PLOWSHARES as WHITE, VINDICATE, WASTES,
    };

    fn delta(direction: Ordering, changed_hits: u128, possible: u128) -> Delta {
        Delta {
            direction,
            changed_hits,
            possible,
        }
    }

    #[test]
    fn small_fractions_agree_with_safe_cross_products() -> Result<()> {
        for b in 1..=24_u128 {
            for d in 1..=24_u128 {
                for a in 0..=b {
                    for c in 0..=d {
                        let left = delta(a.cmp(&0), a, b);
                        let right = delta(0.cmp(&c), c, d);
                        assert_eq!(left.compare_size(right)?, (a * d).cmp(&(c * b)));
                    }
                }
            }
        }
        Ok(())
    }

    #[test]
    fn adjacent_fractions_differ_even_when_both_cross_products_overflow() -> Result<()> {
        let max = u128::MAX;
        let a = delta(Greater, max - 1, max);
        let b = delta(Less, max - 2, max - 1);
        assert_eq!(a.compare_size(b)?, Greater);
        assert_eq!(b.compare_size(a)?, Less);
        assert_eq!(
            delta(Less, 1, max).compare_size(delta(Greater, 1, max - 1))?,
            Less
        );
        assert_eq!(
            delta(Less, max / 3, max).compare_size(delta(Greater, 1, 3))?,
            Equal
        );
        for bad in [
            delta(Equal, 0, 0),
            delta(Less, 0, 1),
            delta(Equal, 1, 1),
            delta(Greater, 2, 1),
        ] {
            assert!(bad.compare_size(a).is_err());
            assert!(a.compare_size(bad).is_err());
        }
        Ok(())
    }

    #[test]
    fn ties_preserve_each_card_in_its_zone_and_window() -> Result<()> {
        let measured = |earlier, later| Effect::Measured {
            reserve: Equal,
            draws: Changes { earlier, later },
        };
        let flat = delta(Equal, 0, 11);
        let row = Contrast {
            main: BTreeMap::from([
                (WHITE, measured(delta(Greater, 1, 3), delta(Less, 4, 5))),
                (BOLT, measured(delta(Greater, 2, 6), flat)),
                (
                    COUNTERSPELL,
                    measured(delta(Greater, 2, 7), delta(Greater, 1, 9)),
                ),
                (VINDICATE, Effect::Unconfirmed),
                (KARN, Effect::StaticOnly(Some(Less))),
                (ORNITHOPTER, Effect::ZeroValue),
                (WASTES, Effect::Outside),
            ]),
            command: BTreeMap::from([
                (ESIOR, measured(delta(Less, 1, 2), delta(Greater, 1, 4))),
                (KEDISS, measured(delta(Less, 3, 6), delta(Less, 2, 3))),
            ]),
        };
        let result = row.extrema()?;
        assert_eq!(
            result.main.earlier.gains,
            BTreeMap::from([(WHITE, delta(Greater, 1, 3)), (BOLT, delta(Greater, 2, 6))])
        );
        assert!(result.main.earlier.losses.is_empty());
        assert!(result.main.earlier.unchanged.is_empty());
        assert_eq!(result.main.later.unchanged, BTreeSet::from([BOLT]));
        assert_eq!(
            result.main.later.gains,
            BTreeMap::from([(COUNTERSPELL, delta(Greater, 1, 9))])
        );
        assert_eq!(
            result.main.later.losses,
            BTreeMap::from([(WHITE, delta(Less, 4, 5))])
        );
        assert_eq!(result.command.earlier.losses.len(), 2);
        assert_eq!(
            result.command.later.gains,
            BTreeMap::from([(ESIOR, delta(Greater, 1, 4))])
        );
        assert_eq!(
            result.command.later.losses,
            BTreeMap::from([(KEDISS, delta(Less, 2, 3))])
        );
        assert_eq!(result.main.missing[&VINDICATE], Effect::Unconfirmed);
        assert_eq!(result.main.missing[&KARN], Effect::StaticOnly(Some(Less)));
        assert_eq!(result.main.missing.len(), 4);
        assert!(result.command.missing.is_empty());
        Ok(())
    }
}
