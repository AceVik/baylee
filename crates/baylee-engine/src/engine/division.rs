//! Announcing damage and counter distributions before resolution (CR 601.2d).

use super::{CardLookup, Engine, ObjectId, Pending, PlanKind, PlayerId, SmallVec};
use crate::choice::{NumberPrompt, TargetRef};
use crate::state::GameState;
use crate::text_changes::RuleContext;
use baylee_cards_dsl::{AbilityDef, Amount, CounterKind, DivisionAmount, Effect};

/// What an announced CR 601.2d distribution is dividing across targets.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub(crate) enum DividedKind {
    Damage,
    Counters(CounterKind),
    /// Damage that is prevented. The wire has one question for a share of
    /// damage; what asks it says which of the two it is.
    Prevention,
}

impl DividedKind {
    pub(crate) fn prompt(
        self,
        target: TargetRef,
        index: usize,
        of: usize,
        left: u32,
    ) -> NumberPrompt {
        let index = u8::try_from(index).unwrap_or(u8::MAX);
        let of = u8::try_from(of).unwrap_or(u8::MAX);
        match self {
            Self::Damage | Self::Prevention => NumberPrompt::DivideDamage {
                target,
                index,
                of,
                left,
            },
            Self::Counters(kind) => NumberPrompt::DivideCounters {
                kind,
                target,
                index,
                of,
                left,
            },
        }
    }
}

/// Evaluates the counted total of an announced division, reading departed
/// source LKI (`CR 608.2h`, `CR 603.10a`) for `CountersOnSource` and `SourcePower`.
pub(crate) fn eval_division_amount(
    amount: &Amount,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
    source_version: Option<u32>,
    x: u32,
) -> u32 {
    match amount {
        Amount::CountersOnSource(kind) => state
            .damage_source(context.source, source_version)
            .or_else(|| state.object(context.source))
            .map_or(0, |o| u32::from(o.counters.get(*kind))),
        Amount::SourcePower => state
            .damage_source(context.source, source_version)
            .or_else(|| state.object(context.source))
            .and_then(|o| o.characteristics().power)
            .map_or(0, |p| p.max(0) as u32),
        Amount::SourceToughness => state
            .damage_source(context.source, source_version)
            .or_else(|| state.object(context.source))
            .and_then(|o| o.characteristics().toughness)
            .map_or(0, |t| t.max(0) as u32),
        Amount::Plus { base, offset } => {
            eval_division_amount(base, state, you, context, source_version, x)
                .saturating_add(*offset)
        }
        Amount::SaturatingSub { base, subtract } => {
            eval_division_amount(base, state, you, context, source_version, x)
                .saturating_sub(*subtract)
        }
        _ => crate::eval::amount_with_context(amount, state, you, context, Some(x)),
    }
}

/// The CR 601.2d division `effects` announce, their own or one that stands
/// behind a kicker or a price ([`Effect::announces`]), and its total.
pub(crate) fn effects_divided_spec(
    effects: &[Effect],
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
    source_version: Option<u32>,
    x: u32,
) -> Option<(DividedKind, u32)> {
    let kicked = is_kicked(state, context.source);
    divided_spec_as(effects, kicked, state, you, context, source_version, x)
}

/// [`effects_divided_spec`] of a spell whose kicker is announced and not yet
/// written on the object.
pub(crate) fn divided_spec_as(
    effects: &[Effect],
    kicked: bool,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
    source_version: Option<u32>,
    x: u32,
) -> Option<(DividedKind, u32)> {
    let total = |amount: DivisionAmount| match amount {
        DivisionAmount::Counted(amount) => Some(eval_division_amount(
            amount,
            state,
            you,
            context,
            source_version,
            x,
        )),
        announced => announced.total(x),
    };
    match Effect::announced_division(effects, kicked)? {
        Effect::DealDamageDivided { amount } => Some((DividedKind::Damage, total(*amount)?)),
        Effect::PreventDamageDivided { amount } => Some((DividedKind::Prevention, total(*amount)?)),
        Effect::PutCountersDivided { kind, amount } => Some((
            DividedKind::Counters(*kind),
            eval_division_amount(amount, state, you, context, source_version, x),
        )),
        _ => None,
    }
}

/// What a triggered ability on the stack divides, and among which targets.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct StackDivision {
    pub(crate) kind: DividedKind,
    pub(crate) total: u32,
    /// Among its second targets: "destroy target artifact. Distribute three
    /// +1/+1 counters among up to three other target creatures".
    pub(crate) second: bool,
}

impl StackDivision {
    /// The division `effects` announces: one of its own, or one its second
    /// targets share.
    pub(crate) fn of(
        effects: &[Effect],
        state: &GameState,
        you: PlayerId,
        context: RuleContext,
        source_version: Option<u32>,
        x: u32,
    ) -> Option<Self> {
        let kicked = is_kicked(state, context.source);
        let second = second_division(effects, kicked);
        divided_spec_as(
            second.unwrap_or(effects),
            kicked,
            state,
            you,
            context,
            source_version,
            x,
        )
        .map(|(kind, total)| Self {
            kind,
            total,
            second: second.is_some(),
        })
    }
}

/// The instructions about the second targets, where those share a division and
/// the first ones do not.
fn second_division(effects: &[Effect], kicked: bool) -> Option<&'static [Effect]> {
    if Effect::announced_division(effects, kicked).is_some() {
        return None;
    }
    effects.iter().find_map(|effect| match effect {
        Effect::WithSecondTarget(inner) => {
            Effect::announced_division(inner, kicked).map(|_| *inner)
        }
        _ => None,
    })
}

/// Whether the shares of the division `on_stack` announced are its second
/// targets' ([`StackDivision::second`]). Only a printed trigger has them: a
/// reflexive or delayed one has one requirement, and a spell or an activation
/// divides among its first targets.
pub(crate) fn second_targets_share(state: &GameState, on_stack: ObjectId) -> bool {
    let Some(object) = state.object(on_stack) else {
        return false;
    };
    let Some(loc) = object.ability else {
        return false;
    };
    let abilities = object.own_abilities.as_ref().map_or_else(
        || {
            state
                .object(loc.source)
                .map_or(crate::copiable_abilities::AbilityDefs::EMPTY, |source| {
                    source.printed_abilities(state.bases.as_ref())
                })
        },
        crate::copiable_abilities::AbilityDefs::from,
    );
    matches!(
        abilities.get(loc.index as usize),
        Some(AbilityDef::Triggered { effects, .. })
            if second_division(effects, is_kicked(state, loc.source)).is_some()
    )
}

fn is_kicked(state: &GameState, source: ObjectId) -> bool {
    state
        .object(source)
        .is_some_and(crate::object::GameObject::kicked)
}

impl<L: CardLookup, D: crate::engine::LoopDetection> Engine<L, D> {
    /// Asks how the triggered ability just put on the stack divides its
    /// damage or counters (`CR 601.2d`, `CR 603.3d`).
    pub(crate) fn ask_trigger_division(&mut self) -> bool {
        let Some(top) = self
            .state
            .zones
            .list(crate::zone::ZoneLocation::Stack)
            .last()
            .copied()
        else {
            return false;
        };
        let Some(StackDivision {
            kind,
            total,
            second,
        }) = self.stack_divided_spec(top)
        else {
            return false;
        };
        let Some(obj) = self.state.object(top) else {
            return false;
        };
        let (targets, players) = if second {
            (
                SmallVec::from_slice(obj.second_targets()),
                obj.second_target_players(),
            )
        } else {
            (obj.targets.clone(), obj.target_players)
        };
        let controller = obj.controller;
        let nobody = targets.is_empty() && players.is_empty();
        let state = &mut self.state;
        let on_stack = state.zones.list(crate::zone::ZoneLocation::Stack);
        state.divided.retain(|(id, _)| on_stack.contains(id));
        if nobody || total == 0 {
            return false;
        }
        self.ask_division(controller, top, kind, targets, Vec::new(), total)
    }

    /// The total a reflexive or delayed trigger about to be put on the stack
    /// divides among its targets, if it divides one.
    pub(super) fn synthetic_division(
        &self,
        trigger: &crate::trigger::PendingTrigger,
    ) -> Option<u32> {
        effects_divided_spec(
            trigger.synthetic_effects?,
            &self.state,
            trigger.controller,
            RuleContext {
                source: trigger.source,
                text: crate::text_changes::TextChangeMap::IDENTITY,
                resolved_name: None,
                resolved_subtype: None,
                reference: trigger.event_object,
                event_mana_value: trigger.event_mana_value,
                event_amount: None,
            },
            trigger.source_version,
            0,
        )
        .map(|(_, total)| total)
    }

    /// Asks the next target's share of a trigger division, or assigns the
    /// remainder to the final target and records the division.
    pub(super) fn ask_division(
        &mut self,
        controller: PlayerId,
        on_stack: ObjectId,
        kind: DividedKind,
        targets: SmallVec<[ObjectId; 2]>,
        mut shares: Vec<u32>,
        total: u32,
    ) -> bool {
        // The players it targets come after the objects, in seat order, as
        // they do for a spell and an activation.
        let second = self
            .stack_divided_spec(on_stack)
            .is_some_and(|division| division.second);
        let players: Vec<PlayerId> = self.state.object(on_stack).map_or_default(|obj| {
            if second {
                obj.second_target_players().iter().collect()
            } else {
                obj.target_players.iter().collect()
            }
        });
        let of = targets.len() + players.len();
        let given: u32 = shares.iter().sum();
        let left = total.saturating_sub(given);
        let asked = shares.len();
        if asked + 1 >= of {
            shares.push(left);
            self.state.capture_source_references();
            let division = (0..targets.len())
                .map(|index| {
                    TargetRef::Object(
                        self.state
                            .recorded_target_reference(
                                on_stack,
                                second,
                                u32::try_from(index).expect("target slot"),
                            )
                            .expect("announced target"),
                    )
                })
                .chain(players.into_iter().map(TargetRef::Player))
                .zip(shares)
                .collect();
            self.state.divided.push((on_stack, division));
            return false;
        }
        let after = u32::try_from(of - asked - 1).unwrap_or(u32::MAX);
        let max = left.saturating_sub(after).max(1);
        let target = targets.get(asked).map_or_else(
            || TargetRef::Player(players[asked - targets.len()]),
            |&id| TargetRef::Object(self.state.source_identity(id).expect("announced target")),
        );
        let reason = kind.prompt(target, asked, of, left);
        self.pending_plan = Some(PlanKind::DivideDamage {
            kind,
            on_stack,
            targets,
            shares,
            total,
        });
        self.pending = Pending::ChooseNumber {
            player: controller,
            min: 1,
            max,
            reason,
        };
        self.awaiting_answer = true;
        true
    }

    /// Asks the next share of an activated or loyalty ability's CR 601.2d
    /// division before costs are paid, returning `true` when `Pending` is set.
    pub(crate) fn ask_activation_division(
        &mut self,
        player: PlayerId,
        source: ObjectId,
        ability_index: u32,
        effects: &[Effect],
        targets: SmallVec<[ObjectId; 2]>,
        target_players: Vec<PlayerId>,
    ) -> bool {
        let context = self.ability_rule_context(source, ability_index);
        let source_version = self.state.object(source).map(|o| o.version);
        let x = self.activation_x.unwrap_or(0);
        let Some((kind, total)) =
            effects_divided_spec(effects, &self.state, player, context, source_version, x)
        else {
            return false;
        };
        let mut refs: Vec<TargetRef> = targets
            .iter()
            .filter_map(|&id| self.state.source_identity(id).map(TargetRef::Object))
            .collect();
        refs.extend(target_players.iter().copied().map(TargetRef::Player));
        if let Some(p) = self
            .loyalty_player_choice
            .filter(|p| !target_players.contains(p))
        {
            refs.push(TargetRef::Player(p));
        }
        if refs.is_empty() || total == 0 {
            return false;
        }
        let asked = self.activation_division.len();
        let left = total.saturating_sub(self.activation_division.iter().sum());
        if asked + 1 < refs.len() {
            let reserved = u32::try_from(refs.len() - asked - 1).unwrap_or(u32::MAX);
            let max = left.saturating_sub(reserved).max(1);
            let reason = kind.prompt(refs[asked], asked, refs.len(), left);
            self.pending_plan = Some(PlanKind::DivideActivation {
                source,
                ability_index,
                targets,
                target_players,
            });
            self.pending = Pending::ChooseNumber {
                player,
                min: 1,
                max,
                reason,
            };
            self.awaiting_answer = true;
            return true;
        }
        if asked < refs.len() {
            self.activation_division.push(left);
        }
        false
    }

    /// Writes any announced `activation_division` shares onto `state.divided`
    /// for the stack ability `on_stack`.
    pub(crate) fn record_activation_division(
        &mut self,
        on_stack: ObjectId,
        target_players: &[PlayerId],
    ) {
        let shares = std::mem::take(&mut self.activation_division);
        if shares.is_empty() {
            return;
        }
        let on_stack_list = self.state.zones.list(crate::zone::ZoneLocation::Stack);
        self.state
            .divided
            .retain(|(id, _)| on_stack_list.contains(id));
        self.state.capture_source_references();
        let obj_len = self.state.object(on_stack).map_or(0, |o| o.targets.len());
        let mut refs: Vec<TargetRef> = (0..obj_len)
            .filter_map(|i| {
                self.state
                    .recorded_target_reference(on_stack, false, u32::try_from(i).ok()?)
                    .map(TargetRef::Object)
            })
            .collect();
        refs.extend(target_players.iter().copied().map(TargetRef::Player));
        if let Some(chosen) = self
            .state
            .object(on_stack)
            .and_then(|o| o.chosen_player)
            .filter(|p| !target_players.contains(p))
        {
            refs.push(TargetRef::Player(chosen));
        }
        let division: Vec<(TargetRef, u32)> = refs.into_iter().zip(shares).collect();
        if !division.is_empty() {
            self.state.divided.push((on_stack, division));
        }
    }
}
