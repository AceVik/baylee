//! Each player chooses before the joint instruction takes effect (CR 101.4).
//! Only the players who did not pay take the second instruction.

use baylee_cards_dsl::{
    Amount, AmountCmp, ChooseMove, ChooseZone, Condition, CostPart, Effect, Filter, PlayerRel,
    RepeatDomain,
};
use baylee_core::ids::{DamageSourceRef, ObjectId, PlayerId};

use super::{AwaitingOp, Resolution, chosen, players_of, wave3_ops};
use crate::choice::{ChoicePrompt, Pending};
use crate::event::{ChosenAction, GameEvent};
use crate::state::GameState;
use crate::zone::ZoneLocation;

/// One pass over the players, in turn order.
#[derive(Clone, Debug, Hash)]
pub struct Selection {
    players: Vec<PlayerId>,
    at: usize,
    filter: &'static Filter,
    optional: bool,
    action: ChosenAction,
    chosen: Vec<(PlayerId, DamageSourceRef)>,
    after: After,
}

#[derive(Clone, Debug, Hash)]
enum After {
    Unpaid(&'static [Effect]),
    Paid(&'static [Effect]),
    Sacrifice(Vec<(PlayerId, DamageSourceRef)>),
    CompareTypes(u16),
}

impl Selection {
    pub(super) fn creeping_dread(state: &GameState, res: &Resolution, damage: u16) -> Self {
        let mut players = players_of(PlayerRel::EachPlayer, state, res.controller, res);
        chosen::order_apnap(state, &mut players);
        Self {
            players,
            at: 0,
            filter: &Filter::Any,
            action: ChosenAction::Discard,
            optional: false,
            chosen: Vec::new(),
            after: After::CompareTypes(damage),
        }
    }

    /// Limit the joint action to one choice per player. A further cost or
    /// another instruction in the capture still needs the ordinary loop.
    pub(super) fn new(
        state: &GameState,
        res: &Resolution,
        who: PlayerRel,
        effects: &'static [Effect],
    ) -> Option<Self> {
        let (filter, action, optional, after) = Self::instruction(effects)?;
        let mut players = players_of(who, state, res.controller, res);
        chosen::order_apnap(state, &mut players);
        Some(Self {
            players,
            at: 0,
            filter,
            action,
            optional,
            chosen: Vec::new(),
            after,
        })
    }

    fn instruction(
        effects: &'static [Effect],
    ) -> Option<(&'static Filter, ChosenAction, bool, After)> {
        let [effect] = effects else {
            return None;
        };
        Some(match effect {
            Effect::PlayerMayPayCostThen {
                player: PlayerRel::EventPlayer,
                cost: CostPart::Discard(Filter::Any),
                effect,
            } => (
                &Filter::Any,
                ChosenAction::Discard,
                true,
                After::Paid(std::slice::from_ref(*effect)),
            ),
            Effect::ChooseCardEx {
                chooser: PlayerRel::EventPlayer,
                zone: ChooseZone::Battlefield,
                filter: filter @ Filter::And([Filter::CREATURE, Filter::ControlledByChooser]),
                min: 1,
                max: Amount::Fixed(1),
                reveal_chosen: false,
                movement: ChooseMove::None,
                not_chosen_movement: ChooseMove::None,
                then:
                    [
                        Effect::GainControlAll {
                            filter: Filter::Reference,
                            to: PlayerRel::You,
                        },
                    ],
                for_unchosen: [],
            } => (
                *filter,
                ChosenAction::ChangeControl,
                false,
                After::Unpaid(&[]),
            ),
            Effect::PlayerMayPayCostOr {
                player: PlayerRel::EventPlayer,
                cost: CostPart::Discard(Filter::Any),
                effect:
                    Effect::SacrificeFilter {
                        who: PlayerRel::EventPlayer,
                        filter: sacrifice,
                    },
            } => (
                *sacrifice,
                ChosenAction::Discard,
                true,
                After::Sacrifice(Vec::new()),
            ),
            Effect::PlayerMayPayCostOr {
                player: PlayerRel::EventPlayer,
                cost: CostPart::Sacrifice(filter),
                effect,
            } => (
                *filter,
                ChosenAction::Sacrifice,
                true,
                After::Unpaid(std::slice::from_ref(*effect)),
            ),
            Effect::CaptureAffected {
                first,
                then:
                    [
                        Effect::IfCondition {
                            condition:
                                Condition::AmountCompare {
                                    left: Amount::RememberedCount,
                                    op: AmountCmp::Equal,
                                    right: Amount::Fixed(0),
                                },
                            then,
                            otherwise: [],
                        },
                    ],
            } => match *first {
                [
                    Effect::SacrificeFilter {
                        who: PlayerRel::EventPlayer,
                        filter,
                    },
                ] => (*filter, ChosenAction::Sacrifice, false, After::Unpaid(then)),
                [
                    Effect::DiscardAmountForPlayers {
                        who: PlayerRel::EventPlayer,
                        amount: Amount::Fixed(1),
                    },
                ] => (
                    &Filter::Any,
                    ChosenAction::Discard,
                    false,
                    After::Unpaid(then),
                ),
                _ => return None,
            },
            _ => return None,
        })
    }

    fn options(&self, state: &mut GameState, res: &Resolution, player: PlayerId) -> Vec<ObjectId> {
        if state.has_left(player) {
            return Vec::new();
        }
        if self.action == ChosenAction::ChangeControl {
            return super::wave13a::collect_choose_zone_candidates(
                state,
                res,
                ChooseZone::Battlefield,
                self.filter,
                player,
            )
            .into_iter()
            .map(|(id, _, _)| id)
            .collect();
        }
        if self.action == ChosenAction::Discard {
            return if self.optional {
                super::choices::resolution_cost_options(
                    state,
                    res,
                    player,
                    &CostPart::Discard(&Filter::Any),
                )
            } else {
                state.zones.list(ZoneLocation::Hand(player)).clone()
            };
        }
        if self.optional {
            // A cost reads "you" as its payer. Restore the original
            // sacrifice for a comparison after a pause (Braids).
            let before = state.resolution_remembered.take();
            state.resolution_remembered = res
                .subject
                .remembered_objects
                .clone()
                .map(|cards| (res.source, cards));
            let mut options = super::choices::resolution_cost_options(
                state,
                res,
                player,
                &CostPart::Sacrifice(self.filter),
            );
            state.resolution_remembered = before;
            options.retain(|&id| state.can_be_sacrificed(id, Some(res.controller)));
            return options;
        }
        chosen::sacrifice_options_with_context(
            state,
            player,
            self.filter,
            res.controller,
            res.rule_context(),
        )
    }

    pub(super) fn advance(
        mut self,
        state: &mut GameState,
        res: &mut Resolution,
    ) -> Option<Pending> {
        while let Some(&player) = self.players.get(self.at) {
            let options = self.options(state, res, player);
            if !options.is_empty() {
                let min = u8::from(!self.optional);
                let prompt = match (self.action, self.optional) {
                    (ChosenAction::Discard, true) => ChoicePrompt::CostDiscard,
                    (ChosenAction::Discard, false) => ChoicePrompt::Discard,
                    (_, true) => ChoicePrompt::CostSacrifice,
                    _ => ChoicePrompt::Generic,
                };
                res.awaiting = Some(AwaitingOp::JointChoice(self));
                return Some(Pending::ChooseCards {
                    player,
                    options,
                    min,
                    max: 1,
                    prompt,
                    total: None,
                });
            }
            self.next_player(false);
        }
        if self.action == ChosenAction::ChangeControl {
            let changes: Vec<_> = self
                .held_choices(state)
                .into_iter()
                .filter_map(|pick| Some((pick.object?, res.controller)))
                .collect();
            if !changes.is_empty() {
                super::gain_control(state, &changes);
            }
            return None;
        }
        let paid = if self.action == ChosenAction::Discard {
            self.chosen.retain(|&(p, r)| Self::in_hand(state, p, r));
            let cards: Vec<_> = self.chosen.iter().map(|(p, r)| (r.object, *p)).collect();
            if !self.optional
                && let Some(question) = super::discard::ask_discard_destination(
                    state,
                    res,
                    &cards,
                    super::discard::DiscardThen::Choice {
                        op: Box::new(AwaitingOp::JointChoice(self.clone())),
                        chosen: Vec::new(),
                    },
                )
            {
                return Some(question);
            }
            let paid = self.discard(state, res, &cards);
            if let After::Sacrifice(held) = &self.after {
                chosen::sacrifice_held(state, res, held, res.controller);
                return None;
            }
            paid
        } else {
            chosen::sacrifice_held(state, res, &self.chosen, res.controller)
        };
        self.finish(state, res, &paid)
    }

    // “Sacrifice unless you discard” gives each player one decision.
    // A decline (or an empty hand) still needs that player's sacrifice
    // before the next player chooses. Both moves wait for the last answer.
    fn next_player(&mut self, picked: bool) {
        if matches!(self.after, After::Sacrifice(_)) {
            if self.action == ChosenAction::Discard && !picked {
                self.action = ChosenAction::Sacrifice;
                self.optional = false;
                return;
            }
            self.action = ChosenAction::Discard;
            self.optional = true;
        }
        self.at += 1;
    }

    fn finish(
        mut self,
        state: &mut GameState,
        res: &mut Resolution,
        paid: &[ObjectId],
    ) -> Option<Pending> {
        let on_payment = matches!(self.after, After::Paid(_));
        self.players.retain(|p| {
            !state.has_left(*p)
                && self
                    .chosen
                    .iter()
                    .any(|(player, r)| player == p && paid.contains(&r.object))
                    == on_payment
        });
        if self.players.is_empty() {
            return None;
        }
        let (After::Paid(effects) | After::Unpaid(effects)) = self.after else {
            return None;
        };
        follow_up(state, res, self.players, effects)
    }
}

/// Run a second instruction only for the players to whom it applies.
pub(super) fn follow_up(
    state: &mut GameState,
    res: &mut Resolution,
    mut players: Vec<PlayerId>,
    effects: &'static [Effect],
) -> Option<Pending> {
    if players.is_empty() || effects.is_empty() {
        return None;
    }
    players.reverse();
    if matches!(
        effects,
        [Effect::DiscardAmountForPlayers {
            who: PlayerRel::EventPlayer,
            amount: Amount::Fixed(1)
        }]
    ) {
        return super::discard::next_in_chain(state, res, 1, players, Vec::new(), 0);
    }
    // Use the ordinary repeat frame so nested choices and a player
    // leaving during the follow-up restore the surrounding event.
    let steps = players
        .into_iter()
        .map(wave3_ops::RepeatStep::Player)
        .collect();
    res.subject.repeat_frames.push(wave3_ops::RepeatFrame {
        tail_from_end: res.instructions_left(),
        steps: wave3_ops::RepeatSteps::Items(steps),
        saved_event_object: res.event_object,
        saved_event_identity: res.subject.event_identity(),
        saved_event_player: res.subject.event_player(),
    });
    let op = Effect::RepeatEach {
        domain: RepeatDomain::EachPlayer,
        effects,
    };
    wave3_ops::advance_repeat_frame(state, res, effects, op)
}

impl Selection {
    pub(super) fn resume(
        mut self,
        state: &mut GameState,
        res: &mut Resolution,
        answer: &[ObjectId],
    ) -> Option<Pending> {
        // Library of Leng resumes the whole instruction with the hands
        // already chosen and the replacement answers in the game state.
        let Some(&player) = self.players.get(self.at) else {
            return self.advance(state, res);
        };
        let options = self.options(state, res, player);
        let pick = answer.first().filter(|id| options.contains(id));
        if let Some(&id) = pick {
            if let Some(identity) = state.source_identity(id) {
                if self.action == ChosenAction::Sacrifice
                    && let After::Sacrifice(held) = &mut self.after
                {
                    held.push((player, identity));
                } else {
                    self.chosen.push((player, identity));
                }
            }
            state.journal.record(GameEvent::CardsChosen {
                player,
                cards: vec![id],
                action: self.action,
            });
        } else if !self.optional && !options.is_empty() {
            // A concession may empty the offer and return another legal
            // permanent to the chooser at the same time (CR 800.4a).
            return self.advance(state, res);
        }
        self.next_player(pick.is_some());
        self.advance(state, res)
    }

    pub(super) fn in_hand(state: &GameState, player: PlayerId, pick: DamageSourceRef) -> bool {
        !state.has_left(player)
            && state.source_identity(pick.object) == Some(pick)
            && state
                .zones
                .list(ZoneLocation::Hand(player))
                .contains(&pick.object)
    }

    fn discard(
        &self,
        state: &mut GameState,
        res: &mut Resolution,
        cards: &[(ObjectId, PlayerId)],
    ) -> Vec<ObjectId> {
        let mut paid = Vec::new();
        let mut discarded = Vec::new();
        for &(card, player) in cards {
            if self.optional {
                if crate::engine::cost_wizard::pay(
                    state,
                    player,
                    &CostPart::Discard(&Filter::Any),
                    card,
                )
                .is_err()
                {
                    continue;
                }
            } else {
                if let Some(types) = state.discard_card(
                    card,
                    player,
                    crate::event::Cause::Effect,
                    Some(res.controller),
                ) {
                    discarded.push((
                        player,
                        types.intersection(super::remembered::PAPER_CARD_TYPES),
                    ));
                }
                res.subject.note_captured_players(&[player]);
            }
            paid.push(card);
        }
        if !self.optional {
            state.forget_discard_answers();
        }
        if let After::CompareTypes(damage) = self.after {
            let _ =
                super::wave18b::advance_creeping_dread(state, res, Vec::new(), discarded, damage);
        }
        paid
    }

    pub(super) fn battlefield_picks(&self) -> &[(PlayerId, DamageSourceRef)] {
        if let After::Sacrifice(held) = &self.after {
            held
        } else if self.action == ChosenAction::Discard {
            &[]
        } else {
            &self.chosen
        }
    }

    pub(super) fn held_choices(&self, state: &GameState) -> Vec<super::HeldChoice> {
        let mut held = if let After::Sacrifice(held) = &self.after {
            chosen::held_choices(state, held, ChosenAction::Sacrifice)
        } else if self.action != ChosenAction::Discard {
            return chosen::held_choices(state, &self.chosen, self.action);
        } else {
            Vec::new()
        };
        held.extend(
            self.chosen
                .iter()
                .filter(|&&(p, r)| Self::in_hand(state, p, r))
                .map(|&(player, _)| super::HeldChoice {
                    player,
                    object: None,
                    action: ChosenAction::Discard,
                }),
        );
        held.sort_by_key(|pick| state.apnap_distance(pick.player));
        held
    }
}
