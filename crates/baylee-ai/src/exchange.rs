//! Exchanges: "two target players exchange life totals", "exchange control
//! of two target creatures". Which two, and whether at all.

use baylee_cards_dsl::Effect;
use baylee_core::ids::{ObjectId, PlayerId, TargetRef};
use baylee_engine::choice::PlayerAction;
use baylee_engine::engine::DecisionContext;
use baylee_view::{PlayerView, PublicObject, StackItem};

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

    /// What this seat gains where `one` and `other` change controllers: what
    /// comes over to its side, less what leaves it. Nothing happens to two
    /// permanents of one player (CR 701.12b).
    fn control_exchange(&self, view: &PlayerView, one: &PublicObject, other: &PublicObject) -> i64 {
        match (
            self.hostile(one.controller, view.seat),
            self.hostile(other.controller, view.seat),
        ) {
            (true, false) => Self::permanent_worth(view, one) - Self::permanent_worth(view, other),
            (false, true) => Self::permanent_worth(view, other) - Self::permanent_worth(view, one),
            _ => 0,
        }
    }

    /// Whether to take "you may exchange control of" what the resolving spell
    /// or ability of `source` targets: where what comes over is worth at least
    /// what goes. `None` where `then` is no such exchange or its two can't be
    /// read.
    pub(crate) fn takes_control_exchange(
        &self,
        view: &PlayerView,
        then: &[Effect],
        source: ObjectId,
    ) -> Option<bool> {
        if !matches!(then, [Effect::ExchangeControl]) {
            return None;
        }
        let item = view.stack.iter().rev().find(|item| match item.stack_item {
            Some(StackItem::Ability { source: from, .. }) => from == source,
            Some(_) => item.id == source,
            None => false,
        })?;
        let mut targets = item.targets.iter().filter_map(|target| match target {
            TargetRef::Object(target) => view.object(target.object),
            TargetRef::Player(_) => None,
        });
        let (one, other) = (targets.next()?, targets.next()?);
        Some(self.control_exchange(view, one, other) >= 0)
    }

    /// The best exchange of control among `offered`, and its first permanent.
    ///
    /// Two permanents without a card type in common are passed over: which
    /// two may be named together is in the card's words, and a pair that
    /// shares one is right for all of them.
    pub(crate) fn best_control_exchange(
        &self,
        view: &PlayerView,
        offered: &[ObjectId],
    ) -> Option<(i64, ObjectId)> {
        let offered: Vec<_> = offered.iter().filter_map(|id| view.object(*id)).collect();
        let mut best: Option<(i64, ObjectId)> = None;
        for (at, one) in offered.iter().enumerate() {
            for other in &offered[at + 1..] {
                if one.controller == other.controller || !one.types.intersects(other.types) {
                    continue;
                }
                let worth = self.control_exchange(view, one, other);
                if best.is_none_or(|(most, _)| worth > most) {
                    best = Some((worth, one.id));
                }
            }
        }
        best
    }

    /// The answer to the question for one of the two permanents "exchange
    /// control of" names: the second is measured against the first, and the
    /// first by the best second there is.
    pub(crate) fn control_exchange_target(
        &self,
        view: &PlayerView,
        offer: Offer<'_>,
        context: &DecisionContext<'_>,
    ) -> Option<PlayerAction> {
        let exchanges = context
            .effects
            .iter()
            .any(|effect| matches!(effect, Effect::ExchangeControl));
        if !exchanges || offer.max != 1 || !offer.players.is_empty() {
            return None;
        }
        let named = context
            .first_targets
            .first()
            .and_then(|id| view.object(*id));
        let target = if let Some(first) = named {
            offer
                .objects
                .iter()
                .filter_map(|id| view.object(*id))
                .max_by_key(|other| {
                    (
                        self.control_exchange(view, first, other),
                        std::cmp::Reverse(other.id),
                    )
                })?
                .id
        } else {
            self.best_control_exchange(view, offer.objects)?.1
        };
        Some(PlayerAction::ChooseTargets {
            objects: vec![target],
            players: vec![],
        })
    }
}
