//! "Up to X target creatures, where X is …": a number of targets that is
//! itself a count.
//!
//! The number is settled once, while the spell or ability is announced and
//! before any cost is paid (CR 601.2c, by CR 602.2b for an activation and CR
//! 603.3d for a trigger). A [`TargetReq`] prints it as two [`Amount`]s; the
//! engine evaluates them when it asks and works on the settled form from
//! there. What lies on the stack keeps the printed requirement: how many
//! targets it has is how many were chosen.

use super::{
    Amount, DivisionAmount, Effect, PlayerRel, TargetChooser, TargetConstraint, TargetReq,
    TargetSpec, ZoneSel,
};
use crate::{AbilityDef, Condition};

impl TargetReq {
    /// Between `min` and `max` targets, both counted when the targets are
    /// chosen.
    ///
    /// The literal bounds hold the widest range the two amounts can span, so
    /// a reader with no game to count in sees neither more nor less than is
    /// possible.
    ///
    /// # Panics
    ///
    /// When an amount cannot be read while targets are being chosen
    /// ([`Amount::known_when_targets_are_chosen`]). A card's requirement is a
    /// constant, so that is a compile error and never a bound of nought.
    #[must_use]
    pub const fn counted(spec: TargetSpec, min: &'static Amount, max: &'static Amount) -> Self {
        assert!(
            min.known_when_targets_are_chosen() && max.known_when_targets_are_chosen(),
            "a number of targets has to be known when the targets are chosen (CR 601.2c)"
        );
        let mut req = Self::up_to(spec, saturated(max.most()));
        req.min = saturated(min.least());
        req.chooser =
            TargetChooser::ConstrainedController(TargetConstraint::CountBetween { min, max });
        req
    }

    /// "Up to N target …", where N is `max`.
    #[must_use]
    pub const fn up_to_amount(spec: TargetSpec, max: &'static Amount) -> Self {
        Self::counted(spec, &Amount::Fixed(0), max)
    }

    /// Exactly `count` targets.
    #[must_use]
    pub const fn exactly_amount(spec: TargetSpec, count: &'static Amount) -> Self {
        Self::counted(spec, count, count)
    }

    /// The two amounts of a count that has not been settled yet.
    #[must_use]
    pub const fn counted_bounds(self) -> Option<(&'static Amount, &'static Amount)> {
        match self.chooser {
            TargetChooser::ConstrainedController(TargetConstraint::CountBetween { min, max }) => {
                Some((min, max))
            }
            _ => None,
        }
    }

    /// This requirement with its number of targets settled.
    #[must_use]
    pub const fn with_settled_count(mut self, min: u32, max: u32) -> Self {
        self.min = saturated(min);
        self.max = saturated(max);
        self.chooser =
            TargetChooser::ConstrainedController(TargetConstraint::CountSettled { min, max });
        self
    }
}

impl TargetReq {
    /// Whether an amount this requirement counts its targets by passes `test`.
    #[must_use]
    pub fn counts_by(self, test: impl Fn(&'static Amount) -> bool) -> bool {
        self.counted_bounds()
            .is_some_and(|(min, max)| test(min) || test(max))
    }
}

impl AbilityDef {
    /// Whether an amount one of this ability's own requirements counts its
    /// targets by passes `test`. What its effects ask for is
    /// [`Effect::counts_targets_by`].
    ///
    /// The engine records some facts of a turn only when a card in the game
    /// reads them. A scan for such readers asks here too, or the count is 0.
    #[must_use]
    pub fn counts_targets_by(&self, test: impl Fn(&'static Amount) -> bool) -> bool {
        let any = |reqs: [Option<TargetReq>; 3]| {
            reqs.into_iter().flatten().any(|req| req.counts_by(&test))
        };
        match self {
            Self::Spell {
                targets,
                second_targets,
                third_targets,
                ..
            }
            | Self::Activated {
                targets,
                second_targets,
                third_targets,
                ..
            }
            | Self::ActivatedConditional {
                targets,
                second_targets,
                third_targets,
                ..
            }
            | Self::Triggered {
                targets,
                second_targets,
                third_targets,
                ..
            }
            | Self::Loyalty {
                targets,
                second_targets,
                third_targets,
                ..
            } => any([*targets, *second_targets, *third_targets]),
            Self::SagaChapter { targets, .. } => any([*targets, None, None]),
            Self::ModalSpell { modes, .. }
            | Self::Modal { modes, .. }
            | Self::ModalActivated { modes, .. }
            | Self::ModalTriggered { modes, .. } => modes
                .iter()
                .any(|mode| any([mode.targets, mode.second_targets, None])),
            _ => false,
        }
    }
}

impl Effect {
    /// Whether an amount this effect settles as targets are chosen passes
    /// `test`: the number of targets of a trigger it makes, or the total of
    /// a divided damage. See [`AbilityDef::counts_targets_by`].
    #[must_use]
    pub fn counts_targets_by(&self, test: impl Fn(&'static Amount) -> bool) -> bool {
        match self {
            Self::DealDamageDivided {
                amount: DivisionAmount::Counted(total),
            } => test(total),
            Self::ReflexiveTrigger { targets, .. }
            | Self::RegisterDelayedTrigger { targets, .. }
            | Self::WheneverCombatEventThisTurn { targets, .. } => {
                targets.is_some_and(|req| req.counts_by(test))
            }
            _ => false,
        }
    }
}

/// `n` in the width of a literal bound, where 255 stands for any number.
const fn saturated(n: u32) -> u8 {
    if n > u8::MAX as u32 { u8::MAX } else { n as u8 }
}

impl Amount {
    /// The least this amount can come to, whatever the game looks like.
    const fn least(&self) -> u32 {
        match self {
            Self::Fixed(n) => *n,
            Self::IfCondition {
                then, otherwise, ..
            } => {
                let (a, b) = (then.least(), otherwise.least());
                if a < b { a } else { b }
            }
            // "Destroy target artifact. For each additional {1}{R} you paid,
            // destroy another target artifact."
            Self::Plus { base, offset } if base.counts_costs_paid() => *offset,
            _ => 0,
        }
    }

    /// Whether this is how often repeated costs are paid and nothing else.
    const fn counts_costs_paid(&self) -> bool {
        match self {
            Self::TimesCostPaid(_) => true,
            Self::Sum { left, right } => left.counts_costs_paid() && right.counts_costs_paid(),
            _ => false,
        }
    }

    /// The most this amount can come to; `u32::MAX` when nothing limits it.
    const fn most(&self) -> u32 {
        match self {
            Self::Fixed(n) => *n,
            Self::IfCondition {
                then, otherwise, ..
            } => {
                let (a, b) = (then.most(), otherwise.most());
                if a > b { a } else { b }
            }
            _ => u32::MAX,
        }
    }

    /// Whether this amount has an answer while targets are being chosen.
    ///
    /// Many amounts are read off a resolution, off the targets themselves or
    /// off a payment, and all of those come to 0 before there is one. This
    /// names the amounts that do not; anything else is refused, so a bound
    /// needs a variant added here (and evaluated by the engine's
    /// `eval::target_count`) before a card may print it.
    #[must_use]
    pub const fn known_when_targets_are_chosen(&self) -> bool {
        match self {
            // Announced with the spell or carried by the trigger; the others are
            // counted in the game as it stands.
            Self::Fixed(_)
            | Self::X
            | Self::DoubleX
            | Self::EventAmount
            | Self::CountersOnSource(_)
            | Self::TotalCountersOnSource
            | Self::DistinctColorsAmong(_)
            | Self::OpponentsAttackedThisTurn
            | Self::CreaturesDiedThisTurn
            | Self::TimesCostPaid(_) => true,
            Self::CountOf { zone, .. } => zone_is_known(*zone),
            Self::ControlledCount { who, .. }
            | Self::Devotion { who, .. }
            | Self::Players(who)
            | Self::HandSize(who)
            | Self::LifeGainedThisTurn(who) => player_is_known(*who),
            Self::Times { base, .. } | Self::Half { base, .. } | Self::Plus { base, .. } => {
                base.known_when_targets_are_chosen()
            }
            Self::Sum { left, right } => {
                left.known_when_targets_are_chosen() && right.known_when_targets_are_chosen()
            }
            Self::IfCondition {
                condition,
                then,
                otherwise,
            } => {
                condition.known_when_targets_are_chosen()
                    && then.known_when_targets_are_chosen()
                    && otherwise.known_when_targets_are_chosen()
            }
            _ => false,
        }
    }
}

impl Condition {
    /// The condition half of [`Amount::known_when_targets_are_chosen`].
    #[must_use]
    pub const fn known_when_targets_are_chosen(&self) -> bool {
        match self {
            // The first two are announced before the targets (CR 601.2b). A kicker
            // is not here: `FaceDef::kicked_targets` and
            // `TargetReq::times_kicked_plus` are its counts, and the offers know
            // them.
            Self::GiftWasPromised | Self::Bargained | Self::YourTurn | Self::DuringStep(_) => true,
            Self::Not(inner) => inner.known_when_targets_are_chosen(),
            Self::All(list) | Self::Any(list) => {
                let mut i = 0;
                while i < list.len() {
                    if !list[i].known_when_targets_are_chosen() {
                        return false;
                    }
                    i += 1;
                }
                true
            }
            _ => false,
        }
    }
}

/// A player relation the game alone answers, without a target or an event.
const fn player_is_known(who: PlayerRel) -> bool {
    matches!(
        who,
        PlayerRel::You
            | PlayerRel::Opponent
            | PlayerRel::EachOpponent
            | PlayerRel::EachPlayer
            | PlayerRel::EachOtherPlayer
    )
}

const fn zone_is_known(zone: ZoneSel) -> bool {
    match zone {
        ZoneSel::Battlefield
        | ZoneSel::LibraryYou
        | ZoneSel::GraveyardYou
        | ZoneSel::GraveyardOpponents
        | ZoneSel::GraveyardAll
        | ZoneSel::HandYou
        | ZoneSel::ExileAll => true,
        ZoneSel::GraveyardOf(who) | ZoneSel::HandOf(who) | ZoneSel::LibraryOf(who) => {
            player_is_known(who)
        }
        ZoneSel::HandActivePlayer | ZoneSel::HandChosen | ZoneSel::LinkedExile => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CounterKind, Filter};

    const WHAT: TargetSpec = TargetSpec::Object(&Filter::CREATURE);
    const VERSES: TargetReq =
        TargetReq::up_to_amount(WHAT, &Amount::CountersOnSource(CounterKind::Charge));
    const TWO_OR_ONE: Amount = Amount::IfCondition {
        condition: &Condition::GiftWasPromised,
        then: &Amount::Fixed(2),
        otherwise: &Amount::Fixed(1),
    };

    #[test]
    fn an_unsettled_count_carries_the_widest_range_it_can_span() {
        assert_eq!((VERSES.min, VERSES.max), (0, 255));
        let gift = TargetReq::exactly_amount(WHAT, &TWO_OR_ONE);
        assert_eq!((gift.min, gift.max), (1, 2));
    }

    #[test]
    fn a_settled_count_is_exact_past_the_width_of_a_literal() {
        let few = VERSES.with_settled_count(0, 5);
        assert_eq!((few.min, few.max), (0, 5));
        assert_eq!(few.bounds_with_kicks(9, 9), (0, 5));
        assert_eq!(few.counted_bounds(), None, "it is settled once");
        let none = VERSES.with_settled_count(0, 0);
        assert_eq!((none.max, none.bounds(4)), (0, (0, 0)));
        let many = VERSES.with_settled_count(0, 300);
        assert_eq!(many.max, 255);
        assert_eq!(many.bounds(0), (0, 300), "300 is not any number");
    }

    /// A count relates no two targets to each other, so the readers that ask
    /// for such a relation see none.
    #[test]
    fn a_count_is_no_relation_between_the_targets() {
        assert!(VERSES.counted_bounds().is_some());
        assert_eq!(VERSES.constraint(), None);
        assert_eq!(VERSES.with_settled_count(0, 5).constraint(), None);
    }

    #[test]
    fn a_count_that_has_no_answer_yet_is_refused() {
        const LATER: &Amount = &Amount::TargetPower;
        for later in [
            Amount::TargetPower,
            Amount::EventPower,
            Amount::SacrificedPower,
            Amount::RememberedCount,
            Amount::HandSize(PlayerRel::Chosen),
            Amount::CountOf {
                filter: &Filter::Any,
                zone: ZoneSel::HandChosen,
            },
            Amount::Times {
                base: LATER,
                factor: 2,
            },
            Amount::IfCondition {
                condition: &Condition::Bargained,
                then: LATER,
                otherwise: &Amount::Fixed(1),
            },
            Amount::IfCondition {
                condition: &Condition::Not(&Condition::Escaped),
                then: &Amount::Fixed(2),
                otherwise: &Amount::Fixed(1),
            },
        ] {
            assert!(!later.known_when_targets_are_chosen(), "{later:?}");
        }
        assert!(TWO_OR_ONE.known_when_targets_are_chosen());
        let refused = std::panic::catch_unwind(|| TargetReq::up_to_amount(WHAT, LATER));
        assert!(refused.is_err());
    }
}
