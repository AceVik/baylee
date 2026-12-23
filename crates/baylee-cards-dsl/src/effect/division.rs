//! Amounts known when a damage distribution is announced (CR 601.2d).

use super::{Amount, Effect};
use crate::Filter;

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

/// Whom something is distributed among where nobody is targeted
/// ([`Effect::DistributeCounters`]).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum Recipients {
    /// "Among creatures you control": somebody, if there is anybody.
    Of(&'static Filter),
    /// "Among any number of creatures you control": perhaps nobody, and then
    /// there are no counters either (CR 107.1c).
    AnyNumberOf(&'static Filter),
    /// "Among it and any number of commanders": this permanent beside them
    /// while it is on the battlefield. Of those the player chooses each gets
    /// at least one (CR 608.2d), and this one all that is left.
    ThisAndAnyNumberOf(&'static Filter),
}

impl Recipients {
    /// Which permanents they are, this one aside.
    #[must_use]
    pub const fn filter(&self) -> &'static Filter {
        match self {
            Self::Of(filter) | Self::AnyNumberOf(filter) | Self::ThisAndAnyNumberOf(filter) => {
                filter
            }
        }
    }
}

// Lane "targets", December 2026.
impl Effect {
    /// Whether this is a division, whose shares are announced with its
    /// targets (CR 601.2d).
    #[must_use]
    pub const fn divides(&self) -> bool {
        matches!(
            self,
            Self::DealDamageDivided { .. }
                | Self::PutCountersDivided { .. }
                | Self::PreventDamageDivided { .. }
        )
    }

    /// The instructions this one carries whose targets and shares are
    /// announced with the spell or ability itself: the branch "if this spell
    /// was kicked" settled before the targets were chosen (CR 601.2b), and
    /// what stands behind a "you may" or a price paid on resolution (CR
    /// 601.2d, 603.3d). A reflexive or delayed trigger announces its own.
    #[must_use]
    pub const fn announces(&self, kicked: bool) -> &'static [Self] {
        match self {
            Self::IfKicked { then, otherwise } => {
                if kicked {
                    then
                } else {
                    otherwise
                }
            }
            Self::MayDo { effects }
            | Self::MayDoFor { effects, .. }
            | Self::MayDoOnceEachTurn { effects }
            | Self::Sequence(effects)
            | Self::PlayerMayPayThen { effects, .. }
            | Self::PlayerMayPayManaThen { effects, .. }
            | Self::PlayerMayPayLifeThen { effects, .. } => effects,
            Self::PlayerMayPayCostThen { effect, .. }
            | Self::PlayerMaySacrificeNThen { effect, .. } => core::slice::from_ref(*effect),
            _ => &[],
        }
    }

    /// The division `effects` announces, its own or a carried one
    /// ([`Self::announces`]).
    #[must_use]
    pub fn announced_division(effects: &[Self], kicked: bool) -> Option<&Self> {
        effects.iter().find_map(|effect| {
            if effect.divides() {
                Some(effect)
            } else {
                Self::announced_division(effect.announces(kicked), kicked)
            }
        })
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
