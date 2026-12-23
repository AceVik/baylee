//! Amounts known when a damage distribution is announced (CR 601.2d).

use super::Amount;

/// A divided total must be settled before paying costs, not re-evaluated
/// from the battlefield when the spell resolves.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum DivisionAmount {
    /// A printed number of damage.
    Fixed(u32),
    /// The announced X plus a fixed offset, saturating on overflow.
    XPlus(u32),
    /// Twice the announced X once X reaches this threshold, otherwise X.
    XDoubleFrom(u32),
    /// Damage equal to a count: "equal to its power", "X damage, where X is
    /// the number of lands you control". Counted as the targets are chosen,
    /// which no more of them may be than there is damage. Only an amount
    /// with an answer then may stand here
    /// ([`Amount::known_when_damage_is_divided`]).
    Counted(&'static Amount),
}

impl DivisionAmount {
    /// The total to distribute, with overflow saturated like other damage;
    /// `None` where only the game knows it ([`Self::Counted`]).
    #[must_use]
    pub const fn total(self, x: u32) -> Option<u32> {
        Some(match self {
            Self::Fixed(n) => n,
            Self::XPlus(offset) => x.saturating_add(offset),
            Self::XDoubleFrom(threshold) if x >= threshold => x.saturating_mul(2),
            Self::XDoubleFrom(_) => x,
            Self::Counted(_) => return None,
        })
    }
}

impl Amount {
    /// Whether this amount has an answer while a division is announced:
    /// what may bound the targets, and what is read off the source, as it
    /// last was if it is gone (CR 603.10a, 608.2h).
    #[must_use]
    pub const fn known_when_damage_is_divided(&self) -> bool {
        match self {
            Self::SourcePower | Self::SourceToughness | Self::GreatestPowerAmong(_) => true,
            // A division has no event amount of its own to read.
            Self::EventAmount => false,
            Self::Plus { base, .. } => base.known_when_damage_is_divided(),
            _ => self.known_when_targets_are_chosen(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Amount, DivisionAmount};
    use crate::{CounterKind, Filter};

    #[test]
    fn announced_total_matches_wide_arithmetic_at_every_boundary() {
        for threshold in [0, 1, 6, u32::MAX / 2, u32::MAX] {
            for x in [
                0,
                1,
                5,
                6,
                7,
                threshold.saturating_sub(1),
                threshold,
                threshold.saturating_add(1),
                u32::MAX / 2,
                u32::MAX / 2 + 1,
                u32::MAX,
            ] {
                let expected = u64::from(x) * if x >= threshold { 2 } else { 1 };
                assert_eq!(
                    DivisionAmount::XDoubleFrom(threshold).total(x),
                    Some(u32::try_from(expected).unwrap_or(u32::MAX))
                );
                assert_eq!(DivisionAmount::Fixed(4).total(x), Some(4));
                let sum = u64::from(x) + u64::from(threshold);
                assert_eq!(
                    DivisionAmount::XPlus(threshold).total(x),
                    Some(u32::try_from(sum).unwrap_or(u32::MAX))
                );
            }
        }
    }

    #[test]
    fn a_counted_total_needs_a_game_and_an_amount_known_in_time() {
        assert_eq!(DivisionAmount::Counted(&Amount::SourcePower).total(3), None);
        for (amount, known) in [
            (Amount::SourcePower, true),
            (Amount::GreatestPowerAmong(&Filter::YOUR_CREATURE), true),
            (Amount::CountersOnSource(CounterKind::Charge), true),
            (
                Amount::Plus {
                    base: &Amount::SourceToughness,
                    offset: 1,
                },
                true,
            ),
            (Amount::EventAmount, false),
            (Amount::TargetPower, false),
            (Amount::SacrificedPower, false),
        ] {
            assert_eq!(amount.known_when_damage_is_divided(), known, "{amount:?}");
        }
    }
}
