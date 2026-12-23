//! Numbers of the lane "mixed2": mana symbols in mana costs and prime numbers.

use super::matches_with_context;
use crate::object::Characteristics;
use crate::state::GameState;
use crate::text_changes::RuleContext;
use baylee_cards_dsl::{Filter, ZoneSel};
use baylee_core::color::{Color, ColorSet};
use baylee_core::ids::PlayerId;

/// Whether `n` is a prime number.
pub(crate) fn is_prime(n: u32) -> bool {
    n > 1
        && (2..)
            .take_while(|&d: &u32| d.saturating_mul(d) <= n)
            .all(|d| !n.is_multiple_of(d))
}

/// The mana symbols of `color` in the mana cost among `chars`: a hybrid or a
/// Phyrexian symbol is each of its colors (CR 107.4e, 107.4f). A back face
/// that takes its mana value from the front has no mana cost (CR 202.3b).
pub(crate) fn mana_symbols(chars: &Characteristics, color: Color) -> u32 {
    if chars.front_mana_value.is_some() {
        return 0;
    }
    let of_color = chars
        .mana_cost
        .symbols()
        .filter(|symbol| symbol.colors().intersects(ColorSet::of(color)));
    u32::try_from(of_color.count()).unwrap_or(u32::MAX)
}

/// [`baylee_cards_dsl::Amount::ManaSymbolsIn`] outside of a resolution.
pub(super) fn mana_symbols_in(
    filter: &Filter,
    zone: ZoneSel,
    color: Color,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> u32 {
    let mut sum = 0_u32;
    super::amounts::visit_zone(zone, state, you, context, |id| {
        if let Some(object) = state.object(id)
            && matches_with_context(filter, state, object, you, context)
        {
            sum = sum.saturating_add(mana_symbols(object.characteristics(), color));
        }
    });
    sum
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_primes_are_these() {
        let primes: Vec<u32> = (0..32).filter(|&n| super::is_prime(n)).collect();
        assert_eq!(primes, [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31]);
        assert!(!super::is_prime(u32::MAX) && super::is_prime(65_537));
    }
}
