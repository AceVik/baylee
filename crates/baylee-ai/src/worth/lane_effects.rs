//! What it is worth to end a turn or a combat phase, to give another player
//! an instruction, and to have a named permanent connive.

use super::{Aim, Evaluation, HeuristicAgent, Phase, PlayerView, PublicObject, ZoneRef, hurt};
use baylee_cards_dsl::{
    Amount, AnyPlayerCost, Effect, MoveSubject, PlayerRel, ReselectedAttackers, TargetSpec,
};
use baylee_core::ids::{Defender, ObjectId};
use baylee_view::AttackerView;
use std::ops::ControlFlow;

/// Whether something good happens to a permanent or card when its last time
/// counter goes: a suspended card is cast (CR 702.62a), and what entered for
/// its impending cost becomes the creature it is printed as (CR 702.176a).
fn waited_for(o: &PublicObject) -> bool {
    use baylee_core::types::TypeSet;
    let printed = || {
        o.rules
            .and_then(|r| baylee_cards::by_index(r.card))
            .is_some_and(|def| def.faces[0].types.contains(TypeSet::CREATURE))
    };
    o.suspended || (!o.types.contains(TypeSet::CREATURE) && printed())
}

impl HeuristicAgent {
    /// What an effect of this module is worth, where `None` is a use of it
    /// the view cannot say anything about; any other effect goes on to the
    /// caller's own rows.
    pub(super) fn lane_effects_worth(
        &self,
        view: &PlayerView,
        effect: &Effect,
        evaluation: &mut Evaluation<'_>,
    ) -> ControlFlow<Option<i64>> {
        ControlFlow::Break(match effect {
            Effect::EndTheTurn => Some(self.end_worth(view, evaluation, true)),
            // What turns over at night is not something the view says.
            Effect::BecomeDayOrNight(_) => Some(0),
            Effect::Conjure(what) => self.conjure_worth(view, what, evaluation),
            // The best of what is on offer is what this seat will take.
            Effect::ChooseCardType { choices, .. } => choices
                .iter()
                .filter_map(|choice| {
                    self.effects_worth(
                        view,
                        evaluation.origin,
                        std::slice::from_ref(choice),
                        evaluation.aim,
                        0,
                    )
                })
                .max(),
            // One upkeep nearer or further for each clock of this seat's.
            Effect::TimeTravel => Some(
                150 * i64::try_from(
                    view.battlefield
                        .iter()
                        .chain(view.exile.iter().flatten())
                        .filter(|o| {
                            o.controller == view.seat
                                && o.counters.iter().any(|c| {
                                    c.kind == baylee_view::CounterKind::Time && c.count > 0
                                })
                        })
                        .count(),
                )
                .unwrap_or(0),
            ),
            Effect::EndCombatPhase => Some(self.end_worth(view, evaluation, false)),
            Effect::AsPlayer { who, effects } => {
                self.as_player_worth(view, *who, effects, evaluation)
            }
            Effect::ConniveObject { amount, target } => {
                self.connive_worth(view, *amount, *target, evaluation)
            }
            Effect::BecomeUnprepared { target } => self.unprepared_worth(view, *target, evaluation),
            Effect::PermanentsToOwners { filter } => view
                .battlefield
                .iter()
                .filter(|o| o.owner != o.controller)
                .try_fold(0, |sum, o| {
                    let source = Some(evaluation.origin.id);
                    if !self.filter_matches(filter, view, o, ZoneRef::Battlefield, source)? {
                        return Some(sum);
                    }
                    let worth = 2 * Self::permanent_worth(view, o);
                    Some(if o.owner == view.seat {
                        sum + worth
                    } else if o.controller == view.seat {
                        sum - worth
                    } else {
                        sum
                    })
                }),
            Effect::Airbend { what } => self.airbend_worth(view, *what, evaluation),
            Effect::GainControlOfSpell { .. } => Some(match evaluation.aim {
                Aim::Object(id) => view.stack.iter().find(|o| o.id == id).map_or(0, |spell| {
                    let card = 2 * (200 + i64::from(spell.mana_value) * 100);
                    if self.hostile(spell.controller, view.seat) {
                        card
                    } else {
                        0
                    }
                }),
                _ => 0,
            }),
            // What each side gives is on the board; for a turn only, what
            // comes over is worth what it can attack for.
            Effect::TradeAll(traded) => view.battlefield.iter().try_fold(0, |sum, o| {
                let source = Some(evaluation.origin.id);
                if !self.filter_matches(traded.filter, view, o, ZoneRef::Battlefield, source)? {
                    return Some(sum);
                }
                let worth = Self::permanent_worth(view, o)
                    / if traded.duration == baylee_cards_dsl::Duration::Indefinitely {
                        1
                    } else {
                        3
                    };
                Some(if o.controller == view.seat {
                    sum - worth
                } else if self.hostile(o.controller, view.seat) {
                    sum + worth
                } else {
                    sum
                })
            }),
            Effect::ExchangeControlWithSpell { .. } => {
                // The spell the trigger is about is the one on the stack
                // under it.
                let given = view
                    .object(evaluation.origin.id)
                    .map_or(0, |o| Self::permanent_worth(view, o));
                let taken = view
                    .stack
                    .iter()
                    .rev()
                    .find(|o| self.hostile(o.controller, view.seat))
                    .map_or(0, |spell| 2 * (200 + i64::from(spell.mana_value) * 100));
                Some(taken - given)
            }
            Effect::ExchangeLifeWithSource { player, toughness } => {
                self.exchange_worth(view, *player, *toughness, evaluation)
            }
            Effect::ReselectAttacked { creatures, .. } => Some(
                view.combat
                    .attackers
                    .iter()
                    .filter(|attacker| match creatures {
                        ReselectedAttackers::Targets => {
                            matches!(evaluation.aim, Aim::Object(id) if id == attacker.creature)
                        }
                        ReselectedAttackers::This => attacker.creature == evaluation.origin.id,
                        ReselectedAttackers::All(_) => true,
                    })
                    .map(|attacker| self.sent_elsewhere(view, attacker))
                    .sum(),
            ),
            _ => return ControlFlow::Continue(()),
        })
    }

    /// A new card: one in hand is a card drawn, one in the library a draw
    /// that comes later, and one on the battlefield is worth its price.
    fn conjure_worth(
        &self,
        view: &PlayerView,
        what: &baylee_cards_dsl::Conjure,
        evaluation: &Evaluation<'_>,
    ) -> Option<i64> {
        use baylee_cards_dsl::ConjureTo;
        let count = match what.to {
            ConjureTo::AttachedToEach(filter) => {
                let source = Some(evaluation.origin.id);
                view.battlefield.iter().try_fold(0_i64, |sum, o| {
                    self.filter_matches(filter, view, o, ZoneRef::Battlefield, source)
                        .map(|host| sum + i64::from(host))
                })?
            }
            _ => self.count(
                view,
                evaluation.origin,
                what.count,
                evaluation.aim,
                evaluation.x,
            )?,
        };
        let one = match what.to {
            ConjureTo::Hand => 300,
            ConjureTo::Library => 60,
            ConjureTo::Battlefield | ConjureTo::AttachedToEach(_) => what
                .cards
                .iter()
                .filter_map(|&card| baylee_cards::by_index(card))
                .map(|def| 150 + 100 * i64::from(def.faces[0].mana_cost.cmc()))
                .min()?,
        };
        Some(count.max(0).saturating_mul(one))
    }

    /// CR 701.12g: what the player's life total moves by, towards or away
    /// from this seat's good. What the creature becomes is left out.
    fn exchange_worth(
        &self,
        view: &PlayerView,
        player: PlayerRel,
        toughness: bool,
        evaluation: &Evaluation<'_>,
    ) -> Option<i64> {
        let source = view.object(evaluation.origin.id)?;
        let value = i64::from(if toughness {
            source.toughness?
        } else {
            source.power?
        });
        let player = *self.players(view, player, evaluation.aim)?.first()?;
        let moved = value - i64::from(view.seat(player)?.life);
        Some(match (self.hostile(player, view.seat), moved < 0) {
            (true, true) => hurt(view, player, -moved),
            (true, false) => -moved * 20,
            (false, true) => -hurt(view, player, -moved),
            (false, false) => moved * 20,
        })
    }

    /// CR 701.65a: its owner may cast it again, for {2}, so it is a bounce
    /// that costs a card's owner less, and a token's controller everything.
    fn airbend_worth(
        &self,
        view: &PlayerView,
        what: MoveSubject,
        evaluation: &Evaluation<'_>,
    ) -> Option<i64> {
        match what {
            MoveSubject::Target(target) => {
                Some(Self::named(view, target, evaluation).map_or(0, |o| self.bounce(view, o)))
            }
            MoveSubject::SourceAndTargets(target) => {
                let source = evaluation.origin.object;
                let named = Self::named(view, target, evaluation);
                Some(
                    source
                        .into_iter()
                        .chain(named)
                        .map(|o| self.bounce(view, o))
                        .sum(),
                )
            }
            MoveSubject::AllInZone { filter, .. } => {
                let source = Some(evaluation.origin.id);
                view.battlefield.iter().try_fold(0, |sum, o| {
                    let hit = self.filter_matches(filter, view, o, ZoneRef::Battlefield, source)?;
                    Some(if hit { sum + self.bounce(view, o) } else { sum })
                })
            }
        }
    }

    /// What it saves this seat to have `attacker` attack somebody else.
    fn sent_elsewhere(&self, view: &PlayerView, attacker: &AttackerView) -> i64 {
        let me = view.seat;
        let Some(creature) = view.object(attacker.creature) else {
            return 0;
        };
        let at_me = match attacker.defending {
            Defender::Player(player) => player == me,
            Defender::Planeswalker(id) | Defender::Battle(id) => {
                view.object(id).is_some_and(|o| o.controller == me)
            }
        };
        let somebody_else = view.seats.iter().any(|seat| {
            seat.player != me && !seat.has_lost() && self.hostile(seat.player, creature.controller)
        });
        if at_me && somebody_else {
            hurt(view, me, i64::from(creature.power.unwrap_or(0)).max(0))
        } else {
            0
        }
    }

    /// The answers to the two card questions of [`Effect::ReselectAttacked`].
    /// Which creature: the worst of those coming here, as long as there is
    /// somebody else for it, and otherwise none. Which of a player's
    /// permanents: the one it attacks, so that nothing changes by accident,
    /// and otherwise the player.
    pub(crate) fn reselected(
        &self,
        view: &PlayerView,
        options: &[ObjectId],
        effects: &[Effect],
    ) -> Option<Vec<ObjectId>> {
        effects
            .iter()
            .any(|effect| matches!(effect, Effect::ReselectAttacked { .. }))
            .then(|| {
                let attackers = &view.combat.attackers;
                let creature = attackers
                    .iter()
                    .filter(|attacker| options.contains(&attacker.creature))
                    .map(|attacker| (self.sent_elsewhere(view, attacker), attacker.creature))
                    .filter(|&(saved, _)| saved > 0)
                    .max_by_key(|&(saved, creature)| (saved, std::cmp::Reverse(creature)))
                    .map(|(_, creature)| creature);
                let attacked = options.iter().copied().find(|&option| {
                    attackers.iter().any(|attacker| {
                        matches!(
                            attacker.defending,
                            Defender::Planeswalker(id) | Defender::Battle(id) if id == option
                        )
                    })
                });
                creature.or(attacked).into_iter().collect()
            })
    }

    /// CR 725: the stack goes to exile, the attack stops, and with `turn`
    /// the player whose turn it is loses what was left of it.
    fn end_worth(&self, view: &PlayerView, evaluation: &Evaluation<'_>, turn: bool) -> i64 {
        let me = view.seat;
        if !turn && view.phase != Phase::Combat {
            return 0;
        }
        let stacked: i64 = view
            .stack
            .iter()
            .filter(|o| o.id != evaluation.origin.id)
            .map(|o| {
                let worth = 200 + i64::from(o.mana_value) * 100;
                if self.hostile(o.controller, me) {
                    worth + self.aimed_at_this_seat(view, o)
                } else {
                    -worth
                }
            })
            .sum();
        let attack: i64 = view
            .combat
            .attackers
            .iter()
            .filter(|attacker| !attacker.blocked)
            .filter_map(|attacker| {
                let Defender::Player(attacked) = attacker.defending else {
                    return None;
                };
                let power = i64::from(view.object(attacker.creature)?.power?).max(0);
                let lost = hurt(view, attacked, power);
                Some(if self.hostile(attacked, me) {
                    -lost
                } else {
                    lost
                })
            })
            .sum();
        let rest = match view.phase {
            _ if !turn => 0,
            Phase::Beginning | Phase::FirstMain => 500,
            Phase::Combat => 250,
            Phase::SecondMain => 150,
            Phase::Ending => 0,
        };
        let rest = if self.hostile(view.active, me) {
            rest
        } else {
            -rest
        };
        stacked + attack + rest
    }

    /// What an instruction is worth to this seat when `who` carries it out:
    /// as much as it would be here, for or against.
    fn as_player_worth(
        &self,
        view: &PlayerView,
        who: PlayerRel,
        effects: &[Effect],
        evaluation: &mut Evaluation<'_>,
    ) -> Option<i64> {
        let players = self.players(view, who, evaluation.aim)?;
        let worth = self.effects_worth_in(view, effects, evaluation)?;
        Some(
            players
                .iter()
                .map(|&player| {
                    if self.hostile(player, view.seat) {
                        -worth
                    } else {
                        worth
                    }
                })
                .sum(),
        )
    }

    /// The card type whose instructions do this seat the most good, where
    /// the choice is one of [`Effect::ChooseCardType`]. A type the view says
    /// nothing about loses to one it does.
    pub(crate) fn card_type_worth_most(
        &self,
        view: &PlayerView,
        options: &[baylee_core::types::TypeSet],
        context: &baylee_engine::engine::DecisionContext<'_>,
    ) -> Option<baylee_core::types::TypeSet> {
        let Some(Effect::ChooseCardType { types, choices }) = context.effects.first() else {
            return None;
        };
        let origin = super::Origin::of(view, context.source?);
        types
            .iter()
            .zip(choices.iter())
            .filter(|(offered, _)| options.contains(offered))
            .filter_map(|(offered, choice)| {
                self.effects_worth(view, origin, std::slice::from_ref(choice), Aim::Source, 0)
                    .map(|worth| (worth, *offered))
            })
            .fold(None, |best: Option<(i64, _)>, next| match best {
                Some(best) if best.0 >= next.0 => Some(best),
                _ => Some(next),
            })
            .filter(|(worth, _)| *worth > 0)
            .map(|(_, offered)| offered)
    }

    /// The answer to either question of a time travel, and `None` to any
    /// other: a clock on something this seat wants to keep runs longer, and
    /// one on something it is waiting for runs shorter.
    pub(crate) fn time_travels(
        view: &PlayerView,
        options: &[ObjectId],
        prompt: baylee_engine::choice::ChoicePrompt,
        context: &baylee_engine::engine::DecisionContext<'_>,
    ) -> Option<Vec<ObjectId>> {
        use baylee_engine::choice::ChoicePrompt;
        let sooner = match prompt {
            ChoicePrompt::TappedForCounters {
                kind: baylee_cards_dsl::CounterKind::Time,
            } => false,
            ChoicePrompt::CostRemoveCounter => true,
            _ => return None,
        };
        if !context
            .effects
            .iter()
            .any(|effect| matches!(effect, Effect::TimeTravel))
        {
            return None;
        }
        Some(
            options
                .iter()
                .copied()
                .filter(|&id| view.object(id).is_some_and(|o| waited_for(o) == sooner))
                .collect(),
        )
    }

    /// Whether this seat pays what "any player may": the price against what
    /// is lost when somebody does, the permanent or the spell the ability is
    /// about. `None` where paying does something else, or nothing.
    pub(crate) fn pays_any_player_cost(
        &self,
        view: &PlayerView,
        context: &baylee_engine::engine::DecisionContext<'_>,
    ) -> Option<bool> {
        let (cost, effects) = context.effects.iter().find_map(|effect| match *effect {
            Effect::AnyPlayerMayPayCost {
                cost,
                on_payment: true,
                effects,
            } => Some((cost, effects)),
            _ => None,
        })?;
        if !effects.iter().any(|effect| {
            matches!(
                effect,
                Effect::SacrificeSelf | Effect::CounterEventSpellOrAbility
            )
        }) {
            return None;
        }
        let cost = if let AnyPlayerCost::OfOpponents(&of_opponents) = cost {
            of_opponents
        } else {
            cost
        };
        let price = match cost {
            AnyPlayerCost::DamageToYou(n) | AnyPlayerCost::PayLife(n) => {
                hurt(view, view.seat, i64::from(n))
            }
            AnyPlayerCost::Discard(n) => i64::from(n) * 150,
            _ => return None,
        };
        let lost = context.source.and_then(|id| view.object(id))?;
        Some(self.hostile(lost.controller, view.seat) && crate::tactics::material(lost) > price)
    }

    /// The permanent an instruction names, as the view shows it.
    fn named<'v>(
        view: &'v PlayerView,
        target: TargetSpec,
        evaluation: &Evaluation<'v>,
    ) -> Option<&'v PublicObject> {
        match target {
            TargetSpec::EventObject => evaluation.event_object.and_then(|id| view.object(id)),
            TargetSpec::ThisObject => evaluation.origin.object,
            _ => match evaluation.aim {
                Aim::Object(id) => view.object(id),
                _ => evaluation
                    .origin
                    .object
                    .and_then(|source| source.attached_to)
                    .and_then(|host| view.object(host)),
            },
        }
    }

    /// A card seen and a card thrown away, and now and then a counter. A
    /// permanent the view cannot name is taken for this seat's own, which it
    /// is on every card that says "you may have it connive".
    fn connive_worth(
        &self,
        view: &PlayerView,
        amount: Amount,
        target: TargetSpec,
        evaluation: &Evaluation<'_>,
    ) -> Option<i64> {
        let n = self.count(
            view,
            evaluation.origin,
            amount,
            evaluation.aim,
            evaluation.x,
        )?;
        let worth = n.max(0) * 120;
        let hostile = Self::named(view, target, evaluation)
            .is_some_and(|o| self.hostile(o.controller, view.seat));
        Some(if hostile { -worth } else { worth })
    }

    /// A prepared spell is a card in hand its controller loses.
    #[allow(clippy::unnecessary_wraps)] // every row of the table is an Option
    fn unprepared_worth(
        &self,
        view: &PlayerView,
        target: TargetSpec,
        evaluation: &Evaluation<'_>,
    ) -> Option<i64> {
        Some(
            Self::named(view, target, evaluation)
                .filter(|o| o.prepared_spell.is_some())
                .map_or(0, |o| {
                    if self.hostile(o.controller, view.seat) {
                        200
                    } else {
                        -200
                    }
                }),
        )
    }
}
