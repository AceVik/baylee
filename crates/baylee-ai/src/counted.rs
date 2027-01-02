//! "Add X mana, where X is the number of Islands target opponent controls"
//! (*Carpet of Flowers*): which player has the most of what is counted.

use baylee_cards_dsl::{Amount, Effect, Filter, PlayerRel, ZoneRef};
use baylee_engine::choice::PlayerAction;
use baylee_engine::engine::DecisionContext;
use baylee_view::PlayerView;

use crate::HeuristicAgent;
use crate::tactics::Offer;

/// What the mana among `effects` counts of the player who is the target.
fn counted(effects: &[Effect]) -> Option<&'static Filter> {
    effects.iter().find_map(|effect| match effect {
        Effect::AddMana {
            amount:
                Amount::ControlledCount {
                    who: PlayerRel::Chosen,
                    filter,
                },
            ..
        } => Some(*filter),
        other => {
            let (then, otherwise) = other.branches();
            counted(then).or_else(|| counted(otherwise))
        }
    })
}

impl HeuristicAgent {
    /// The player of the offer who controls the most of it. Ties keep the
    /// first.
    pub(crate) fn counted_mana_target(
        &self,
        view: &PlayerView,
        offer: Offer<'_>,
        context: &DecisionContext<'_>,
    ) -> Option<PlayerAction> {
        if offer.max != 1 || !offer.objects.is_empty() {
            return None;
        }
        let filter = counted(context.effects)?;
        let player = *offer.players.iter().max_by_key(|player| {
            let n = view
                .battlefield_of(**player)
                .filter(|o| {
                    self.filter_matches(filter, view, o, ZoneRef::Battlefield, context.source)
                        == Some(true)
                })
                .count();
            (n, std::cmp::Reverse(player.get()))
        })?;
        Some(PlayerAction::ChooseTargets {
            objects: vec![],
            players: vec![player],
        })
    }
}
