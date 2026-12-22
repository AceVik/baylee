//! Which choices a card asks for while something resolves (CR 608.2d) or as
//! a permanent enters (CR 614.12), and the options of each.
//!
//! A question on the wire is a count of numbered modes about one object
//! (`Pending::ChooseCastMode`). What the numbers stand for is in the card's
//! definition, possibly deep in it: inside an "if", a trigger another
//! permanent was granted, or an ability a copy gained.

use baylee_cards_dsl::{
    AbilityDef, CopyMod, CostPart, Effect, EnterModifier, FaceDef, Modifier, ReplacementRule,
};

use super::words;
use crate::i18n::Lang;

/// The options of one choice, in the order the engine numbers them.
#[derive(Clone, Copy, Debug)]
pub(super) enum Options {
    /// One instruction each: `Effect::ChooseOne`.
    Effects(&'static [Effect]),
    /// One instruction each, and an option keeps its number when another one
    /// is used up: `Effect::ChooseOneRestricted` (CR 700.2i).
    Kept(&'static [Effect]),
    /// The shapes a permanent may enter in: `EnterModifier::ChooseShape`.
    Shapes(&'static [&'static [CopyMod]]),
    /// The words the card prints for them: a Siege's two clans, the sides of
    /// a choice every player makes.
    Labels(&'static [&'static str]),
    /// A cost each, and after them what declining does:
    /// `Effect::PlayerMayPayOneOfCostsOr`.
    Costs(&'static [CostPart], &'static [Effect]),
    /// A number, and every option is its own: `Effect::SecretNumberGuess`.
    Numbers { min: u8, max: u8 },
}

impl Options {
    /// The words of each of the `offered` options, by the number the engine
    /// gives it; `None` when that is not how this choice is numbered, or when
    /// one of its options has no words.
    pub(super) fn words(self, lang: Lang, offered: &[usize]) -> Option<Vec<String>> {
        let whole = |of: usize| offered.iter().copied().eq(0..of);
        match self {
            Self::Effects(options) => {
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
                    .map(|effect| words::of_effect(lang, effect))
                    .collect()
            }
            Self::Kept(options) => offered
                .iter()
                .map(|i| words::of_effect(lang, options.get(*i)?))
                .collect(),
            Self::Shapes(shapes) => {
                whole(shapes.len()).then_some(())?;
                shapes
                    .iter()
                    .map(|shape| words::of_shape(lang, shape))
                    .collect()
            }
            Self::Labels(labels) => {
                whole(labels.len()).then(|| labels.iter().map(ToString::to_string).collect())
            }
            Self::Costs(costs, otherwise) => costs_words(lang, costs, otherwise, offered),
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
/// and the question does not say which it was. Of two costs the one left is
/// one or the other, and is told as that.
fn costs_words(
    lang: Lang,
    costs: &'static [CostPart],
    otherwise: &'static [Effect],
    offered: &[usize],
) -> Option<Vec<String>> {
    let paying: Vec<String> = costs
        .iter()
        .map(|cost| words::of_cost(lang, cost))
        .collect::<Option<_>>()?;
    let mut said = if offered.len() == costs.len() + 1 {
        paying
    } else if let ([first, second], [_, _]) = (paying.as_slice(), offered) {
        vec![format!("{first} / {second}")]
    } else {
        return None;
    };
    said.push(words::of_declining(lang, otherwise));
    offered.iter().copied().eq(0..said.len()).then_some(said)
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

fn in_ability(ability: &'static AbilityDef, asked: &mut Vec<Options>) {
    match ability {
        AbilityDef::Spell { effects, .. }
        | AbilityDef::Activated { effects, .. }
        | AbilityDef::ActivatedConditional { effects, .. }
        | AbilityDef::Loyalty { effects, .. }
        | AbilityDef::Triggered { effects, .. }
        | AbilityDef::SagaChapter { effects, .. } => in_effects(effects, asked),
        AbilityDef::ModalSpell { modes, .. }
        | AbilityDef::Modal { modes, .. }
        | AbilityDef::ModalActivated { modes, .. }
        | AbilityDef::ModalTriggered { modes, .. } => {
            for mode in *modes {
                in_effects(mode.effects, asked);
            }
        }
        AbilityDef::Static(given) => in_modifier(&given.modifier, asked),
        AbilityDef::CopyOnEnter { mods, .. } | AbilityDef::CopyOnEnterUntilEot { mods, .. } => {
            in_copy(mods, asked);
        }
        AbilityDef::Replacement(ReplacementRule::OpeningHandRevealAtFirstUpkeep(effects)) => {
            in_effects(effects, asked);
        }
        _ => {}
    }
}

fn in_effects(effects: &'static [Effect], asked: &mut Vec<Options>) {
    Effect::walk(effects, &mut 0, &mut |effect| match effect {
        Effect::ChooseOne { choices } => asked.push(Options::Effects(choices)),
        Effect::ChooseOneRestricted { choices, .. } => asked.push(Options::Kept(choices)),
        Effect::SecretNumberGuess { min, max, .. } => asked.push(Options::Numbers {
            min: *min,
            max: *max,
        }),
        Effect::PlayersChooseMode(choice) => asked.push(Options::Labels(choice.labels)),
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
        Modifier::GrantActivated { effects, .. }
        | Modifier::GrantTriggered { effects, .. }
        | Modifier::GrantTriggeredUpToOne { effects, .. } => in_effects(effects, asked),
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
