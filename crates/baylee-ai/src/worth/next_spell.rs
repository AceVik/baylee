//! What "the next spell you cast this turn ..." is worth to the seat that
//! would get it (`Duration::UntilNextMatchingSpell`).
#[allow(clippy::wildcard_imports)] // the table's vocabulary
use super::*;

/// Whether the card may become a spell `filter` waits for: "of your spells on
/// the stack" is true of whatever is cast from the hand.
fn awaited(filter: &Filter, card: &baylee_view::HandObject) -> bool {
    match filter {
        Filter::InZone(baylee_cards_dsl::ZoneRef::Stack) | Filter::ControlledByYou => true,
        Filter::And(parts) => parts.iter().all(|part| awaited(part, card)),
        _ => hand_matches(filter, card) == Some(true),
    }
}

impl crate::HeuristicAgent {
    /// The worth of `modifier` for the best card in hand it would help and
    /// this seat's mana can pay; nothing without one, so that no mana is
    /// spent on a promise.
    pub(super) fn next_spell_worth(
        &self,
        view: &PlayerView,
        filter: &Filter,
        modifier: &Modifier,
    ) -> Option<i64> {
        use baylee_cards_dsl::AltCastPrice;
        let me = view.seat;
        let sources = crate::mana_sources_in_view(view).len();
        let opponents = view
            .seats
            .iter()
            .filter(|seat| self.hostile(seat.player, me) && !seat.has_lost())
            .count();
        let artifacts = view
            .battlefield
            .iter()
            .filter(|o| o.controller == me && o.types.contains(TypeSet::ARTIFACT))
            .count();
        let saved = |mana: usize, of: i64| i64::try_from(mana).unwrap_or(0).min(of) * 25;
        view.hand
            .iter()
            .filter(|card| !card.types.contains(TypeSet::LAND) && awaited(filter, card))
            .filter_map(|card| {
                let mana_value = i64::from(card.mana_value);
                let castable = usize::try_from(card.mana_value).unwrap_or(usize::MAX) <= sources;
                Some(match modifier {
                    // A card cheaper than this one, for nothing.
                    Modifier::GrantCascade(n) if castable => {
                        i64::from(*n) * (mana_value - 1).max(0) * 60
                    }
                    Modifier::GrantAffinity(_) => saved(artifacts, mana_value),
                    Modifier::SpellsCostLessByAmount(_) => saved(opponents, mana_value),
                    Modifier::GrantFlash { .. } if castable => 20,
                    Modifier::AddKeyword(_) if castable => 40,
                    Modifier::MayCastWithAltCost { price, .. } => match price {
                        AltCastPrice::Mana(_) => mana_value * 40,
                        AltCastPrice::PayLifeEqualToManaValue => {
                            let left = view.seat(me)?.life - i32::try_from(mana_value).ok()?;
                            if left <= 5 { 0 } else { mana_value * 15 }
                        }
                        _ => return None,
                    },
                    Modifier::GrantCascade(_)
                    | Modifier::GrantFlash { .. }
                    | Modifier::AddKeyword(_) => 0,
                    _ => return None,
                })
            })
            .max()
            .or(Some(0))
    }
}
