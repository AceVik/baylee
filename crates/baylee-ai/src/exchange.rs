//! "Two target players exchange life totals": which two, and whether at all.

use baylee_cards_dsl::Effect;
use baylee_core::ids::PlayerId;
use baylee_engine::choice::PlayerAction;
use baylee_engine::engine::DecisionContext;
use baylee_view::PlayerView;

use crate::HeuristicAgent;
use crate::tactics::Offer;

/// What a life total is worth to the player who has it: the last five points
/// most, as [`crate::worth::life_price`] prices them one by one. A sum and
/// not a price times a difference, so that two opponents who trade totals
/// come out even.
fn life_value(life: i32) -> i64 {
    let life = i64::from(life.max(0));
    life.min(5) * 150 + (life - 5).clamp(0, 5) * 60 + (life - 10).max(0) * 30
}

impl HeuristicAgent {
    /// The two of `offered` whose exchange is worth most to this seat, and
    /// what it is worth: less than nothing where every exchange takes life
    /// from this side of the table.
    pub(crate) fn best_life_exchange(
        &self,
        view: &PlayerView,
        offered: &[PlayerId],
    ) -> Option<(i64, [PlayerId; 2])> {
        let side = |player| {
            if self.hostile(player, view.seat) {
                -1
            } else {
                1
            }
        };
        let mut best: Option<(i64, [PlayerId; 2])> = None;
        for (at, &one) in offered.iter().enumerate() {
            for &other in &offered[at + 1..] {
                let (mine, theirs) = (view.seat(one)?.life, view.seat(other)?.life);
                let gain = life_value(theirs) - life_value(mine);
                let worth = gain * side(one) - gain * side(other);
                if best.is_none_or(|(most, _)| worth > most) {
                    best = Some((worth, [one, other]));
                }
            }
        }
        best
    }

    /// The answer to the question such an exchange asks.
    pub(crate) fn life_exchange_targets(
        &self,
        view: &PlayerView,
        offer: Offer<'_>,
        context: &DecisionContext<'_>,
    ) -> Option<PlayerAction> {
        let exchanges = context
            .effects
            .iter()
            .any(|effect| matches!(effect, Effect::TargetPlayersExchangeLifeTotals));
        if !exchanges || (offer.min, offer.max) != (2, 2) || !offer.objects.is_empty() {
            return None;
        }
        let (_, pair) = self.best_life_exchange(view, offer.players)?;
        Some(PlayerAction::ChooseTargets {
            objects: vec![],
            players: pair.to_vec(),
        })
    }
}
