//! [`Effect::ChooseWith`]: the choice of cards an effect asks, made by
//! another player or held to a total.
use super::{Resolution, players_of};
use crate::choice::{CardTotal, Measure, Pending};
use crate::state::GameState;
use baylee_cards_dsl::{Amount, ChosenCount, ChosenTotal, Effect, PlayerRel};

/// How the question of an effect is asked.
#[derive(Clone, Copy)]
pub(super) struct Asked {
    by: PlayerRel,
    count: Option<ChosenCount>,
    most: Option<(ChosenTotal, Amount)>,
}

/// The effect to run, and how its question is asked.
pub(super) const fn unwrap(op: Effect) -> (Effect, Option<Asked>) {
    match op {
        Effect::ChooseWith {
            by,
            count,
            most,
            effect,
        } => (*effect, Some(Asked { by, count, most })),
        op => (op, None),
    }
}

/// `pending` as `asked` has it. Only a choice of cards changes: an order to
/// make or a price to pay stays with whoever was asked.
///
/// A search somebody else has taken over (CR 723.5) stays with them, and the
/// total binds them as it would have bound the searcher.
pub(super) fn apply(
    state: &GameState,
    res: &Resolution,
    pending: Option<Pending>,
    asked: Option<Asked>,
) -> Option<Pending> {
    let Some(Asked { by, count, most }) = asked else {
        return pending;
    };
    let mut pending = pending?;
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        total,
        ..
    } = &mut pending
    else {
        return Some(pending);
    };
    if *player == res.controller
        && let Some(chooser) = players_of(by, state, res.controller, res).first()
    {
        *player = *chooser;
    }
    if let Some(count) = count {
        let (ChosenCount::Of(amount) | ChosenCount::UpTo(amount)) = count;
        let n = super::amount2(&amount, state, res.controller, res);
        *max = (*max).min(u8::try_from(n).unwrap_or(u8::MAX));
        *min = match count {
            ChosenCount::Of(_) => *max,
            ChosenCount::UpTo(_) => 0,
        };
    }
    if let Some((of, most)) = most {
        let most = super::amount2(&most, state, res.controller, res);
        *total = Some(CardTotal {
            of: match of {
                ChosenTotal::ManaValue => Measure::ManaValue,
                ChosenTotal::Power => Measure::Power,
            },
            weights: options
                .iter()
                .map(|&id| {
                    let Some(card) = state.object(id) else {
                        return 0;
                    };
                    let card = card.characteristics();
                    match of {
                        ChosenTotal::ManaValue => {
                            i32::try_from(card.mana_value()).unwrap_or(i32::MAX)
                        }
                        ChosenTotal::Power => card.power.unwrap_or(0).into(),
                    }
                })
                .collect(),
            at_least: None,
            at_most: Some(i32::try_from(most).unwrap_or(i32::MAX)),
        });
    }
    Some(pending)
}
