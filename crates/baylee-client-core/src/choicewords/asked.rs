//! Which choices a card asks for while something resolves (CR 608.2d) or as
//! a permanent enters (CR 614.12), and the options of each.
//!
//! A question on the wire is a count of numbered modes about one object
//! (`Pending::ChooseCastMode`). What the numbers stand for is in the card's
//! definition, possibly deep in it: inside an "if", a trigger another
//! permanent was granted, or an ability a copy gained.

use baylee_cards_dsl::effect::MultiPlayerChoice;
use baylee_cards_dsl::{
    AbilityDef, CopyMod, CostPart, DrawInstead, Effect, EnterModifier, FaceDef, Filter, Modifier,
    ReplacementRule, SearchDest, TargetReq,
};
use baylee_core::ids::PlayerId;
use baylee_view::{PlayerView, PublicObject};

use super::sides;
use super::words::{self, Onto};
use crate::i18n::Lang;

/// The options of one choice, in the order the engine numbers them.
#[derive(Clone, Copy, Debug)]
pub(super) enum Options {
    /// One instruction each: `Effect::ChooseOne`.
    Effects(&'static [Effect], Onto),
    /// One instruction each, and an option keeps its number when another one
    /// is used up: `Effect::ChooseOneRestricted` (CR 700.2i).
    Kept(&'static [Effect], Onto),
    /// The shapes a permanent may enter in: `EnterModifier::ChooseShape`.
    Shapes(&'static [&'static [CopyMod]]),
    /// The sides the card names as it enters: a Siege's two clans.
    Labels(&'static [&'static str]),
    /// The sides of a choice every player makes: `Effect::PlayersChooseMode`.
    Sides(&'static MultiPlayerChoice),
    /// A cost each, and after them what declining does:
    /// `Effect::PlayerMayPayOneOfCostsOr`.
    Costs(&'static [CostPart], &'static [Effect]),
    /// A number, and every option is its own: `Effect::SecretNumberGuess`.
    Numbers { min: u8, max: u8 },
}

impl Options {
    /// The words of each of the `offered` options, by the number the engine
    /// gives it; `None` when that is not how this choice is numbered, or when
    /// one of its options has no words. `view` is what the asked seat sees,
    /// and tells which of two costs was left out.
    pub(super) fn words(
        self,
        lang: Lang,
        offered: &[usize],
        view: Option<&PlayerView>,
    ) -> Option<Vec<String>> {
        let whole = |of: usize| offered.iter().copied().eq(0..of);
        match self {
            Self::Effects(options, onto) => {
                let shown: Vec<&'static Effect> = if whole(options.len()) {
                    options.iter().collect()
                } else {
                    // An untap of a source that is gone or untapped already
                    // is not offered, and the rest is numbered anew
                    // (Forsaken Crossroads).
                    let left: Vec<_> = options
                        .iter()
                        .filter(|effect| !matches!(effect, Effect::UntapSelf))
                        .collect();
                    whole(left.len()).then_some(left)?
                };
                shown
                    .into_iter()
                    .map(|effect| words::of_effect(lang, effect, onto))
                    .collect()
            }
            Self::Kept(options, onto) => offered
                .iter()
                .map(|i| words::of_effect(lang, options.get(*i)?, onto))
                .collect(),
            Self::Shapes(shapes) => {
                whole(shapes.len()).then_some(())?;
                shapes
                    .iter()
                    .map(|shape| words::of_shape(lang, shape))
                    .collect()
            }
            Self::Labels(labels) => {
                whole(labels.len()).then_some(())?;
                labels
                    .iter()
                    .map(|label| sides::named(lang, label))
                    .collect()
            }
            Self::Sides(choice) => {
                whole(choice.labels.len()).then_some(())?;
                offered
                    .iter()
                    .map(|at| sides::chosen(lang, choice, *at))
                    .collect()
            }
            Self::Costs(costs, otherwise) => costs_words(lang, costs, otherwise, offered, view),
            Self::Numbers { min, max } => offered
                .iter()
                .map(|n| {
                    (usize::from(min)..=usize::from(max))
                        .contains(n)
                        .then(|| n.to_string())
                })
                .collect(),
        }
    }
}

/// The words of paying one of `costs`, and last of paying none.
///
/// A cost the player cannot pay is not offered and the rest is numbered anew,
/// and the question does not say which it was. Where the table shows that one
/// of two is out of reach, the row names the other; where it does not, the
/// row names both.
fn costs_words(
    lang: Lang,
    costs: &'static [CostPart],
    otherwise: &'static [Effect],
    offered: &[usize],
    view: Option<&PlayerView>,
) -> Option<Vec<String>> {
    let paying: Vec<String> = costs
        .iter()
        .map(|cost| words::of_cost(lang, cost))
        .collect::<Option<_>>()?;
    let mut said = if offered.len() == costs.len() + 1 {
        paying
    } else if let ([first, second], [_, _]) = (paying.as_slice(), offered) {
        let gone = |at: usize| view.is_some_and(|view| out_of_reach(view, &costs[at]));
        vec![match (gone(0), gone(1)) {
            (true, false) => second.clone(),
            (false, true) => first.clone(),
            _ => format!("{first} / {second}"),
        }]
    } else {
        return None;
    };
    said.push(words::of_declining(lang, otherwise)?);
    offered.iter().copied().eq(0..said.len()).then_some(said)
}

/// Whether the player who is asked cannot pay `cost`, as far as the table
/// shows it. False is "perhaps": a permanent that may not be sacrificed
/// looks like any other.
fn out_of_reach(view: &PlayerView, cost: &CostPart) -> bool {
    let payer = crate::decision::resource_player(view);
    match cost {
        // CR 119.4: only a player with that much life may pay it.
        CostPart::PayLife(life) => view
            .seat(payer)
            .is_some_and(|seat| seat.life < i32::from(*life)),
        // A hand this seat plays from without seeing it is not an empty one.
        CostPart::Discard(_) => {
            let known = payer == view.seat
                || view
                    .controlled_hands
                    .iter()
                    .any(|hand| hand.player == payer);
            known && crate::decision::hand_of(view, payer).is_empty()
        }
        CostPart::Sacrifice(filter) => !view
            .battlefield_of(payer)
            .filter(|object| !object.status.is_phased_out())
            .any(|object| could_match(filter, object, payer)),
        _ => false,
    }
}

/// Whether `object`, which `payer` controls, may be what `filter` asks for:
/// false only where a type or the controller rules it out.
fn could_match(filter: &Filter, object: &PublicObject, payer: PlayerId) -> bool {
    match filter {
        Filter::And(parts) => parts.iter().all(|part| could_match(part, object, payer)),
        Filter::Or(parts) => parts.iter().any(|part| could_match(part, object, payer)),
        Filter::HasType(types) => object.types.intersects(*types),
        Filter::LacksType(types) => !object.types.intersects(*types),
        Filter::ControlledByYou => object.controller == payer,
        _ => true,
    }
}

/// The choices the permanent on `face` asks for as it enters.
pub(super) fn as_it_enters(face: &FaceDef) -> Vec<Options> {
    face.enter_modifiers
        .iter()
        .filter_map(|modifier| match modifier {
            EnterModifier::ChooseShape(shapes) => Some(Options::Shapes(shapes)),
            EnterModifier::ChooseMode(labels) | EnterModifier::EachPlayerChooseMode(labels) => {
                Some(Options::Labels(labels))
            }
            _ => None,
        })
        .collect()
}

/// The choices `ability` asks for while it resolves, and those of every
/// ability it gives something else.
pub(super) fn as_it_resolves(ability: &'static AbilityDef) -> Vec<Options> {
    let mut asked = Vec::new();
    in_ability(ability, &mut asked);
    asked
}

/// Every instruction that carrying `ability` out may be, however deep in it.
pub(super) fn each_instruction(ability: &'static AbilityDef) -> Vec<&'static Effect> {
    let mut found = Vec::new();
    for (effects, _) in instructions(ability) {
        Effect::walk(effects, &mut 0, &mut |effect| found.push(effect));
    }
    found
}

/// What `ability` carries out, and the targets each list is about: one list
/// for each mode of a modal one.
fn instructions(
    ability: &'static AbilityDef,
) -> Vec<(&'static [Effect], Option<&'static TargetReq>)> {
    match ability {
        AbilityDef::Spell {
            effects, targets, ..
        }
        | AbilityDef::Activated {
            effects, targets, ..
        }
        | AbilityDef::ActivatedConditional {
            effects, targets, ..
        }
        | AbilityDef::Loyalty {
            effects, targets, ..
        }
        | AbilityDef::Triggered {
            effects, targets, ..
        }
        | AbilityDef::SagaChapter {
            effects, targets, ..
        } => vec![(effects, targets.as_ref())],
        AbilityDef::ModalSpell { modes, .. }
        | AbilityDef::Modal { modes, .. }
        | AbilityDef::ModalActivated { modes, .. }
        | AbilityDef::ModalTriggered { modes, .. } => modes
            .iter()
            .map(|mode| (mode.effects, mode.targets.as_ref()))
            .collect(),
        _ => Vec::new(),
    }
}

fn in_ability(ability: &'static AbilityDef, asked: &mut Vec<Options>) {
    for (effects, targets) in instructions(ability) {
        in_effects(effects, onto(targets), asked);
    }
    match ability {
        AbilityDef::Static(given) => in_modifier(&given.modifier, asked),
        AbilityDef::CopyOnEnter { mods, .. } | AbilityDef::CopyOnEnterUntilEot { mods, .. } => {
            in_copy(mods, asked);
        }
        AbilityDef::Replacement(ReplacementRule::OpeningHandRevealAtFirstUpkeep(effects)) => {
            in_effects(effects, Onto::Source, asked);
        }
        AbilityDef::Replacement(ReplacementRule::DrawInstead {
            instead: DrawInstead::RevealUntilKind { .. },
            ..
        }) => asked.push(Options::Effects(LAND_OR_NONLAND, Onto::Source)),
        _ => {}
    }
}

/// "Choose land or nonland" of a draw that is replaced (CR 614.11), and what
/// each does, in the order the engine numbers them.
static LAND_OR_NONLAND: &[Effect] = &[
    Effect::RevealUntil {
        filter: &Filter::LAND,
        found: SearchDest::Hand,
    },
    Effect::RevealUntil {
        filter: &Filter::NONLAND,
        found: SearchDest::Hand,
    },
];

/// What `AddCounter` means by "this" in an ability whose first targets are
/// `first`.
fn onto(first: Option<&TargetReq>) -> Onto {
    Onto::of(first.map(|req| &req.spec))
}

fn in_effects(effects: &'static [Effect], onto: Onto, asked: &mut Vec<Options>) {
    Effect::walk(effects, &mut 0, &mut |effect| match effect {
        Effect::ChooseOne { choices } => asked.push(Options::Effects(choices, onto)),
        Effect::ChooseOneRestricted { choices, .. } => asked.push(Options::Kept(choices, onto)),
        Effect::SecretNumberGuess { min, max, .. } => asked.push(Options::Numbers {
            min: *min,
            max: *max,
        }),
        Effect::PlayersChooseMode(choice) => asked.push(Options::Sides(choice)),
        Effect::PlayerMayPayOneOfCostsOr {
            costs, otherwise, ..
        } => asked.push(Options::Costs(costs, otherwise)),
        Effect::ModifyAttached { modifier, .. }
        | Effect::ModifySource { modifier, .. }
        | Effect::ModifyTargets { modifier, .. }
        | Effect::ModifyEvent { modifier, .. }
        | Effect::ModifyFilter { modifier, .. }
        | Effect::CreateContinuousEffect { modifier, .. }
        | Effect::AddTempModifier { modifier, .. }
        | Effect::AddGlobalTempModifier { modifier, .. } => in_modifier(modifier, asked),
        Effect::GraveyardToBattlefieldModified { modifiers, .. }
        | Effect::MoveAndModify { modifiers, .. } => {
            for modifier in *modifiers {
                in_modifier(modifier, asked);
            }
        }
        Effect::CreateEmblem { abilities, .. }
        | Effect::CreateEmblemFor { abilities, .. }
        | Effect::Backup {
            grant_abilities: abilities,
            ..
        } => {
            for ability in *abilities {
                in_ability(ability, asked);
            }
        }
        Effect::CreateTokenCopyOfTarget { mods, .. }
        | Effect::CreateTokenCopyOfSource { mods }
        | Effect::CreateTokenCopyOfEquipped { mods, .. }
        | Effect::CopyTargetSpell { mods }
        | Effect::BecomeCopyOfTarget { mods, .. }
        | Effect::CreateTokenCopiesOfGraveyard { mods, .. }
        | Effect::CreateTokenCopy { mods, .. }
        | Effect::ChooseAndCreateTokenCopy { mods, .. }
        | Effect::BecomeCopy { mods, .. }
        | Effect::CopySpellOrAbility { mods, .. } => in_copy(mods, asked),
        _ => {}
    });
}

fn in_modifier(modifier: &'static Modifier, asked: &mut Vec<Options>) {
    match modifier {
        Modifier::GrantActivated { effects, .. } => in_effects(effects, Onto::Source, asked),
        Modifier::GrantTriggered {
            effects, target, ..
        } => in_effects(effects, Onto::of(target.as_ref()), asked),
        Modifier::GrantTriggeredUpToOne {
            effects, target, ..
        } => in_effects(effects, Onto::of(Some(target)), asked),
        Modifier::GrantActivatedDefinition(ability)
        | Modifier::GrantTriggeredDefinition(ability) => in_ability(ability, asked),
        _ => {}
    }
}

fn in_copy(exceptions: &'static [CopyMod], asked: &mut Vec<Options>) {
    for exception in exceptions {
        if let CopyMod::GrantAbility(ability) = exception {
            in_ability(ability, asked);
        }
    }
}
