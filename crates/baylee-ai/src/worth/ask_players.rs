//! "Each player may …" ([`Effect::AskPlayers`]): what a yes brings the seat
//! that is asked, which is seldom the seat whose card it is. The
//! instructions name the players who say yes and those who do not, so the
//! ordinary measure, which reads them from the controller's side, does not
//! fit.

use baylee_cards_dsl::{Amount, Effect, PlayerRel, TargetSpec};
use baylee_core::ids::ObjectId;
use baylee_view::PlayerView;

use super::{Aim, CARD, Origin, hurt, life_price, token_worth};
use crate::HeuristicAgent;

/// What happens once everybody has answered, when `effects` asks everybody.
pub(crate) fn offer(effects: &[Effect]) -> Option<&'static [Effect]> {
    effects.iter().find_map(|effect| match effect {
        Effect::CaptureAffected { first, then }
            if first
                .iter()
                .any(|step| matches!(step, Effect::AskPlayers { .. })) =>
        {
            Some(*then)
        }
        other => {
            let (then, otherwise) = other.branches();
            offer(then).or_else(|| offer(otherwise))
        }
    })
}

/// What `amount` grows by for this seat's own yes, when it counts the
/// players who said yes.
fn per_yes(amount: &Amount) -> Option<i64> {
    match amount {
        Amount::Players(PlayerRel::RememberedPlayer | PlayerRel::RememberedOpponent) => Some(1),
        Amount::Times { base, factor } => Some(per_yes(base)? * i64::from(*factor)),
        _ => None,
    }
}

impl HeuristicAgent {
    /// Whether this seat joins in: only for a gain of its own, less what its
    /// yes gives the player whose card it is. That gift is shared among all
    /// who play against them, so a fair trade is refused in a duel and taken
    /// at a larger table.
    pub(crate) fn joins(
        &self,
        view: &PlayerView,
        source: ObjectId,
        then: &[Effect],
        x: u32,
    ) -> bool {
        let me = view.seat;
        let theirs = view
            .object(source)
            .is_none_or(|o| self.hostile(o.controller, me));
        let rivals = view
            .seats
            .iter()
            .filter(|seat| self.hostile(seat.player, me))
            .count()
            .max(1);
        let rivals = i64::try_from(rivals).unwrap_or(1);
        let hand = view.seat(me).map_or(0, |seat| i64::from(seat.hand_count));
        let origin = Origin::of(view, source);
        let count = |amount: Amount| {
            self.count(view, origin, amount, Aim::Source, x)
                .unwrap_or(0)
        };
        let mine = |who: PlayerRel| {
            who == PlayerRel::RememberedPlayer || (theirs && who == PlayerRel::RememberedOpponent)
        };
        let mut left = hand;
        let mut worth = 0_i64;
        for effect in then {
            worth = worth.saturating_add(match effect {
                Effect::DiscardHand { who } if mine(*who) => -std::mem::take(&mut left) * CARD,
                Effect::DiscardForPlayers { who, count } if mine(*who) => {
                    let paid = i64::from(*count).min(left);
                    left -= paid;
                    -paid * CARD
                }
                Effect::DrawCardsFor { amount, who } if mine(*who) => {
                    self.draw_worth(view, me, count(*amount))
                }
                Effect::GainLifeFor { amount, who } if mine(*who) => {
                    count(*amount) * life_price(view, me)
                }
                Effect::CreateTokensFor {
                    player,
                    token,
                    amount,
                } if mine(*player) => count(*amount) * token_worth(token),
                Effect::LoseLife { amount, target } if mine(*target) => {
                    -hurt(view, me, count(*amount))
                }
                Effect::DealDamage {
                    amount,
                    target: TargetSpec::Player(who),
                } if mine(*who) => -hurt(view, me, count(*amount)),
                Effect::PlayersSearch {
                    players, count: n, ..
                } if mine(*players) => count(*n).min(3) * CARD,
                // What a no costs.
                Effect::LoseLife {
                    amount,
                    target: PlayerRel::UnrememberedPlayer,
                } => hurt(view, me, count(*amount)),
                Effect::ForEachPlayer { players, effects } if mine(*players) => effects
                    .iter()
                    .map(|step| match step {
                        Effect::PlayerScries { amount, .. } => count(*amount) * 40,
                        _ => 0,
                    })
                    .sum(),
                // What a yes gives the player whose card it is.
                Effect::DrawCards { amount } if theirs => {
                    -per_yes(amount).unwrap_or(0) * CARD / rivals
                }
                Effect::GainLife { amount } if theirs => {
                    -per_yes(amount).unwrap_or(0) * life_price(view, me) / rivals
                }
                Effect::CreateTokenN { token, amount } if theirs => {
                    -per_yes(amount).unwrap_or(0) * token_worth(token) / rivals
                }
                _ => 0,
            });
        }
        worth > 0
    }
}
