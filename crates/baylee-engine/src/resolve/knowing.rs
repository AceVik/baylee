//! Lasting effects that go on knowing a number or a name of the resolution
//! that created them (`Effect::Knowing`, CR 608.2h).

use super::Resolution;
use crate::effects::{EffectFilter, Known};
use crate::state::GameState;
use baylee_cards_dsl::{Amount, Effect, Knowing, Modifier};
use baylee_core::ids::PlayerId;

/// Creates `effects`, each with what is known now. Without the name that was
/// to be chosen there is nothing they could speak of.
pub(super) fn create(
    state: &mut GameState,
    res: &mut Resolution,
    you: PlayerId,
    known: Knowing,
    effects: &'static [Effect],
) {
    let known = match known {
        Knowing::Number(amount) => Known::Number(super::amount2(&amount, state, you, res)),
        Knowing::Name => match res.rule_context().resolved_name {
            Some(name) => Known::Name(name),
            None => return,
        },
    };
    res.subject.known = Some(known);
    for &effect in effects {
        debug_assert!(
            matches!(effect, Effect::CreateContinuousEffect { .. }),
            "only a lasting effect goes on knowing something: {effect:?}"
        );
        let asked = super::exec(state, res, effect);
        debug_assert!(asked.is_none(), "a lasting effect asks nothing");
    }
    res.subject.known = None;
}

/// The filter of an effect that is being created, with what it is to know.
/// One about certain objects needs nothing: they were found with it.
pub(super) fn keep(filter: EffectFilter, known: Option<Known>) -> EffectFilter {
    match (filter, known) {
        (EffectFilter::Dsl(filter), Some(known)) => EffectFilter::DslKnowing(filter, known, None),
        (EffectFilter::DslControlledBy(filter, seats), Some(known)) => {
            EffectFilter::DslKnowing(filter, known, Some(seats))
        }
        (filter, _) => filter,
    }
}

/// The modifier with the kept number written into it: "unless their controller
/// pays {X}", "cost {X} less".
pub(super) fn said(modifier: Modifier, known: Option<Known>) -> Modifier {
    let Some(number) = known.and_then(Known::number) else {
        return modifier;
    };
    let fixed = |amount: Amount| {
        if amount == Amount::EventManaValue {
            Amount::Fixed(number)
        } else {
            amount
        }
    };
    match modifier {
        Modifier::AttackManaTax { target, amount } => Modifier::AttackManaTax {
            target,
            amount: fixed(amount),
        },
        Modifier::BlockManaTax { amount } => Modifier::BlockManaTax {
            amount: fixed(amount),
        },
        Modifier::SpellsCostLessByAmount(amount) => {
            Modifier::SpellsCostLessByAmount(fixed(amount))
        }
        other => other,
    }
}
