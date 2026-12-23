//! What it is worth to end a turn or a combat phase, to give another player
//! an instruction, and to have a named permanent connive.

use super::{Aim, Evaluation, HeuristicAgent, Phase, PlayerView, PublicObject, ZoneRef, hurt};
use baylee_cards_dsl::{Amount, Effect, HiddenCards, PlayerRel, ReselectedAttackers, TargetSpec};
use baylee_core::ids::{Defender, ObjectId};
use baylee_view::AttackerView;
use std::ops::ControlFlow;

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
            // Package d2-5. A card named for the instructions after it, a
            // permanent that comes back attached, one more blocker.
            Effect::TopOfGraveyard { .. } => Some(0),
            Effect::ReturnSourceAttachedAs { .. } => Some(400),
            Effect::JoinBlock { .. } => Some(120),
            // Cards laid aside to be played later, and back in the hand.
            Effect::ExileFaceDown { cards, .. } => Some(match cards {
                HiddenCards::Top { .. } => 60,
                HiddenCards::Hand(_) | HiddenCards::Defined(_) => 0,
            }),
            Effect::MoveLinkedExile { to, .. } => Some(match to {
                ZoneRef::Hand => 150,
                _ => 0,
            }),
            Effect::PutOnTopInAnyOrder { .. }
            | Effect::ToCommandZone { .. }
            | Effect::ShuffleAllIntoLibrary { .. }
            | Effect::LinkExiledToFound
            | Effect::ChoosePlayerForSource { .. } => Some(0),
            // The token or the copy that comes of what was given up.
            Effect::RememberCost { then } => self.effects_worth_in(view, then, evaluation),
            Effect::CreateTokenOfChosen { power, toughness } => {
                self.chosen_token_worth(view, *power, *toughness, evaluation)
            }
            // Each of the seat's creatures takes one of theirs with it.
            Effect::FightPairwise { .. } => Some(300),
            Effect::ExileUntilOtherTargetLeaves => match evaluation.aim {
                Aim::Object(id) => view.object(id).map(|o| self.removal(view, o)),
                _ => None,
            },
            _ => return ControlFlow::Continue(()),
        })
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

    /// One creature token of that size, as the caller values any other.
    fn chosen_token_worth(
        &self,
        view: &PlayerView,
        power: Amount,
        toughness: Amount,
        evaluation: &mut Evaluation<'_>,
    ) -> Option<i64> {
        let size = |amount| {
            self.count(
                view,
                evaluation.origin,
                amount,
                evaluation.aim,
                evaluation.x,
            )
            .map(|n| n.max(0))
        };
        let (power, toughness) = (size(power)?, size(toughness)?);
        if toughness == 0 {
            return Some(0);
        }
        evaluation.created_tokens = evaluation.created_tokens.saturating_add(1);
        Some(150 + power * 110 + toughness * 30)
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
