//! Each opponent may sacrifice a permanent or discard a card. Freeze the
//! offered methods for each question. Hold every payment until all players
//! have chosen, including inside each iteration of a repeated process.

use super::{AwaitingOp, HeldChoice, Resolution, choices, chosen, joint_choice, players_of};
use crate::choice::{CastModeDesc, CastModeKind, Pending};
use crate::engine::cost_wizard;
use crate::event::{ChosenAction, GameEvent};
use crate::state::GameState;
use baylee_cards_dsl::{CostPart, Effect, Filter, PlayerRel};
use baylee_core::ids::{DamageSourceRef, ObjectId, PlayerId};

#[derive(Clone, Debug, Hash)]
pub struct Payments {
    players: Vec<PlayerId>,
    at: usize,
    costs: &'static [CostPart],
    otherwise: &'static [Effect],
    offered: Vec<&'static CostPart>,
    pub(super) selected: Option<&'static CostPart>,
    pub(super) sacrifices: Vec<(PlayerId, DamageSourceRef)>,
    discards: Vec<(PlayerId, DamageSourceRef)>,
}

impl Payments {
    pub(super) fn new(
        state: &GameState,
        res: &Resolution,
        who: PlayerRel,
        effects: &'static [Effect],
    ) -> Option<Self> {
        let [
            Effect::PlayerMayPayOneOfCostsOr {
                player: PlayerRel::EventPlayer,
                costs: costs @ [CostPart::Sacrifice(_), CostPart::Discard(Filter::Any)],
                otherwise,
            },
        ] = effects
        else {
            return None;
        };
        let mut players = players_of(who, state, res.controller, res);
        chosen::order_apnap(state, &mut players);
        Some(Self {
            players,
            at: 0,
            costs,
            otherwise,
            offered: Vec::new(),
            selected: None,
            sacrifices: Vec::new(),
            discards: Vec::new(),
        })
    }

    fn options(
        &self,
        state: &GameState,
        res: &Resolution,
        cost: &'static CostPart,
    ) -> Vec<ObjectId> {
        let player = self.players[self.at];
        if state.has_left(player) {
            return Vec::new();
        }
        let mut options = choices::resolution_cost_options(state, res, player, cost);
        if matches!(cost, CostPart::Sacrifice(_)) {
            options.retain(|&id| state.can_be_sacrificed(id, Some(res.controller)));
        }
        options
    }

    pub(super) fn advance(
        mut self: Box<Self>,
        state: &mut GameState,
        res: &mut Resolution,
    ) -> Option<Pending> {
        while let Some(&player) = self.players.get(self.at) {
            self.offered = self
                .costs
                .iter()
                .filter(|cost| !self.options(state, res, cost).is_empty())
                .collect();
            if !self.offered.is_empty() {
                let options = (0..=self.offered.len())
                    .map(|i| CastModeDesc {
                        index: u32::try_from(i).expect("two costs and decline"),
                        kind: CastModeKind::Mode(i),
                        cost: baylee_core::mana::ManaCost::ZERO,
                    })
                    .collect();
                res.awaiting = Some(AwaitingOp::JointPayment(self));
                return Some(Pending::ChooseCastMode {
                    player,
                    object: res.source,
                    options,
                });
            }
            self.at += 1;
        }
        self.finish(state, res)
    }

    pub(super) fn mode(
        mut self: Box<Self>,
        state: &mut GameState,
        res: &mut Resolution,
        index: usize,
    ) -> Option<Pending> {
        if let Some(&cost) = self.offered.get(index) {
            let options = self.options(state, res, cost);
            if !options.is_empty() {
                let player = self.players[self.at];
                self.selected = Some(cost);
                res.awaiting = Some(AwaitingOp::JointPayment(self));
                return Some(Pending::ChooseCards {
                    player,
                    options,
                    min: 0,
                    max: 1,
                    prompt: cost_wizard::prompt(cost),
                    total: None,
                });
            }
            // A departure can invalidate an entire method while its payer
            // still has a different way to pay.
            return self.advance(state, res);
        }
        self.at += 1;
        self.advance(state, res)
    }

    pub(super) fn cards(
        mut self: Box<Self>,
        state: &mut GameState,
        res: &mut Resolution,
        answer: &[ObjectId],
    ) -> Option<Pending> {
        let player = self.players[self.at];
        if let Some(cost) = self.selected.take()
            && let Some(&card) = answer.first()
        {
            if !self.options(state, res, cost).contains(&card) {
                return self.advance(state, res);
            }
            if let Some(identity) = state.source_identity(card) {
                let action = if matches!(cost, CostPart::Discard(_)) {
                    self.discards.push((player, identity));
                    ChosenAction::Discard
                } else {
                    self.sacrifices.push((player, identity));
                    ChosenAction::Sacrifice
                };
                state.journal.record(GameEvent::CardsChosen {
                    player,
                    cards: vec![card],
                    action,
                });
            }
        }
        self.at += 1;
        self.advance(state, res)
    }

    pub(super) fn held_choices(&self, state: &GameState) -> Vec<HeldChoice> {
        let mut held = chosen::held_choices(state, &self.sacrifices, ChosenAction::Sacrifice);
        held.extend(
            self.discards
                .iter()
                .filter(|&&(p, r)| joint_choice::Selection::in_hand(state, p, r))
                .map(|&(player, _)| HeldChoice {
                    player,
                    object: None,
                    action: ChosenAction::Discard,
                }),
        );
        held.sort_by_key(|pick| state.apnap_distance(pick.player));
        held
    }

    fn finish(mut self, state: &mut GameState, res: &mut Resolution) -> Option<Pending> {
        for (player, pick) in self.discards {
            if joint_choice::Selection::in_hand(state, player, pick)
                && cost_wizard::pay(state, player, &CostPart::Discard(&Filter::Any), pick.object)
                    .is_ok()
            {
                self.players.retain(|&p| p != player);
            }
        }
        let paid = chosen::sacrifice_held(state, res, &self.sacrifices, res.controller);
        self.players.retain(|p| {
            !state.has_left(*p)
                && !self
                    .sacrifices
                    .iter()
                    .any(|(q, pick)| p == q && paid.contains(&pick.object))
        });
        joint_choice::follow_up(state, res, self.players, self.otherwise)
    }
}
