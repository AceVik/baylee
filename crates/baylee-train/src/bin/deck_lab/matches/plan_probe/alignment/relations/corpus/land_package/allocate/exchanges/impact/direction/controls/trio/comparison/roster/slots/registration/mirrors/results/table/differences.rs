//! One bin per sum of two seat differences, in half-points from -4 to +4.
//! These are proposal counts within one table, never extra table samples.
use super::{Result, ensure};

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Differences {
    pub(super) bins: [usize; 9],
    pub(super) cancelled: usize,
    pub(super) both_zero: usize,
}

impl Differences {
    pub(super) fn record(&mut self, seats: [i8; 2]) -> Result<()> {
        ensure!(seats.iter().all(|d| (-2..=2).contains(d)));
        let delta = seats[0] + seats[1];
        // The enclosing table bounds every count by its proposal count.
        self.bins[usize::try_from(delta + 4)?] += 1;
        if delta == 0 {
            if seats == [0, 0] {
                self.both_zero += 1;
            } else {
                self.cancelled += 1;
            }
        }
        Ok(())
    }

    pub(super) fn check(&self, proposals: usize, difference: i64) -> Result<()> {
        let mut left = proposals;
        let mut sum = 0i128;
        for (delta, count) in (-4i128..=4).zip(self.bins) {
            ensure!(count <= left);
            left -= count;
            sum += delta * i128::try_from(count)?;
        }
        ensure!(left == 0 && sum == i128::from(difference));
        ensure!(self.cancelled.checked_add(self.both_zero) == Some(self.bins[4]));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pair_of_signed_seat_differences_in_either_order() -> Result<()> {
        for swap in [false, true] {
            let mut hist = Differences::default();
            for a in -2..=2 {
                for b in -2..=2 {
                    hist.record(if swap { [b, a] } else { [a, b] })?;
                }
            }
            hist.check(25, 0)?;
            assert_eq!(hist.bins, [1, 2, 3, 4, 5, 4, 3, 2, 1]);
            assert_eq!((hist.cancelled, hist.both_zero), (4, 1));
            assert!(hist.record([3, -2]).is_err());
            assert!(hist.record([-2, -3]).is_err());
            hist.check(25, 0)?;
        }
        Ok(())
    }

    #[test]
    fn reject_changed_mass_weight_or_zero_categories() -> Result<()> {
        let mut hist = Differences::default();
        hist.record([-2, -2])?;
        hist.record([1, -1])?;
        hist.record([0, 0])?;
        hist.check(3, -4)?;
        assert!(hist.check(4, -4).is_err());
        hist.bins.swap(0, 8);
        assert!(hist.check(3, -4).is_err());
        hist.check(3, 4)?;
        hist.cancelled = 0;
        assert!(hist.check(3, 4).is_err());
        hist.cancelled = usize::MAX;
        assert!(hist.check(3, 4).is_err());
        hist.cancelled = 1;
        hist.bins[8] = usize::MAX;
        assert!(hist.check(3, 4).is_err());
        Ok(())
    }
}
