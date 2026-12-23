//! Targets the ability's controller does not choose: what this seat names
//! for an opponent's ability, and what its own is worth where an opponent
//! names the target.

use baylee_cards_dsl::{
    AbilityDef, ChooseMove, ChooseZone, Effect, PlayerRel, TargetChooser, TargetReq, TargetSpec,
};
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_engine::choice::PlayerAction;
use baylee_engine::engine::DecisionContext;
use baylee_view::{PlayerView, PublicObject};

use crate::HeuristicAgent;
use crate::tactics::Offer;
use crate::worth::{Aim, Origin};

/// Whether an opponent names something its controller gets the good of: a
/// creature of their own ("target creature of an opponent's choice they
/// control"), a card for the controller's hand.
const fn for_the_controller(req: &TargetReq) -> bool {
    matches!(
        (req.chooser, req.spec),
        (
            TargetChooser::Opponent,
            TargetSpec::ObjectOfEventPlayer(_) | TargetSpec::CardInGraveyard(_, PlayerRel::You)
        )
    )
}

/// The first requirement of the ability a question is about.
fn requirement(context: &DecisionContext<'_>) -> Option<TargetReq> {
    let printed = context.printed?;
    let ability = baylee_cards::by_index(printed.card())?
        .abilities_for_face(usize::from(printed.face()))
        .get(usize::try_from(context.ability_index?).ok()?)?;
    match ability {
        AbilityDef::Activated { targets, .. }
        | AbilityDef::ActivatedConditional { targets, .. }
        | AbilityDef::Triggered { targets, .. } => *targets,
        _ => None,
    }
}

impl HeuristicAgent {
    /// The targets this seat names for an opponent's ability where the
    /// ordinary reading would name what is best for that opponent: whatever
    /// is worth least to them. `None` for every other question.
    pub(crate) fn chosen_for_another(
        &self,
        view: &PlayerView,
        offer: Offer<'_>,
        context: &DecisionContext<'_>,
    ) -> Option<PlayerAction> {
        let controller = context
            .actor
            .filter(|actor| self.hostile(*actor, view.seat))?;
        if context.second_instance {
            return self.chosen_to_fight(view, offer, context);
        }
        if !requirement(context).is_some_and(|req| for_the_controller(&req)) {
            return None;
        }
        self.targets_against(
            &from_the_side_of(view, controller),
            offer.objects,
            offer.players,
            offer.min,
            offer.max,
            context,
        )
    }

    /// Which of this seat's creatures fights the one an opponent chose of
    /// theirs: the one the bout goes best for.
    fn chosen_to_fight(
        &self,
        view: &PlayerView,
        offer: Offer<'_>,
        context: &DecisionContext<'_>,
    ) -> Option<PlayerAction> {
        let brawl = crate::fight::Brawl {
            pump: (0, 0),
            ..crate::fight::brawl(context.effects, context.x).filter(|brawl| brawl.both_ways)?
        };
        let theirs = context
            .first_targets
            .first()
            .and_then(|id| view.object(*id))
            .filter(|foe| self.hostile(foe.controller, view.seat))?;
        let mine: Vec<&PublicObject> = offer
            .objects
            .iter()
            .filter_map(|id| view.object(*id))
            .filter(|own| own.controller == view.seat)
            .collect();
        if mine.len() != offer.objects.len() || offer.min != 1 || offer.max != 1 {
            return None;
        }
        let best = mine.into_iter().max_by_key(|own| {
            (
                self.bout(view, own, theirs, brawl),
                std::cmp::Reverse(own.id),
            )
        })?;
        Some(PlayerAction::ChooseTargets {
            objects: vec![best.id],
            players: vec![],
        })
    }

    /// Which of its targets this seat names as it resolves, where the one is
    /// dealt with one way and the others another ("that player chooses one of
    /// those creatures"): what is best for this seat, whoever's spell it is.
    pub(crate) fn one_of_the_targets(
        &self,
        view: &PlayerView,
        options: &[ObjectId],
        context: &DecisionContext<'_>,
    ) -> Option<Vec<ObjectId>> {
        let (then, for_unchosen) = context.effects.iter().find_map(|effect| match effect {
            Effect::RememberTargetsThen {
                then:
                    [
                        Effect::ChooseCardEx {
                            zone: ChooseZone::Remembered,
                            movement: ChooseMove::None,
                            not_chosen_movement: ChooseMove::None,
                            then,
                            for_unchosen,
                            ..
                        },
                    ],
            } => Some((*then, *for_unchosen)),
            _ => None,
        })?;
        let origin = Origin::of(view, context.source?);
        let worth = |effects: &[Effect], id: ObjectId| {
            if effects.is_empty() {
                return Some(0);
            }
            self.effects_worth(view, origin, effects, Aim::Object(id), context.x)
        };
        let ranked: Option<Vec<_>> = options
            .iter()
            .map(|&id| {
                options
                    .iter()
                    .filter(|other| **other != id)
                    .try_fold(worth(then, id)?, |sum, &other| {
                        Some(sum.saturating_add(worth(for_unchosen, other)?))
                    })
                    .map(|sum| (sum, std::cmp::Reverse(id)))
            })
            .collect();
        ranked?.into_iter().max().map(|(_, id)| vec![id.0])
    }

    /// What an ability of this seat's is worth where somebody else names its
    /// target, and that target: the least it can be where an opponent does
    /// (this seat says which opponent).
    /// `None` for a requirement this seat answers itself.
    #[allow(clippy::option_option)] // "not such a requirement" and "can't be read" differ
    pub(crate) fn aimed_by_another(
        &self,
        view: &PlayerView,
        origin: Origin<'_>,
        effects: &[Effect],
        req: &TargetReq,
        x: u32,
    ) -> Option<Option<(i64, Aim)>> {
        let worth = |aims: Vec<Aim>| -> Vec<(i64, Aim)> {
            aims.into_iter()
                .filter_map(|aim| Some((self.effects_worth(view, origin, effects, aim, x)?, aim)))
                .collect()
        };
        match (req.chooser, req.spec) {
            (TargetChooser::Opponent, TargetSpec::ObjectOfEventPlayer(filter)) => Some(
                self.aims(view, origin, &TargetSpec::Object(filter))
                    .and_then(|aims| {
                        let every = worth(aims);
                        let of = |aim: Aim| match aim {
                            Aim::Object(id) => view.object(id).map(|object| object.controller),
                            _ => None,
                        };
                        view.seats
                            .iter()
                            .map(|seat| seat.player)
                            .filter(|seat| self.hostile(*seat, view.seat))
                            .filter_map(|seat| {
                                every
                                    .iter()
                                    .copied()
                                    .filter(|(_, aim)| of(*aim) == Some(seat))
                                    .min_by_key(|(worth, _)| *worth)
                            })
                            .max_by_key(|(worth, _)| *worth)
                    }),
            ),
            _ => None,
        }
    }
}

/// The table as `player` measures it, for what this view shows: their hand is
/// not in it, and this seat's own is not theirs to count.
fn from_the_side_of(view: &PlayerView, player: PlayerId) -> PlayerView {
    let mut seen = view.clone();
    seen.hand.clear();
    seen.controlled_hands.clear();
    seen.shared_hands.clear();
    seen.seat = player;
    seen
}
