//! What the counts of a [`Modifier`] read, for whoever has to know which
//! records a card needs kept.

use crate::effect::Amount;
use crate::static_ability::{HandSizeChange, Modifier, PtCount};

impl PtCount {
    /// Whether `asks` holds for any [`Amount`] this count is made of.
    pub fn any_amount(&self, asks: &impl Fn(&'static Amount) -> bool) -> bool {
        match self {
            Self::Of(amount) => asks(amount),
            Self::Sum(left, right) => left.any_amount(asks) || right.any_amount(asks),
            Self::Twice(base) | Self::Plus { base, .. } => base.any_amount(asks),
            Self::Complement { count, .. } => count.any_amount(asks),
            _ => false,
        }
    }
}

impl Modifier {
    /// Whether `asks` holds for any [`Amount`] a power, a toughness or a hand
    /// size of this modifier is counted by ([`PtCount::Of`]).
    pub fn any_counted_amount(&self, asks: &impl Fn(&'static Amount) -> bool) -> bool {
        match self {
            Self::CharacteristicPTSeparate { power, toughness }
            | Self::SetPTSeparateToCount { power, toughness } => {
                power.any_amount(asks) || toughness.any_amount(asks)
            }
            Self::CharacteristicPT { count, .. }
            | Self::ReducePTByCount { count, .. }
            | Self::SetPTToCount(count)
            | Self::SetPowerToCount(count)
            | Self::SetToughnessToCount(count)
            | Self::ModifyPTByCount(count)
            | Self::ModifyPTHalfCount(count)
            | Self::MaxHandSize {
                change: HandSizeChange::Set(count),
                ..
            } => count.any_amount(asks),
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    static SPEED: Amount = Amount::YourSpeed;
    static NESTED: PtCount =
        PtCount::Sum(&PtCount::Fixed(1), &PtCount::Twice(&PtCount::Of(&SPEED)));

    #[test]
    fn an_amount_is_found_however_deep_the_count_holds_it() {
        let speed = |amount: &Amount| matches!(amount, Amount::YourSpeed);
        for modifier in [
            Modifier::SetPTToCount(NESTED),
            Modifier::CharacteristicPTSeparate {
                power: PtCount::Fixed(1),
                toughness: NESTED,
            },
            Modifier::MaxHandSize {
                who: crate::PlayerRel::You,
                change: HandSizeChange::Set(NESTED),
            },
        ] {
            assert!(modifier.any_counted_amount(&speed), "{modifier:?}");
        }
        assert!(!Modifier::SetPTToCount(PtCount::Fixed(1)).any_counted_amount(&speed));
    }
}
