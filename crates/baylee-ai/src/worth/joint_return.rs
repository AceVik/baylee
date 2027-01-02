//! "That player simultaneously sacrifices the artifact and returns the artifact
//! card to the battlefield" (*Goblin Welder*): two targets and one choice.
//!
//! The card belongs to the player who gives up the permanent. This side of the
//! table trades a lesser permanent for a better card, and an opponent the other
//! way round.

use baylee_cards_dsl::{AbilityDef, Effect, Filter, TargetReq, TargetSpec};
use baylee_core::ids::ObjectId;
use baylee_engine::choice::PlayerAction;
use baylee_engine::engine::DecisionContext;
use baylee_view::{PlayerView, PublicObject};

use super::{Aim, Origin};
use crate::HeuristicAgent;
use crate::tactics::Offer;

const fn card_filter(second: &TargetReq) -> Option<&'static Filter> {
    match second.spec {
        TargetSpec::CardInFirstTargetsGraveyard(filter) => Some(filter),
        _ => None,
    }
}

impl HeuristicAgent {
    /// What `card` entering the battlefield is worth to its owner.
    fn entering_worth(&self, view: &PlayerView, card: &PublicObject) -> i64 {
        Self::permanent_worth(view, card) + self.etb_worth(view, card)
    }

    /// What giving up `gone` for `card` is worth to this seat.
    fn welding_worth(&self, view: &PlayerView, gone: &PublicObject, card: &PublicObject) -> i64 {
        let enters = self.entering_worth(view, card);
        if self.hostile(gone.controller, view.seat) {
            self.removal(view, gone) - enters
        } else {
            enters - self.given_up(view, gone)
        }
    }

    /// The permanent of `named` whose best exchange is worth most, and what
    /// that is. Ties keep the first.
    fn best_welding(
        &self,
        view: &PlayerView,
        source: ObjectId,
        named: impl Iterator<Item = ObjectId>,
        cards: &Filter,
    ) -> Option<(i64, ObjectId)> {
        named
            .filter_map(|id| view.object(id))
            .filter_map(|gone| {
                view.graveyards
                    .iter()
                    .flatten()
                    .filter(|card| card.owner == gone.controller)
                    .filter(|card| {
                        self.filter_matches(
                            cards,
                            view,
                            card,
                            baylee_cards_dsl::ZoneRef::Graveyard,
                            Some(source),
                        ) == Some(true)
                    })
                    .map(|card| (self.welding_worth(view, gone, card), gone.id))
                    .max_by_key(|(worth, _)| *worth)
            })
            .fold(None, |kept: Option<(i64, ObjectId)>, next| match kept {
                Some(best) if best.0 >= next.0 => Some(best),
                _ => Some(next),
            })
    }

    /// What activating the ability gains at its best pair of targets.
    pub(super) fn joint_return_worth(
        &self,
        view: &PlayerView,
        origin: Origin<'_>,
        first: Option<&TargetReq>,
        second: Option<&TargetReq>,
    ) -> Option<i64> {
        let named = self.aims(view, origin, &first?.spec)?;
        let named = named.into_iter().filter_map(|aim| match aim {
            Aim::Object(id) => Some(id),
            _ => None,
        });
        self.best_welding(view, origin.id, named, card_filter(second?)?)
            .map(|(worth, _)| worth)
    }

    /// The answer to either of its two target questions.
    pub(crate) fn joint_return_targets(
        &self,
        view: &PlayerView,
        offer: Offer<'_>,
        context: &DecisionContext<'_>,
    ) -> Option<PlayerAction> {
        if !matches!(context.effects, [Effect::SacrificeAndReturnTogether]) {
            return None;
        }
        let chosen = if context.second_instance {
            // All of them are cards of the player the first target named.
            offer
                .objects
                .iter()
                .filter_map(|id| view.object(*id))
                .max_by_key(|card| {
                    let worth = self.entering_worth(view, card);
                    let gain = if self.hostile(card.owner, view.seat) {
                        -worth
                    } else {
                        worth
                    };
                    (gain, std::cmp::Reverse(card.id))
                })?
                .id
        } else {
            let printed = context.printed?;
            let def = baylee_cards::by_index(printed.card())?
                .abilities_for_face(usize::from(printed.face()))
                .get(usize::try_from(context.ability_index?).ok()?)?;
            let AbilityDef::Activated {
                second_targets: Some(second),
                ..
            } = def
            else {
                return None;
            };
            self.best_welding(
                view,
                context.source?,
                offer.objects.iter().copied(),
                card_filter(second)?,
            )?
            .1
        };
        Some(PlayerAction::ChooseTargets {
            objects: vec![chosen],
            players: vec![],
        })
    }
}
