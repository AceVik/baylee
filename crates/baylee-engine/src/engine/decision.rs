//! In-process explanation of the current choice, separate from the wire view.

use super::{Engine, PlanKind};
use crate::choice::CastModeKind;
use crate::state::CardLookup;
use baylee_cards_dsl::{AbilityDef, CopyMod, CostPart, Effect};
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_core::mana::ManaCost;

/// Rules context for an agent's current answer. Borrowed, never serialized.
/// It describes the selected mode, including copied and triggered abilities;
/// trying to infer this from the last permanent played loses that information.
#[derive(Clone, Copy, Debug, Default)]
#[allow(clippy::struct_excessive_bools)] // facts of one announcement, each read alone
pub struct DecisionContext<'a> {
    /// The player whose own announcement this context explains: the caster
    /// while a cast is announced (CR 601.2), the activator or the trigger's
    /// controller while its targets are chosen (CR 602.2b, 603.3d), the
    /// controller of a permanent that chooses as it enters. `None` while a
    /// spell or ability resolves: the context then explains an object on the
    /// stack, which every player sees, to whichever player it asks.
    ///
    /// The context is told only to the seat that answers for this player
    /// (`DecisionNote`, CR 724.1), so a question another seat answers in the
    /// middle of an announcement is not explained with it.
    pub actor: Option<PlayerId>,
    /// The object whose spell or ability is asking.
    pub source: Option<ObjectId>,
    /// Captured printed rules, including copies and a chosen back face.
    pub printed: Option<crate::object::PrintedFace>,
    /// Exact clause provenance within a composed list, including token text
    /// and abilities supplied by a copy exception.
    pub provenance: Option<crate::copiable_abilities::AbilityProvenance>,
    /// Printed ability and mode responsible for this decision.
    pub ability_index: Option<u32>,
    /// Selected modal branch, if any.
    pub mode: Option<usize>,
    /// A non-modal spell is explained by its whole face, not one ability sentence.
    pub whole_spell: bool,
    /// The selected effects, rather than every mode the card could have used.
    pub effects: &'a [Effect],
    /// Mana cost before substituting X, when the choice belongs to a cast.
    pub cost: Option<ManaCost>,
    /// Selected casting route, including miracle's later mana opportunity.
    pub cast_mode: Option<CastModeKind>,
    /// An alternative cost applied to the selected route. Madness keeps the
    /// ordinary mode in `cast_mode`, so modal casts retain their own meaning.
    pub alternative_cost: Option<CastModeKind>,
    /// Whether X also costs life (for example Toxic Deluge).
    pub life_x: bool,
    /// X already announced for targeting and resolution.
    pub x: u32,
    /// The greatest X its targets have a use for: the distinct targets there
    /// are where the spell wants X of them, and the X that reaches them all
    /// where it wants a number counted from X ("up to twice X").
    pub x_targets: Option<u32>,
    /// Whether the target question being asked is for the **second**
    /// instance of the word "target" — what an effect names as
    /// [`baylee_cards_dsl::TargetSlot::Second`].
    ///
    /// The same effects explain both questions, and they mean opposite
    /// things to them: Bridgeworks Battle pumps its first target and fights
    /// its second, so an agent reading "this spell is beneficial" for both
    /// would decline to name any creature it is meant to fight.
    pub second_instance: bool,
    /// What the first instance already chose, while the second is asked; or
    /// while the first is, the targets of its group that are named already,
    /// where they stand in a relation and are asked for one at a time.
    pub first_targets: &'a [ObjectId],
    /// What the copy changes, while the question is which object the
    /// source enters as a copy of (CR 707.2, asked before it enters by CR
    /// 614.12a); `None` for every other question.
    ///
    /// The clone's choice arrives as a target question with nothing behind
    /// it: copying is an `AbilityDef`, not an `Effect`, so `effects` is empty
    /// and the source was not named either. An agent reading only those fell
    /// back to taking an opponent's permanent — Phyrexian Metamorph copied a
    /// Llanowar Elves over its own controller's Serra Angel (#227).
    pub copying: Option<&'static [CopyMod]>,
    /// What an offer of other tokens than those about to be created comes to
    /// (`ReplacementRule::MayCreateTokensInstead`), where that is the
    /// question.
    pub tokens_instead: Option<&'a crate::resolve::token_offer::OfferedTokens>,
    /// Live sources for an optional mana payment, lent by the host to the
    /// in-process agent answering for the payer. Never serialized.
    pub optional_mana_offer: Option<&'a crate::choice::LegalActions>,
    /// Triggering event object on the active resolution (e.g. entering creature
    /// for Graft's `Effect::MoveCounterToEvent`), if any.
    pub event_object: Option<ObjectId>,
    /// Whether the spell being cast was announced as kicked (CR 601.2b), for
    /// effects that divide another amount then (`Effect::announced_division`).
    pub kicked: bool,
}

/// Effects of the chosen ability or mode. An unknown ability stays unknown:
/// what a printed ability asks with, read the way [`Engine::decision_context`]
/// reads it, for a seat that rebuilds the context from a [`super::DecisionNote`].
#[must_use]
pub fn ability_effects(ability: &AbilityDef, mode: Option<usize>) -> &'static [Effect] {
    match ability {
        AbilityDef::Spell { effects, .. }
        | AbilityDef::Activated { effects, .. }
        | AbilityDef::ActivatedConditional { effects, .. }
        | AbilityDef::Triggered { effects, .. }
        | AbilityDef::SagaChapter { effects, .. }
        | AbilityDef::Loyalty { effects, .. } => effects,
        AbilityDef::ModalSpell { modes, .. }
        | AbilityDef::Modal { modes, .. }
        | AbilityDef::ModalTriggered { modes, .. }
        | AbilityDef::ModalActivated { modes, .. } => {
            mode.and_then(|i| modes.get(i)).map_or(&[], |m| m.effects)
        }
        _ => &[],
    }
}

/// Effects explaining a third-target question (`third_targets` /
/// [`baylee_cards_dsl::TargetSlot::Third`]): unwraps `Effect::WithThirdTarget`
/// or isolates the single `TargetSlot::Third` instruction so downstream AI
/// readers score only what acts on the third target.
fn third_target_effects(effects: &[Effect]) -> &[Effect] {
    use baylee_cards_dsl::{TargetSlot, TargetSpec};
    const TAP: &[Effect] = &[Effect::TapTarget];
    const UNTAP: &[Effect] = &[Effect::UntapTarget];
    const DESTROY: &[Effect] = &[Effect::Destroy {
        target: TargetSpec::Object(&baylee_cards_dsl::Filter::Any),
        no_regen: false,
    }];
    const ATTACH: &[Effect] = &[Effect::AttachSlot {
        object: TargetSlot::This,
        to: TargetSlot::First,
        optional: false,
    }];
    let mut all_fallback: &[Effect] = &[];
    for effect in effects {
        match effect {
            Effect::WithThirdTarget(inner) => return inner,
            Effect::WithAllTargets(inner) if all_fallback.is_empty() => {
                all_fallback = inner;
            }
            Effect::WithSecondTarget(..) | Effect::WithAllTargets(..) => {}
            Effect::PumpTargetSlot {
                slot: TargetSlot::Third,
                ..
            } => return std::slice::from_ref(effect),
            Effect::TapTargetSlot(TargetSlot::Third) => return TAP,
            Effect::UntapTargetSlot(TargetSlot::Third) => return UNTAP,
            Effect::DestroyTargetSlots { targets, .. } if targets.contains(&TargetSlot::Third) => {
                return DESTROY;
            }
            Effect::AttachSlot {
                to: TargetSlot::Third,
                ..
            } => return ATTACH,
            _ => {
                let (then, otherwise) = effect.branches();
                let from_then = third_target_effects(then);
                if !from_then.is_empty() {
                    return from_then;
                }
                let from_else = third_target_effects(otherwise);
                if !from_else.is_empty() {
                    return from_else;
                }
            }
        }
    }
    all_fallback
}

/// Which of several chosen modes a cast is asking about: the mode owning the
/// `clause_idx` target clause (`CR 700.2c`), and otherwise the first chosen.
fn asked_mode(
    def: &baylee_cards_dsl::CardDef,
    face: usize,
    set: u8,
    clause_idx: Option<usize>,
) -> Option<usize> {
    let abilities = def.abilities_for_face(face);
    if let Some(&(mode, _, _)) =
        crate::casting::modal_target_clauses(abilities, set).get(clause_idx.unwrap_or(0))
    {
        return Some(mode);
    }
    abilities.iter().find_map(|a| {
        let (modes, ..) = a.modal_spell()?;
        crate::casting::chosen_modes(modes, set)
            .next()
            .map(|(i, _)| i)
    })
}

fn asked_repeated_mode(
    def: &baylee_cards_dsl::CardDef,
    face: usize,
    packed: u32,
    clause_idx: Option<usize>,
) -> Option<usize> {
    let abilities = def.abilities_for_face(face);
    if let Some(&(mode, _, _)) = crate::casting::repeated_modal_target_clauses(abilities, packed)
        .get(clause_idx.unwrap_or(0))
    {
        return Some(mode);
    }
    abilities.iter().find_map(|a| {
        let (modes, ..) = a.modal_spell()?;
        crate::casting::chosen_repeated_modes(modes, packed)
            .next()
            .map(|(i, _)| i)
    })
}

impl<L: CardLookup, D: crate::engine::LoopDetection> Engine<L, D> {
    /// Explains a pending choice to an in-process controller. This is not a
    /// player request endpoint and contains no library or opposing hand.
    #[must_use]
    #[allow(clippy::too_many_lines)] // one arm per plan that names an ability
    pub fn decision_context(&self) -> DecisionContext<'_> {
        let context = self.asked_context();
        match self.related_chosen() {
            Some(chosen) if !context.second_instance => DecisionContext {
                first_targets: chosen,
                ..context
            },
            _ => context,
        }
    }

    /// [`Self::decision_context`], less the targets of the group being asked
    /// for that are named already.
    #[allow(clippy::too_many_lines)]
    fn asked_context(&self) -> DecisionContext<'_> {
        if let Some(wizard) = &self.cast_wizard {
            // A commander's owner asked in the middle of another player's
            // cast (CR 903.9b, `WizardStage::CommanderCost`) is not told the
            // caster's announcement: the card may still be in the caster's
            // hand. Only the caster's side is explained with it.
            if self.pending.asked().is_some_and(|asked| {
                matches!(
                    self.pending,
                    crate::choice::Pending::YesNo {
                        prompt: crate::choice::YesNoPrompt::CommanderReplace { .. },
                        ..
                    }
                ) && !self.may_inspect_private(asked, wizard.player)
            }) {
                return DecisionContext::default();
            }
            return self.wizard_context(wizard);
        }
        if matches!(self.pending, crate::choice::Pending::Priority { .. })
            && let Some(window) = &self.mana_window
        {
            match &window.suspended {
                super::PaymentContinuation::Miracle { wizard, .. } => {
                    return self.wizard_context(wizard);
                }
                super::PaymentContinuation::Activation(payment) => {
                    return self.activation_payment_context(window.player, payment);
                }
                _ => {}
            }
        }
        let controller = |id: ObjectId| self.state.object(id).map(|o| o.controller);
        if let Some((source, copying)) = self.state.entries.copying() {
            return DecisionContext {
                actor: controller(source),
                source: Some(source),
                copying: Some(copying),
                ..DecisionContext::default()
            };
        }
        if let Some((source, actor)) = self.state.entries.choosing_player() {
            return DecisionContext {
                actor: Some(actor),
                source: Some(source),
                printed: self
                    .state
                    .object(source)
                    .and_then(crate::object::GameObject::printed_face),
                ..DecisionContext::default()
            };
        }
        if let Some(PlanKind::CopyOnEnter { object, .. }) = &self.pending_plan {
            return DecisionContext {
                actor: controller(*object),
                source: Some(*object),
                copying: self.copy_on_enter(*object).map(|(_, mods)| mods),
                ..DecisionContext::default()
            };
        }
        if let Some(PlanKind::SpellEnding { spell }) = &self.pending_plan {
            return DecisionContext {
                actor: controller(*spell),
                source: Some(*spell),
                ..DecisionContext::default()
            };
        }
        if let Some(
            PlanKind::SyntheticTriggerTarget { trigger, .. }
            | PlanKind::ChooseSyntheticTriggerGroup { trigger },
        ) = &self.pending_plan
        {
            let printed = trigger
                .abilities
                .as_ref()
                .and_then(|list| list.origin(trigger.ability_index as usize).origin)
                .and_then(crate::object::AbilityOrigin::printed)
                .or_else(|| {
                    self.state
                        .object(trigger.source)
                        .and_then(crate::object::GameObject::printed_face)
                });
            return DecisionContext {
                actor: Some(trigger.controller),
                source: Some(trigger.source),
                printed,
                ability_index: Some(trigger.ability_index),
                effects: trigger.synthetic_effects.unwrap_or(&[]),
                ..DecisionContext::default()
            };
        }
        let mut first: &[ObjectId] = &[];
        let handle = match &self.pending_plan {
            Some(
                PlanKind::ActivateAbilitySecondTargets {
                    source,
                    ability_index,
                    targets,
                    ..
                }
                | PlanKind::ActivateAbilityThirdTargets {
                    source,
                    ability_index,
                    targets,
                    ..
                }
                | PlanKind::ChooseActivationSecondGroup {
                    source,
                    ability_index,
                    targets,
                    ..
                }
                | PlanKind::ChooseActivationThirdGroup {
                    source,
                    ability_index,
                    targets,
                    ..
                }
                | PlanKind::PayActivationCounterObject {
                    source,
                    ability_index,
                    targets,
                    ..
                }
                | PlanKind::PayActivationCounterKind {
                    source,
                    ability_index,
                    targets,
                    ..
                }
                | PlanKind::DivideActivation {
                    source,
                    ability_index,
                    targets,
                    ..
                },
            ) => {
                first = targets;
                Some((
                    *source,
                    *ability_index,
                    self.activation_mode_index(*source, *ability_index)
                        .map(usize::from),
                ))
            }
            Some(
                PlanKind::ActivateAbility {
                    source,
                    ability_index,
                }
                | PlanKind::ModalActivation {
                    source,
                    ability_index,
                }
                | PlanKind::LoyaltyPlayer {
                    source,
                    ability_index,
                }
                | PlanKind::ChooseActivationX {
                    source,
                    ability_index,
                }
                | PlanKind::ChooseActivationGraveyard {
                    source,
                    ability_index,
                }
                | PlanKind::ChoosePhyrexianLife {
                    source,
                    ability_index,
                }
                | PlanKind::ChooseActivationCostBranch {
                    source,
                    ability_index,
                },
            ) => Some((
                *source,
                *ability_index,
                self.activation_mode_index(*source, *ability_index)
                    .map(usize::from),
            )),
            // A price only its own words explain: how many symbols the cards
            // exiled for it must have.
            Some(PlanKind::PayActivationCost {
                source,
                ability_index,
                ..
            }) if self.state.object(*source).is_some_and(|object| {
                object
                    .printed_ability_list(&self.lookup)
                    .abilities
                    .get(*ability_index as usize)
                    .is_some_and(|ability| match ability {
                        AbilityDef::Activated { cost, .. }
                        | AbilityDef::ActivatedConditional { cost, .. } => cost
                            .parts
                            .iter()
                            .any(|part| matches!(part, CostPart::ExileForSymbols { .. })),
                        _ => false,
                    })
            }) =>
            {
                Some((*source, *ability_index, None))
            }
            Some(
                PlanKind::Trigger {
                    source,
                    ability_index,
                    mode,
                    ..
                }
                | PlanKind::ChooseTriggerTargetGroup {
                    source,
                    ability_index,
                    mode,
                },
            ) => Some((*source, *ability_index, mode.map(usize::from))),
            // Which of its modes: a face may print more than one ability to
            // choose several modes of.
            Some(PlanKind::ModalTrigger {
                source,
                ability_index,
            }) if self
                .trigger_queue
                .front()
                .and_then(|t| {
                    self.trigger_abilities(t)
                        .get(*ability_index as usize)?
                        .several_trigger_modes()
                })
                .is_some() =>
            {
                Some((*source, *ability_index, None))
            }
            // The trigger is on the stack already, its first instance chosen:
            // the ability it asks for is the one its stack object names, and
            // the first targets are shown beside the second question as an
            // activation's are. A division is asked the same way, of the
            // targets it divides among.
            Some(
                PlanKind::TriggerSecondTarget { on_stack, .. }
                | PlanKind::ChooseTriggerSecondGroup { on_stack }
                | PlanKind::TriggerThirdTarget { on_stack, .. }
                | PlanKind::ChooseTriggerThirdGroup { on_stack }
                | PlanKind::DivideDamage { on_stack, .. },
            ) => self.state.object(*on_stack).and_then(|o| {
                first = &o.targets;
                o.ability
                    .map(|loc| (loc.source, loc.index, o.announced_modes().map(usize::from)))
            }),
            _ => None,
        };
        // Whose activation or trigger it is: a trigger's controller, and the
        // activator, who answers unless an opponent was named to choose the
        // targets (`activation_target_choice`).
        let actor = match &self.pending_plan {
            Some(
                PlanKind::Trigger { .. }
                | PlanKind::ChooseTriggerTargetGroup { .. }
                | PlanKind::ModalTrigger { .. },
            ) => self.trigger_queue.front().map(|t| t.controller),
            Some(
                PlanKind::TriggerSecondTarget { on_stack, .. }
                | PlanKind::ChooseTriggerSecondGroup { on_stack }
                | PlanKind::TriggerThirdTarget { on_stack, .. }
                | PlanKind::ChooseTriggerThirdGroup { on_stack }
                | PlanKind::DivideDamage { on_stack, .. },
            ) => controller(*on_stack),
            _ => self
                .activation_target_choice
                .controller
                .or_else(|| self.pending.asked()),
        };
        if let Some((source, index, mode)) = handle {
            let is_second = matches!(
                self.pending_plan,
                Some(
                    PlanKind::ActivateAbilitySecondTargets { .. }
                        | PlanKind::ChooseActivationSecondGroup { .. }
                        | PlanKind::TriggerSecondTarget { .. }
                        | PlanKind::ChooseTriggerSecondGroup { .. }
                )
            );
            let is_third = matches!(
                self.pending_plan,
                Some(
                    PlanKind::ActivateAbilityThirdTargets { .. }
                        | PlanKind::ChooseActivationThirdGroup { .. }
                        | PlanKind::TriggerThirdTarget { .. }
                        | PlanKind::ChooseTriggerThirdGroup { .. }
                )
            );
            if let Some(grant) = self.granted_definition(source, index) {
                let effects = if is_third {
                    third_target_effects(grant.effects)
                } else {
                    grant.effects
                };
                return DecisionContext {
                    actor,
                    source: Some(source),
                    printed: grant
                        .provenance
                        .and_then(|p| p.origin)
                        .and_then(crate::object::AbilityOrigin::printed),
                    provenance: grant.provenance,
                    ability_index: Some(grant.provenance.map_or(index, |p| p.index)),
                    effects,
                    x: self.activation_x.unwrap_or(0),
                    second_instance: is_second || is_third,
                    first_targets: first,
                    ..DecisionContext::default()
                };
            }
            let captured = match self.pending_plan {
                Some(PlanKind::Trigger { .. } | PlanKind::ChooseTriggerTargetGroup { .. }) => {
                    self.trigger_queue.front().and_then(|t| t.abilities.clone())
                }
                Some(
                    PlanKind::TriggerSecondTarget { on_stack, .. }
                    | PlanKind::ChooseTriggerSecondGroup { on_stack }
                    | PlanKind::TriggerThirdTarget { on_stack, .. }
                    | PlanKind::ChooseTriggerThirdGroup { on_stack }
                    | PlanKind::DivideDamage { on_stack, .. },
                ) => self
                    .state
                    .object(on_stack)
                    .map(|object| object.printed_ability_list(&self.lookup)),
                _ => self
                    .activating_abilities
                    .clone()
                    .filter(|(id, _)| *id == source)
                    .map(|(_, list)| list),
            };
            let list = captured.or_else(|| {
                self.state
                    .object(source)
                    .map(|o| o.printed_ability_list(&self.lookup))
            });
            let provenance = list.as_ref().map(|list| list.origin(index as usize));
            // An ability that chose several modes asks for the targets of
            // each in turn: which mode this question belongs to.
            let nth = if is_third { 2 } else { usize::from(is_second) };
            let asking = list
                .as_ref()
                .and_then(|list| list.abilities.get(index as usize))
                .and_then(|ability| {
                    let set = mode.and_then(|set| u8::try_from(set).ok());
                    crate::trigger_modes::mode_asking(ability, set, nth)
                });
            let mode = asking.map_or(mode, |(mode, _)| Some(mode));
            let is_third = is_third && asking.is_none();
            let is_second = asking.map_or(is_second, |(_, second)| second);
            if asking.is_some() && !is_second {
                first = &[];
            }
            let base_effects = list
                .and_then(|list| list.abilities.get(index as usize))
                .map_or(&[][..], |a| ability_effects(a, mode));
            return DecisionContext {
                actor,
                source: Some(source),
                printed: provenance
                    .and_then(|origin| origin.origin)
                    .and_then(crate::object::AbilityOrigin::printed),
                provenance,
                ability_index: Some(provenance.map_or(index, |origin| origin.index)),
                mode,
                effects: if is_third {
                    third_target_effects(base_effects)
                } else {
                    base_effects
                },
                x: self.activation_x.unwrap_or(0),
                second_instance: is_second || is_third,
                first_targets: first,
                ..DecisionContext::default()
            };
        }
        if let Some(offer) = crate::resolve::token_offer::asking(&self.state) {
            let provenance = offer.provenance;
            return DecisionContext {
                actor: Some(offer.player),
                source: Some(offer.source),
                printed: provenance
                    .and_then(|origin| origin.origin)
                    .and_then(crate::object::AbilityOrigin::printed)
                    .or_else(|| {
                        let source = self.state.object(offer.source);
                        source.and_then(crate::object::GameObject::printed_face)
                    }),
                provenance,
                ability_index: provenance.map(|origin| origin.index),
                copying: offer.chooses.then_some(&[]),
                tokens_instead: Some(offer.tokens),
                ..DecisionContext::default()
            };
        }
        self.resolution
            .as_ref()
            .map_or_else(DecisionContext::default, |res| {
                let stack = self.state.object(res.on_stack);
                // Of several modes the one that is being carried out.
                let mode = stack
                    .and_then(|o| o.mode_index)
                    .or_else(|| res.subject.mode())
                    .map(usize::from);
                let provenance = stack.and_then(|object| {
                    let index = object.ability?.index;
                    crate::effects::granted_definition(&self.state, index)
                        .and_then(|grant| grant.provenance)
                        .or_else(|| {
                            Some(
                                object
                                    .printed_ability_list(&self.lookup)
                                    .origin(index as usize),
                            )
                        })
                });
                DecisionContext {
                    source: Some(res.source),
                    printed: provenance
                        .and_then(|origin| origin.origin)
                        .and_then(crate::object::AbilityOrigin::printed)
                        .or_else(|| {
                            stack
                                .filter(|object| object.ability.is_none())
                                .and_then(crate::object::GameObject::printed_face)
                        }),
                    provenance,
                    ability_index: provenance.map(|origin| origin.index),
                    mode,
                    whole_spell: stack.is_some_and(|o| o.ability.is_none()) && mode.is_none(),
                    effects: res.effects.get(res.pc..).unwrap_or_default(),
                    x: res.x.unwrap_or(0),
                    event_object: res.event_object,
                    ..DecisionContext::default()
                }
            })
    }

    fn wizard_target_clause_info<'a>(
        &'a self,
        def: &baylee_cards_dsl::CardDef,
        face: usize,
        wizard: &'a super::cast_wizard::CastWizard,
        second_stage: bool,
    ) -> (Option<usize>, bool, &'a [ObjectId]) {
        let target_clause = match wizard.stage {
            super::cast_wizard::WizardStage::Targets
            | super::cast_wizard::WizardStage::ChoosePlayer => Some(0_usize),
            super::cast_wizard::WizardStage::SecondTargets => Some(1_usize),
            super::cast_wizard::WizardStage::ExtraTargets => Some(2 + wizard.extra_targets.len()),
            _ => None,
        };
        let several = matches!(
            wizard.option,
            Some(CastModeKind::Modes(_) | CastModeKind::RepeatedModes(_))
        );
        let modal_clause = target_clause.and_then(|idx| self.wizard_modal_clause(wizard, idx));
        let mode = match wizard.option {
            Some(CastModeKind::Mode(i)) => Some(i),
            Some(CastModeKind::Modes(set)) => asked_mode(def, face, set, target_clause),
            Some(CastModeKind::RepeatedModes(packed)) => {
                asked_repeated_mode(def, face, packed, target_clause)
            }
            _ => None,
        };
        let second_instance = if several {
            modal_clause.is_some_and(|(_, is_second, _)| is_second)
        } else {
            second_stage
        };
        let first_targets = if several {
            match (target_clause, second_instance) {
                (Some(idx), true) => wizard.clause_first_targets(idx).2,
                _ => &[],
            }
        } else {
            &wizard.targets
        };
        (mode, second_instance, first_targets)
    }

    /// [`Self::decision_context`] while a cast is being announced.
    #[allow(clippy::too_many_lines)]
    fn wizard_context<'a>(
        &'a self,
        wizard: &'a super::cast_wizard::CastWizard,
    ) -> DecisionContext<'a> {
        let Some(def) = self
            .state
            .object(wizard.card)
            .and_then(|o| o.card)
            .and_then(|c| self.lookup.card(c.index))
        else {
            return DecisionContext::default();
        };
        let second_stage = wizard.stage == super::cast_wizard::WizardStage::SecondTargets;
        let face = wizard_context_face(def, wizard, second_stage);
        let (mode, second_instance, first_targets) =
            self.wizard_target_clause_info(def, face, wizard, second_stage);
        let third_instance = wizard.stage == super::cast_wizard::WizardStage::ExtraTargets
            && wizard.extra_targets.is_empty()
            && !matches!(
                wizard.option,
                Some(
                    CastModeKind::Modes(_)
                        | CastModeKind::RepeatedModes(_)
                        | CastModeKind::Mode(_)
                        | CastModeKind::Fused
                )
            )
            && self.wizard_third_target_req(wizard).is_some();
        let base_effects = def
            .abilities_for_face(face)
            .iter()
            .find(|a| matches!(a, AbilityDef::Spell { .. }) || a.modal_spell().is_some())
            .map_or(&[][..], |a| ability_effects(a, mode));
        DecisionContext {
            actor: Some(wizard.player),
            source: Some(wizard.card),
            provenance: None,
            printed: u8::try_from(face)
                .ok()
                .and_then(|face| crate::object::PrintedFace::new(def.index, face)),
            ability_index: def
                .abilities_for_face(face)
                .iter()
                .position(|a| matches!(a, AbilityDef::Spell { .. }) || a.modal_spell().is_some())
                .and_then(|i| u32::try_from(i).ok()),
            mode,
            whole_spell: mode.is_none(),
            effects: if third_instance {
                third_target_effects(base_effects)
            } else {
                base_effects
            },
            cast_mode: wizard.option,
            alternative_cost: wizard.alternative_cost,
            cost: wizard
                .options
                .iter()
                .find(|o| Some(o.kind) == wizard.announced.or(wizard.option))
                .map(|o| {
                    let mut cost = o.cost;
                    if wizard.kicked
                        && wizard.option != Some(CastModeKind::Kicked)
                        && !matches!(
                            wizard.announced,
                            Some(
                                CastModeKind::EscapeGranted { kicked: true, .. }
                                    | CastModeKind::LibraryTopLife { kicked: true, .. }
                            )
                        )
                        && let Some(f) = def.faces.get(face)
                    {
                        for (idx, add) in f.additional_costs.iter().enumerate() {
                            if wizard.kicked_mask == 0
                                || (idx < 8 && (wizard.kicked_mask & (1_u8 << idx)) != 0)
                            {
                                cost = cost.combine(&add.mana);
                            }
                        }
                    }
                    if wizard.offspring
                        && let Some(offspring) = def.faces.get(face).and_then(|f| f.offspring)
                    {
                        cost = cost.combine(&offspring.mana);
                    }
                    if wizard.squad > 0
                        && let Some(squad) = def.faces.get(face).and_then(|f| f.squad)
                    {
                        cost = cost.combine_n(&squad.mana, u32::from(wizard.squad));
                    }
                    cost
                }),
            life_x: def
                .faces
                .get(face)
                .is_some_and(|f| f.mandatory_additional_costs.contains(&CostPart::PayLifeX)),
            x: wizard.x,
            x_targets: self
                .announced_target_req(wizard)
                .filter(|req| req.count_is_x || req.counted_bounds().is_some())
                .and_then(|req| {
                    let objects = self.wizard_target_options(wizard, &req.spec).len();
                    let players = crate::eval::target_player_options_from(
                        &self.state,
                        &req.spec,
                        wizard.player,
                        crate::eval::live_context(&self.state, wizard.card),
                    )
                    .len();
                    let offered = u32::try_from(objects + players).unwrap_or(u32::MAX);
                    if req.count_is_x {
                        Some(offered)
                    } else {
                        self.wizard_x_for_targets(wizard, req, offered)
                    }
                }),
            second_instance: second_instance || third_instance,
            first_targets,
            // A clone chooses as it resolves, never while it is being cast.
            copying: None,
            tokens_instead: None,
            optional_mana_offer: None,
            event_object: None,
            kicked: wizard.times_kicked() > 0,
        }
    }
}

fn wizard_context_face(
    def: &baylee_cards_dsl::CardDef,
    wizard: &super::cast_wizard::CastWizard,
    second_stage: bool,
) -> usize {
    if wizard.option == Some(CastModeKind::Fused)
        && second_stage
        && def.abilities_for_face(0).iter().any(|a| {
            matches!(
                a,
                AbilityDef::Spell {
                    targets: Some(_),
                    second_targets: None,
                    ..
                }
            )
        })
        && def.faces.len() > 1
    {
        1
    } else {
        wizard.face_index()
    }
}

#[cfg(test)]
mod provenance_tests {
    use super::*;
    use crate::copiable_abilities::compose;
    use crate::engine::testkit::{Duel, SEED};
    use crate::object::{AbilityList, PrintedFace};
    use baylee_core::generated::index;

    #[test]
    fn decision_uses_captured_clause_provenance_after_the_source_changes_again() {
        let mut engine = Duel::new(SEED, index::FOREST)
            .battlefield(0, &[index::LLANOWAR_ELVES])
            .start();
        let source = *engine
            .state
            .zones
            .list(crate::zone::ZoneLocation::Battlefield)
            .first()
            .unwrap();
        let effigy = baylee_cards::by_index(index::MACHINE_GOD_S_EFFIGY).unwrap();
        let own = AbilityList::from_static(
            effigy.abilities_for_face(0),
            PrintedFace::new(effigy.index, 0),
            None,
        );
        let AbilityDef::CopyOnEnter { mods, .. } = own.abilities[0] else {
            panic!("copy clause");
        };
        let original = engine.state.printed_ability_list(source).unwrap();
        let copied = compose(original, &own, 0, mods, None);
        let captured_effects = ability_effects(copied.abilities.get(1).unwrap(), None);
        engine.activating_abilities = Some((source, copied));
        engine.pending_plan = Some(PlanKind::ActivateAbility {
            source,
            ability_index: 1,
        });
        // The original body now answers with another list; the pending
        // decision still belongs to the ability captured before its cost.
        engine
            .state
            .object_mut(source)
            .unwrap()
            .take_abilities(AbilityList::NONE);
        let context = engine.decision_context();
        assert_eq!(context.printed, PrintedFace::new(effigy.index, 0));
        assert_eq!(context.ability_index, Some(0));
        assert_eq!(context.provenance.unwrap().copy_modifier, Some(2));
        assert_eq!(context.effects, captured_effects);
    }
}
