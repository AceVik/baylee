//! "Any number of target creature cards with total power 10 or less": a limit
//! on what the chosen targets add up to.
//!
//! The limit is on the group and not on a target, so no [`TargetSpec`] can say
//! it. It is read as the targets are announced (CR 601.2c, by CR 602.2b for an
//! activation and CR 603.3d for a trigger) and once more as the spell or
//! ability resolves: a group that has come to more than the limit is illegal as
//! a whole (the rulings on Nethroi, Apex of Death).
//!
//! [`TargetSpec`]: super::TargetSpec

use super::{Amount, TargetConstraint, TargetReq};

/// What a limit on a group of targets adds up.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum TargetMeasure {
    /// Each target's mana value (CR 202.3).
    ManaValue,
    /// Each target's power. One below zero counts below zero (CR 107.1b).
    Power,
}

impl TargetReq {
    /// This requirement, with the targets' mana values or powers adding up to
    /// `most` or less.
    ///
    /// # Panics
    ///
    /// When a target is required, since the group could then be impossible to
    /// complete and no card prints that, or when `most` has no answer while
    /// targets are being chosen. A card's requirement is a constant, so both
    /// are compile errors.
    #[must_use]
    pub const fn with_total_at_most(self, of: TargetMeasure, most: &'static Amount) -> Self {
        self.with_constraint(TargetConstraint::TotalAtMost { of, most })
    }

    pub(super) const fn check_total(self, constraint: TargetConstraint) {
        let TargetConstraint::TotalAtMost { most, .. } = constraint else {
            return;
        };
        assert!(
            self.min == 0 && !self.distinct_mana_values,
            "a limited total is printed on \"up to\" and \"any number of\" targets"
        );
        assert!(
            matches!(most, Amount::Fixed(_) | Amount::X | Amount::EventAmount),
            "a limit has to be known when the targets are chosen (CR 601.2c)"
        );
    }

    /// What the targets of this requirement may add up to, if that is limited.
    #[must_use]
    pub const fn total_at_most(self) -> Option<(TargetMeasure, &'static Amount)> {
        match self.constraint() {
            Some(TargetConstraint::TotalAtMost { of, most }) => Some((of, most)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Filter, TargetSpec};

    const WHAT: TargetSpec = TargetSpec::Object(&Filter::CREATURE);

    #[test]
    fn a_limit_stands_beside_the_count() {
        let req = TargetReq::up_to(WHAT, 3)
            .with_total_at_most(TargetMeasure::ManaValue, &Amount::Fixed(3));
        assert_eq!(req.bounds(0), (0, 3));
        assert_eq!(
            req.total_at_most(),
            Some((TargetMeasure::ManaValue, &Amount::Fixed(3)))
        );
        assert_eq!(TargetReq::up_to(WHAT, 3).total_at_most(), None);
    }

    #[test]
    fn a_required_target_or_an_unknown_limit_is_refused() {
        let required = std::panic::catch_unwind(|| {
            TargetReq::one(WHAT).with_total_at_most(TargetMeasure::Power, &Amount::Fixed(3))
        });
        assert!(required.is_err());
        let later = std::panic::catch_unwind(|| {
            TargetReq::up_to(WHAT, 3).with_total_at_most(TargetMeasure::Power, &Amount::TargetPower)
        });
        assert!(later.is_err());
    }
}
