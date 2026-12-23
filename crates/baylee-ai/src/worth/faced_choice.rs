//! A choice between sentences that a player makes for somebody's card
//! ([`Effect::PlayersChooseMode`]): "faces a villainous choice", "target
//! opponent may have you …; if they don't, …", a vote with one's own
//! consequences. Every sentence is measured from the side of the player whose
//! card it is, with who chooses as the event's player; an opponent then takes
//! what is worth least to them.

use baylee_cards_dsl::{
    AbilityDef, Effect, MultiPlayerChoice, MultiPlayerChoiceAggregate, PlayerRel, ZoneRef,
};
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_engine::choice::{CastModeDesc, CastModeKind};
use baylee_view::{PlayerView, RulesFace};

use super::{Aim, Evaluation, Origin};
use crate::HeuristicAgent;

/// The one choice of this kind in `effects`, or else in the rules of
/// `object`; `None` where there are two different ones.
fn asked(view: &PlayerView, object: ObjectId, effects: &[Effect]) -> Option<MultiPlayerChoice> {
    fn within(effects: &[Effect]) -> Option<MultiPlayerChoice> {
        effects.iter().find_map(|effect| match effect {
            Effect::PlayersChooseMode(choice) => Some(*choice),
            Effect::ForEachPlayer { effects, .. } => within(effects),
            Effect::CaptureAffected { first, then } => within(first).or_else(|| within(then)),
            other => {
                let (then, otherwise) = other.branches();
                within(then).or_else(|| within(otherwise))
            }
        })
    }
    if let Some(choice) = within(effects) {
        return Some(choice);
    }
    let rules = view
        .hand
        .iter()
        .find(|held| held.id == object)
        .map(|held| RulesFace::from(held.card))
        .or_else(|| view.object(object).and_then(|seen| seen.rules))?;
    let mut found = baylee_cards::by_index(rules.card)?
        .abilities_for_face(usize::from(rules.face))
        .iter()
        .filter_map(|ability| match ability {
            AbilityDef::Spell { effects, .. }
            | AbilityDef::Activated { effects, .. }
            | AbilityDef::ActivatedConditional { effects, .. }
            | AbilityDef::Triggered { effects, .. }
            | AbilityDef::SagaChapter { effects, .. }
            | AbilityDef::Loyalty { effects, .. } => within(effects),
            _ => None,
        });
    let only = found.next()?;
    found.all(|other| other == only).then_some(only)
}

impl HeuristicAgent {
    /// What the seat in `view` answers when it is the one who chooses; `None`
    /// when the question is not about such a choice.
    pub(crate) fn faced_mode(
        &self,
        view: &PlayerView,
        object: ObjectId,
        options: &[CastModeDesc],
        effects: &[Effect],
    ) -> Option<usize> {
        let choice = asked(view, object, effects)?;
        if choice.aggregate != MultiPlayerChoiceAggregate::PerModeChooser {
            return None;
        }
        let me = view.seat;
        let whose = view.object(object).map_or(me, |o| o.controller);
        let (side, against) = if whose == me || !self.hostile(whose, me) {
            (None, false)
        } else {
            // What the other side sees of its own hand is not known here.
            let mut theirs = view.clone();
            theirs.seat = whose;
            theirs.hand.clear();
            (Some(theirs), true)
        };
        let side = side.as_ref().unwrap_or(view);
        options
            .iter()
            .enumerate()
            .filter_map(|(position, option)| {
                let CastModeKind::Mode(i) = option.kind else {
                    return None;
                };
                let branch = choice.branches.get(i)?;
                let worth = self.faced_branch(side, object, branch, me).unwrap_or(0);
                Some((if against { -worth } else { worth }, position))
            })
            .max_by_key(|&(worth, position)| (worth, std::cmp::Reverse(position)))
            .map(|(_, position)| position)
    }

    /// The worth of `branch`, where a sacrifice costs `chooser` the least of
    /// what they can give up.
    fn branch_worth(
        &self,
        view: &PlayerView,
        branch: &[Effect],
        chooser: PlayerId,
        evaluation: &mut Evaluation<'_>,
    ) -> Option<i64> {
        let source = evaluation.origin.object.map(|object| object.id);
        branch.iter().try_fold(0_i64, |total, effect| {
            let worth = match effect {
                Effect::SacrificeFilter {
                    who: PlayerRel::EventPlayer | PlayerRel::Chosen | PlayerRel::DamagedPlayer,
                    filter,
                } => {
                    let least = view
                        .battlefield_of(chooser)
                        .filter(|o| {
                            self.filter_matches(filter, view, o, ZoneRef::Battlefield, source)
                                == Some(true)
                        })
                        .map(|o| Self::permanent_worth(view, o))
                        .min()
                        .unwrap_or(0);
                    if self.hostile(chooser, view.seat) {
                        least
                    } else {
                        -least
                    }
                }
                other => self.effects_worth_in(view, std::slice::from_ref(other), evaluation)?,
            };
            Some(total.saturating_add(worth))
        })
    }

    /// The worth of `branch` to the seat of `side` when `chooser` chose it.
    fn faced_branch(
        &self,
        side: &PlayerView,
        object: ObjectId,
        branch: &[Effect],
        chooser: PlayerId,
    ) -> Option<i64> {
        self.branch_worth(
            side,
            branch,
            chooser,
            &mut Evaluation {
                origin: Origin::of(side, object),
                aim: Aim::Source,
                x: 0,
                created_tokens: 0,
                die_range: None,
                chosen_number: None,
                energy_gained: 0,
                event_player: Some(chooser),
                event_object: None,
            },
        )
    }

    /// What such a choice is worth to the seat whose card it is: each player
    /// asked takes what suits them.
    pub(super) fn faced_worth(
        &self,
        view: &PlayerView,
        players: PlayerRel,
        choice: &MultiPlayerChoice,
        evaluation: &mut Evaluation<'_>,
    ) -> Option<i64> {
        if choice.aggregate != MultiPlayerChoiceAggregate::PerModeChooser {
            return None;
        }
        let players = match (
            self.seats(players, view),
            evaluation.event_player,
            evaluation.aim,
        ) {
            (Some(seats), ..) => seats,
            (None, Some(player), _) | (None, None, Aim::Player(player)) => vec![player],
            _ => return None,
        };
        let mut total = 0_i64;
        for player in players {
            let mut worths = Vec::with_capacity(choice.branches.len());
            for branch in choice.branches {
                let mut step = *evaluation;
                step.event_player = Some(player);
                worths.push(self.branch_worth(view, branch, player, &mut step)?);
            }
            let taken = if self.hostile(player, view.seat) {
                worths.into_iter().min()
            } else {
                worths.into_iter().max()
            };
            total = total.saturating_add(taken?);
        }
        Some(total)
    }
}
