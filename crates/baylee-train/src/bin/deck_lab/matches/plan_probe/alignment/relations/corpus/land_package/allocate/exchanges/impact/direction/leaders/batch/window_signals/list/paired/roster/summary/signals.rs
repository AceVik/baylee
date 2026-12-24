//! A list may contribute to several directions, even on one axis.
//! Count the two unions directly from each list, never by adding columns.
use super::super::super::super::super::{Axis, Signals};
use super::{BTreeMap, Count, Registered};

#[derive(Default)]
pub(super) struct Zone {
    any: Count,
    earlier_later: Count,
    gain_then_loss: BTreeMap<Axis, Count>,
    loss_then_gain: BTreeMap<Axis, Count>,
}

impl Zone {
    pub(super) fn add(&mut self, row: &Registered, signals: &Signals) {
        let add = |count: &mut Count| count.add(row.family, row.places);
        if signals.any() {
            add(&mut self.any);
        }
        if signals.earlier_later() {
            add(&mut self.earlier_later);
        }
        for &axis in &signals.gain_then_loss {
            add(self.gain_then_loss.entry(axis).or_default());
        }
        for &axis in &signals.loss_then_gain {
            add(self.loss_then_gain.entry(axis).or_default());
        }
    }

    pub(super) fn totals(&self) -> [(u64, usize, usize); 8] {
        use Axis::{EarlierLater, ReserveEarlier, ReserveLater};
        let get = |map: &BTreeMap<Axis, Count>, axis| map.get(&axis).map_or_default(Count::totals);
        [
            self.any.totals(),
            self.earlier_later.totals(),
            get(&self.gain_then_loss, EarlierLater),
            get(&self.loss_then_gain, EarlierLater),
            get(&self.gain_then_loss, ReserveEarlier),
            get(&self.loss_then_gain, ReserveEarlier),
            get(&self.gain_then_loss, ReserveLater),
            get(&self.loss_then_gain, ReserveLater),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Bounds, List, Result, summarize, tests::choice};
    use super::*;
    use Axis::*;

    #[test]
    fn overlapping_directions_count_the_list_once_and_keep_zones_separate() -> Result<()> {
        let mut a = choice(6);
        let List::Choice { main, command, .. } = &mut a.methods.pips else {
            anyhow::bail!("missing choice")
        };
        main.gain_then_loss.extend([EarlierLater, ReserveEarlier]);
        main.loss_then_gain.extend([EarlierLater, ReserveLater]);
        command.loss_then_gain.insert(ReserveEarlier);
        let rows = BTreeMap::from([("a".into(), a), ("b".into(), choice(7))]);
        let s = summarize(&rows)?;
        let hit = (6, 1, 1);
        let zero = (0, 0, 0);
        assert_eq!(s.pips.combined.choices.totals(), (13, 2, 1));
        for g in [&s.pips.combined, &s.pips.partners] {
            assert_eq!(g.main.totals(), [hit, hit, hit, hit, hit, zero, zero, hit]);
            assert_eq!(
                g.command.totals(),
                [hit, zero, zero, zero, zero, hit, zero, zero]
            );
        }
        for g in [&s.pips.single, &s.even.combined, &s.frozen.combined] {
            assert_eq!(g.main.totals(), [zero; 8]);
            assert_eq!(g.command.totals(), [zero; 8]);
        }
        Ok(())
    }

    #[test]
    fn leader_signal_needs_only_one_observed_partner_and_families_can_overlap() -> Result<()> {
        let make = |places, leaders| {
            let mut row = choice(places);
            let proposal = || List::Choice {
                leaders,
                known_static: Bounds::new(1),
                both_windows: Bounds::new(1),
                main: Signals::default(),
                command: Signals {
                    gain_then_loss: [ReserveLater].into(),
                    loss_then_gain: [EarlierLater].into(),
                },
            };
            row.methods.even = proposal();
            row.methods.pips = proposal();
            row.methods.frozen = proposal();
            row
        };
        let rows = BTreeMap::from([("a".into(), make(5, 1)), ("b".into(), make(6, 2))]);
        let s = summarize(&rows)?;
        for method in [s.even, s.pips, s.frozen] {
            assert_eq!(method.partners.both_windows.some_swap.totals(), (0, 0, 0));
            for (g, n) in [
                (method.single, (5, 1, 1)),
                (method.partners, (6, 1, 1)),
                (method.combined, (11, 2, 1)),
            ] {
                let z = (0, 0, 0);
                assert_eq!(g.command.totals(), [n, n, z, n, z, z, n, z]);
            }
        }
        Ok(())
    }
}
