//! A single visible consequence of the effect currently asking for a
//! target. Resolve only the source and exact printed instruction supplied
//! by the host. A translated sentence, picture or card name never identifies
//! an effect. This is descriptive only and never filters legal options.

use super::{Interaction, Pending, PlayerView, Target};
use baylee_cards::lines;
use baylee_cards_dsl::{
    AbilityDef, Amount, CounterKind, Effect, KeywordSet as K, Modifier, PlayerRel, TargetSlot,
    TargetSpec,
};
use baylee_engine::choice::TargetPrompt;
use baylee_view::{PublicObject, TargetingContext};

/// One application. Further effects, replacement effects and responses
/// may change every outcome here.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Impact {
    /// There is a targeting question, but its effect cannot safely be read.
    Unknown,
    /// Power/toughness, including a possible keyword grant.
    Stats {
        /// Current displayed values.
        before: (i64, i64),
        /// Hypothetical displayed values.
        after: (i64, i64),
        /// Keywords granted by this same instruction.
        granted: u128,
        /// Zero toughness or lethal marked damage.
        lethal: bool,
    },
    /// Damage to a creature, player, planeswalker or battle.
    Damage {
        /// Damage before prevention.
        amount: i64,
        /// Remaining toughness, life, loyalty or defense.
        before: i64,
        /// Same quantity after this hit.
        after: i64,
        /// Likely lethal to a creature, including deathtouch.
        lethal: bool,
    },
    /// A removal or damage event meets a visible defense.
    Protected,
    /// Destroy a permanent.
    Destroy,
    /// Exile a permanent, optionally with life for its controller.
    Exile(Option<i64>),
    /// Return a permanent to its owner's hand.
    Return,
    /// Counter a spell or ability.
    Counter,
    /// Tap a permanent.
    Tap,
    /// Untap a permanent.
    Untap,
}

impl Impact {
    /// None for a different question, an ineligible target, or a target
    /// outside the public battlefield/stack/seat list. No hidden zones.
    #[must_use]
    pub fn read(view: &PlayerView, i: &Interaction, target: Target) -> Option<Self> {
        let Pending::ChooseTargets {
            options,
            player_options,
            reason: TargetPrompt::Targets,
            ..
        } = i.pending()
        else {
            return None;
        };
        if !i.is_mine() {
            return None;
        }
        let context = view.targeting.as_ref()?;
        let effect = instructions(context);
        match target {
            Target::Object(id) if options.contains(&id) => {
                let card = view
                    .battlefield
                    .iter()
                    .chain(&view.stack)
                    .find(|o| o.id == id)?;
                Some(
                    effect
                        .and_then(|effects| object(context, card, effects))
                        .unwrap_or(Self::Unknown),
                )
            }
            Target::Player(player) if player_options.contains(&player) => {
                let before = i64::from(view.seat(player)?.life);
                let Some(
                    [
                        Effect::DealDamage {
                            amount: Amount::Fixed(n),
                            target,
                        },
                    ],
                ) = effect
                else {
                    return Some(Self::Unknown);
                };
                if !matches!(
                    target,
                    TargetSpec::AnyTarget
                        | TargetSpec::AnyOpponent
                        | TargetSpec::AnyPlayer
                        | TargetSpec::PlayerOrObject(_)
                        | TargetSpec::OpponentOrObject(_)
                ) || context.source.keywords & K::INFECT.union(K::LIFELINK).bits() != 0
                {
                    return Some(Self::Unknown);
                }
                let amount = i64::from(*n);
                Some(Self::Damage {
                    amount,
                    before,
                    after: before - amount,
                    lethal: false,
                })
            }
            _ => None,
        }
    }

    /// Whether a creature or permanent is likely to be destroyed.
    #[must_use]
    pub const fn lethal(self) -> bool {
        matches!(
            self,
            Self::Destroy | Self::Damage { lethal: true, .. } | Self::Stats { lethal: true, .. }
        )
    }
}

fn instructions(context: &TargetingContext) -> Option<&'static [Effect]> {
    let source = &context.source;
    if source.status.is_face_down() || !source.word_changes.is_empty() || context.second {
        return None;
    }
    // The host may deliberately omit rules for a hidden grantor, even
    // where the source's own face is public. Do not fall back to its print.
    let rules = source.rules?;
    let face = usize::from(rules.face);
    let card = baylee_cards::by_index(rules.card)?;
    card.faces.get(face)?;
    let abilities = card.abilities_for_face(face);
    let exact = |line: lines::AbilityLine| {
        context.text.is_some_and(|text| {
            text.face == rules.face && text.line == line.line && text.of == line.of
        })
    };
    let mut hits = abilities
        .iter()
        .enumerate()
        .filter_map(|(index, ability)| {
            let printed = || {
                lines::ability_line(rules.card, face, u32::try_from(index).ok()?)
                    .filter(|line| exact(*line))
            };
            match ability {
                AbilityDef::Spell {
                    effects,
                    targets: Some(_),
                    second_targets: None,
                    third_targets: None,
                    condition: None,
                } if context.whole_spell => Some(*effects),
                AbilityDef::Activated {
                    effects,
                    targets: Some(_),
                    second_targets: None,
                    third_targets: None,
                    ..
                }
                | AbilityDef::Triggered {
                    effects,
                    targets: Some(_),
                    second_targets: None,
                    third_targets: None,
                    condition: None,
                    ..
                }
                | AbilityDef::Loyalty {
                    effects,
                    targets: Some(_),
                    second_targets: None,
                    third_targets: None,
                    ..
                } if !context.whole_spell && printed().is_some() => Some(*effects),
                _ => None,
            }
        })
        .chain(
            lines::face_modes(abilities)
                .iter()
                .enumerate()
                .filter_map(|(index, mode)| {
                    (!context.whole_spell
                        && mode.targets.is_some()
                        && mode.second_targets.is_none()
                        && lines::mode_line(rules.card, face, index).is_some_and(exact))
                    .then_some(mode.effects)
                }),
        );
    let first = hits.next()?;
    hits.next().is_none().then_some(first)
}

fn fixed(amount: Amount) -> Option<i64> {
    match amount {
        Amount::Fixed(n) => Some(i64::from(n)),
        Amount::Negated(&Amount::Fixed(n)) => Some(-i64::from(n)),
        _ => None,
    }
}

fn stat_change(card: &PublicObject, effects: &[Effect]) -> Option<Impact> {
    let indestructible = card.keywords & K::INDESTRUCTIBLE.bits() != 0;
    let stats = |p: i64, t: i64, keywords: K| {
        let before = (i64::from(card.power?), i64::from(card.toughness?));
        let after = (before.0 + p, before.1 + t);
        let lethal = after.1 <= 0
            || (after.1 <= i64::from(card.damage)
                && !indestructible
                && !keywords.contains(K::INDESTRUCTIBLE));
        Some(Impact::Stats {
            before,
            after,
            granted: keywords.bits(),
            lethal,
        })
    };
    match effects {
        [
            Effect::PumpTarget {
                power,
                toughness,
                keywords,
                ..
            }
            | Effect::PumpTargetSlot {
                slot: TargetSlot::First,
                power,
                toughness,
                keywords,
                ..
            },
        ] => stats(fixed(*power)?, fixed(*toughness)?, *keywords),
        [
            Effect::ModifyTargets {
                modifier: Modifier::ModifyPT(p, t),
                ..
            },
        ] => stats(i64::from(*p), i64::from(*t), K::EMPTY),
        [
            Effect::ModifyTargets {
                modifier: Modifier::AddKeyword(k),
                ..
            },
        ] => stats(0, 0, *k),
        [
            Effect::AddCounter {
                kind,
                amount: Amount::Fixed(n),
            },
        ] => {
            let (p, t, sign) = match kind {
                CounterKind::Plus { power, toughness } => (*power, *toughness, 1),
                CounterKind::Minus { power, toughness } => (*power, *toughness, -1),
                _ => return None,
            };
            let step = i64::from(*n) * sign;
            stats(i64::from(p) * step, i64::from(t) * step, K::EMPTY)
        }
        _ => None,
    }
}

fn object(context: &TargetingContext, card: &PublicObject, effects: &[Effect]) -> Option<Impact> {
    let indestructible = card.keywords & K::INDESTRUCTIBLE.bits() != 0;
    let shield = card.counter_count(baylee_view::CounterKind::Shield) > 0;
    match effects {
        [
            Effect::DealDamage {
                amount: Amount::Fixed(n),
                target:
                    TargetSpec::Object(_)
                    | TargetSpec::AnyTarget
                    | TargetSpec::OpponentOrObject(_)
                    | TargetSpec::PlayerOrObject(_),
            },
        ] => {
            if shield {
                return Some(Impact::Protected);
            }
            let amount = i64::from(*n);
            let source = context.source.keywords;
            let (before, after, lethal) = if let Some(toughness) = card.toughness {
                let before = i64::from(toughness) - i64::from(card.damage);
                let after = before - amount;
                let zero = source & K::WITHER.union(K::INFECT).bits() != 0
                    && i64::from(toughness) <= amount;
                let touch = amount > 0 && source & K::DEATHTOUCH.bits() != 0;
                (
                    before,
                    after,
                    zero || (!indestructible && (after <= 0 || touch)),
                )
            } else {
                let before = i64::from(card.loyalty.or_else(|| {
                    card.battle_protector
                        .map(|_| card.counter_count(baylee_view::CounterKind::Defense))
                })?);
                (before, (before - amount).max(0), false)
            };
            Some(Impact::Damage {
                amount,
                before,
                after,
                lethal,
            })
        }
        [
            Effect::Destroy {
                target: TargetSpec::Object(_),
                ..
            },
        ] => Some(if indestructible || shield {
            Impact::Protected
        } else {
            Impact::Destroy
        }),
        [
            Effect::Exile {
                target: TargetSpec::Object(_),
            },
        ] => Some(Impact::Exile(None)),
        [
            Effect::Exile {
                target: TargetSpec::Object(_),
            },
            Effect::GainLifeFor {
                who: PlayerRel::ControllerOfTarget,
                amount: Amount::TargetPower,
            },
        ] => Some(Impact::Exile(Some(i64::from(card.power?).max(0)))),
        [
            Effect::ReturnToHand {
                target: TargetSpec::Object(_),
            },
        ] => Some(Impact::Return),
        [
            Effect::CounterTargetSpell
            | Effect::CounterTargetAbility
            | Effect::CounterTargetSpellOrAbility
            | Effect::CounterTargetSpellToExile
            | Effect::CounterTargetSpellTo(_),
        ] => Some(if card.keywords & K::UNCOUNTERABLE.bits() != 0 {
            Impact::Protected
        } else {
            Impact::Counter
        }),
        [Effect::TapTarget | Effect::TapTargetSlot(TargetSlot::First)] => Some(Impact::Tap),
        [Effect::UntapTarget | Effect::UntapTargetSlot(TargetSlot::First)] => Some(Impact::Untap),
        _ => stat_change(card, effects),
    }
}

#[cfg(test)]
mod tests;
