//! Reading a number of targets that is itself a count
//! ([`TargetReq::counted`]).
//!
//! CR 601.2c has the player announce how many targets there are before any
//! cost is paid, and an activated or triggered ability follows it there (CR
//! 602.2b, 603.3d). So the count is read where the question is asked and
//! never again: paying may remove what was counted, and a later change does
//! not take a target back.

use super::{amounts, conditions};
use crate::state::GameState;
use crate::text_changes::RuleContext;
use baylee_cards_dsl::{Amount, Condition, TargetReq};
use baylee_core::ids::PlayerId;

/// What a spell being cast has announced before its targets (CR 601.2b).
/// None of it is written on the card yet, so it cannot be read there.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct CastFacts {
    /// It is bargained.
    pub bargained: bool,
    /// Its gift is promised.
    pub gift_promised: bool,
    /// How often each of its repeated costs is paid
    /// (`baylee_cards_dsl::Amount::TimesCostPaid`).
    pub times_paid: [u8; crate::engine::cast_wizard::REPEATED_COSTS],
}

/// What is known when targets are chosen, beside the game itself.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Announcement {
    /// Whose spell or ability it is.
    pub you: PlayerId,
    /// Its source and text.
    pub context: RuleContext,
    /// The exact source of an ability, which may have left since.
    pub source_version: Option<u32>,
    /// The X announced for it.
    pub x: Option<u32>,
    /// The amount of the event that triggered it.
    pub event_amount: Option<u32>,
    /// Set for a spell being cast, and for nothing else: a permanent
    /// remembers these itself.
    pub cast: Option<CastFacts>,
}

/// `req` with its number of targets read. Any other requirement is returned
/// as it is.
#[must_use]
pub(crate) fn settle(req: TargetReq, state: &GameState, known: &Announcement) -> TargetReq {
    let Some((min, max)) = req.counted_bounds() else {
        return req;
    };
    req.with_settled_count(count(min, state, known), count(max, state, known))
}

/// The least and the most targets a cast of `req` could still end up with,
/// before its X and its gift are announced: for prices shown with the offer.
#[must_use]
pub(crate) fn span(
    req: TargetReq,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> (u32, u32) {
    let end = |x, gift_promised| {
        settle(
            req,
            state,
            &Announcement {
                you,
                context,
                source_version: None,
                x: Some(x),
                event_amount: None,
                cast: Some(CastFacts {
                    gift_promised,
                    bargained: false,
                    // As with X: not once, or as often as anybody likes.
                    times_paid: [if x == 0 { 0 } else { u8::MAX };
                        crate::engine::cast_wizard::REPEATED_COSTS],
                }),
            },
        )
        .bounds(x)
    };
    let least = end(0, false).0.min(end(0, true).0);
    let most = end(u32::MAX, false).1.max(end(u32::MAX, true).1);
    (least, most)
}

/// One bound. The arms that recurse are the shapes
/// [`Amount::known_when_targets_are_chosen`] looks into: an announced fact
/// may stand below any of them.
fn count(amount: &Amount, state: &GameState, known: &Announcement) -> u32 {
    match amount {
        Amount::Times { base, factor } => count(base, state, known).saturating_mul(*factor),
        Amount::Half { base, round_up } => {
            let n = count(base, state, known);
            if *round_up { n.div_ceil(2) } else { n / 2 }
        }
        Amount::Plus { base, offset } => count(base, state, known).saturating_add(*offset),
        Amount::Sum { left, right } => {
            count(left, state, known).saturating_add(count(right, state, known))
        }
        Amount::IfCondition {
            condition,
            then,
            otherwise,
        } => {
            let branch = if holds(condition, state, known) {
                then
            } else {
                otherwise
            };
            count(branch, state, known)
        }
        Amount::TimesCostPaid(at) if let Some(cast) = known.cast => {
            u32::from(cast.times_paid.get(usize::from(*at)).copied().unwrap_or(0))
        }
        other => amounts::amount_with_event_amount(
            other,
            state,
            known.you,
            known.context,
            known.x,
            known.source_version,
            known.event_amount,
        ),
    }
}

fn holds(condition: &Condition, state: &GameState, known: &Announcement) -> bool {
    match (condition, known.cast) {
        (Condition::Not(inner), _) => !holds(inner, state, known),
        (Condition::All(list), _) => list.iter().all(|c| holds(c, state, known)),
        (Condition::Any(list), _) => list.iter().any(|c| holds(c, state, known)),
        (Condition::GiftWasPromised, Some(cast)) => cast.gift_promised,
        (Condition::Bargained, Some(cast)) => cast.bargained,
        _ => conditions::condition_with_event_amount(
            state,
            known.you,
            known.context,
            *condition,
            known.source_version,
            None,
            known.event_amount,
        ),
    }
}
