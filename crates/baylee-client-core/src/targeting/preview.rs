//! A single visible consequence of the effect currently asking for a
//! target. Resolve only the source and exact printed instruction supplied
//! by the host. A translated sentence, picture or card name never identifies
//! an effect. This is descriptive only and never filters legal options.

use super::{Interaction, Pending, PlayerView, Target};
use crate::interaction::Pick;
use crate::triggerorder::{TriggerKey, facts};
use baylee_cards::lines;
use baylee_cards_dsl::{
    AbilityDef, Amount, Condition, CounterKind, Effect, KeywordSet as K, Modifier, PlayerRel,
    TargetSlot, TargetSpec, ThisWay,
};
use baylee_core::ids::{AbilityRef, PlayerId, TargetRef};
use baylee_engine::choice::TargetPrompt;
use baylee_view::{PublicObject, StackItem, TargetingContext};

/// How a caller counts an amount the card does not print ("equal to the
/// number of Allies you control"): the table's own reader of filters, over
/// the same public view. `None` for what it cannot count.
pub type Count<'a> = &'a dyn Fn(&Amount) -> Option<i64>;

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
    /// A player loses life: no damage, so nothing prevents it.
    LifeLoss {
        /// How much.
        amount: i64,
        /// Life now.
        before: i64,
        /// Life after this one.
        after: i64,
    },
    /// Destroy a permanent.
    Destroy,
    /// Destroy a permanent and, once it is gone, damage its controller.
    DestroyAndHit(Hit),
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

/// What one trigger, or several, take from one player's life.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Hit {
    /// Whose life.
    pub who: PlayerId,
    /// How much of it.
    pub amount: i64,
    /// Life now.
    pub before: i64,
}

impl Hit {
    /// Life after it.
    #[must_use]
    pub const fn after(self) -> i64 {
        self.before - self.amount
    }

    /// Whether nothing is left (CR 704.5a).
    #[must_use]
    pub const fn kills(self) -> bool {
        self.amount > 0 && self.after() <= 0
    }
}

/// What several triggers together take from the players they hit.
#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct Tally {
    hits: Vec<Hit>,
    /// Permanents one of them already destroys: a second one finds nothing.
    spent: Vec<Target>,
}

impl Tally {
    /// What `me`'s own abilities already on the stack will take, each of
    /// them aimed: the start of every sum, because a run of triggers is
    /// answered before the first of them resolves.
    #[must_use]
    pub fn on_the_stack(view: &PlayerView, me: PlayerId, count: Count<'_>) -> Self {
        let mut tally = Self::default();
        for item in view.stack.iter().filter(|item| item.controller == me) {
            let Some(StackItem::Ability {
                source,
                ability: Some(ability),
                ..
            }) = item.stack_item
            else {
                continue;
            };
            let Some(AbilityDef::Triggered { effects, .. }) =
                facts::ability(TriggerKey::Card(ability))
            else {
                continue;
            };
            let [aimed] = item.targets[..] else {
                continue;
            };
            let target = match aimed {
                TargetRef::Object(object) => Target::Object(object.object),
                TargetRef::Player(player) => Target::Player(player),
            };
            let keywords = view.object(source).map_or(0, |o| o.keywords);
            if let Some(impact) = Impact::of(view, keywords, effects, target, count) {
                tally.add(impact, target);
            }
        }
        tally
    }

    /// Adds the picks of a draft.
    #[must_use]
    pub fn with(
        mut self,
        view: &PlayerView,
        i: &Interaction,
        picks: &[Pick],
        count: Count<'_>,
    ) -> Self {
        for pick in picks {
            let target = Target::from(*pick);
            if let Some(impact) = Impact::read(view, i, target, count) {
                self.add(impact, target);
            }
        }
        self
    }

    fn add(&mut self, impact: Impact, target: Target) {
        if matches!(impact, Impact::Destroy | Impact::DestroyAndHit(_)) {
            if self.spent.contains(&target) {
                return;
            }
            self.spent.push(target);
        }
        let Some(hit) = impact.hit(target) else {
            return;
        };
        match self.hits.iter_mut().find(|h| h.who == hit.who) {
            Some(sum) => sum.amount += hit.amount,
            None => self.hits.push(hit),
        }
    }

    /// Every player who loses life, in the order they are first hit.
    #[must_use]
    pub fn hits(&self) -> &[Hit] {
        &self.hits
    }

    /// What one player loses.
    #[must_use]
    pub fn of(&self, who: PlayerId) -> Option<Hit> {
        self.hits.iter().find(|h| h.who == who).copied()
    }

    /// Whether one of them already destroys this target.
    #[must_use]
    pub fn is_spent(&self, target: Target) -> bool {
        self.spent.contains(&target)
    }
}

impl Impact {
    /// None for a different question, an ineligible target, or a target
    /// outside the public battlefield/stack/seat list. No hidden zones.
    #[must_use]
    pub fn read(
        view: &PlayerView,
        i: &Interaction,
        target: Target,
        count: Count<'_>,
    ) -> Option<Self> {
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
        if !match target {
            Target::Object(id) => options.contains(&id),
            Target::Player(player) => player_options.contains(&player),
        } {
            return None;
        }
        let context = view.targeting.as_ref()?;
        let effects = instructions(context).unwrap_or_default();
        Self::of(view, context.source.keywords, effects, target, count)
    }

    /// What these instructions do to a target, from a source with these
    /// keywords. [`Self::Unknown`] where they cannot be read, and `None`
    /// where the table does not show the target.
    fn of(
        view: &PlayerView,
        keywords: u128,
        effects: &'static [Effect],
        target: Target,
        count: Count<'_>,
    ) -> Option<Self> {
        let effects = if_taken(effects);
        let read = match target {
            Target::Object(id) => {
                let card = view
                    .battlefield
                    .iter()
                    .chain(&view.stack)
                    .find(|o| o.id == id)?;
                object(view, keywords, card, effects, count)
            }
            Target::Player(player) => {
                on_player(i64::from(view.seat(player)?.life), keywords, effects, count)
            }
        };
        Some(read.unwrap_or(Self::Unknown))
    }

    /// Whether a creature or permanent is likely to be destroyed.
    #[must_use]
    pub const fn lethal(self) -> bool {
        match self {
            Self::Destroy | Self::DestroyAndHit(_) => true,
            Self::Damage { lethal, .. } | Self::Stats { lethal, .. } => lethal,
            Self::LifeLoss { after, .. } => after <= 0,
            _ => false,
        }
    }

    /// Whether a second one does something the first did not: life and
    /// toughness are taken again, an artifact is destroyed only once.
    #[must_use]
    pub const fn adds_up(self) -> bool {
        matches!(
            self,
            Self::Damage { .. } | Self::LifeLoss { .. } | Self::Stats { .. }
        )
    }

    /// What it takes from a player's life when it is aimed at `target`.
    #[must_use]
    pub fn hit(self, target: Target) -> Option<Hit> {
        match (self, target) {
            (Self::DestroyAndHit(hit), _) => Some(hit),
            (
                Self::Damage { amount, before, .. } | Self::LifeLoss { amount, before, .. },
                Target::Player(who),
            ) => Some(Hit {
                who,
                amount,
                before,
            }),
            _ => None,
        }
    }
}

/// The triggered ability asking for its target, as the player's teaching is
/// filed (`triggerorder::TriggerKey`): read off the card, the face and the
/// printed line the host names, never off a name or a translated sentence.
/// `None` for a spell, an activated ability, and wherever two abilities
/// share the line.
#[must_use]
pub fn trigger(context: &TargetingContext) -> Option<TriggerKey> {
    let source = &context.source;
    if source.status.is_face_down() || context.whole_spell {
        return None;
    }
    let rules = source.rules?;
    let text = context.text.filter(|text| text.face == rules.face)?;
    let face = usize::from(rules.face);
    let card = baylee_cards::by_index(rules.card)?;
    card.faces.get(face)?;
    let mut hits = card
        .abilities_for_face(face)
        .iter()
        .enumerate()
        .filter(|(_, ability)| matches!(ability, AbilityDef::Triggered { .. }))
        .filter_map(|(index, _)| {
            let index = u32::try_from(index).ok()?;
            let line = lines::ability_line(rules.card, face, index)?;
            (line.line == text.line && line.of == text.of)
                .then(|| TriggerKey::Card(AbilityRef::new(rules.card, index)))
        });
    let only = hits.next()?;
    hits.next().is_none().then_some(only)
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

/// What an ability does if its controller takes it up on resolution. The
/// aim is chosen first ("you may have target player lose life"), so this is
/// what the aim is about.
const fn if_taken(effects: &'static [Effect]) -> &'static [Effect] {
    match effects {
        [Effect::MayDo { effects }] => effects,
        _ => effects,
    }
}

/// A number read as it stands now: printed, or counted by the caller.
fn number(amount: Amount, count: Count<'_>) -> Option<i64> {
    fixed(amount).or_else(|| count(&amount).map(|n| n.max(0)))
}

/// The amount an instruction deals to the controller of what it destroyed,
/// where "if it is put into a graveyard this way" is its only condition.
fn blow_after_destroying(effects: &[Effect]) -> Option<Amount> {
    match effects {
        [
            Effect::DealDamageToTargetController { amount }
            | Effect::IfCondition {
                condition: Condition::AmountAtLeast(Amount::ThisWay(ThisWay::Died(_)), 1),
                then: [Effect::DealDamageToTargetController { amount }],
                otherwise: [],
            },
        ] => Some(*amount),
        _ => None,
    }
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

/// What the instructions take from a player with this much life.
fn on_player(before: i64, source: u128, effects: &[Effect], count: Count<'_>) -> Option<Impact> {
    match effects {
        [
            Effect::LoseLife {
                amount,
                target: PlayerRel::Chosen,
            },
        ] => {
            let amount = number(*amount, count)?;
            Some(Impact::LifeLoss {
                amount,
                before,
                after: before - amount,
            })
        }
        [
            Effect::DealDamage {
                amount,
                target:
                    TargetSpec::AnyTarget
                    | TargetSpec::AnyOpponent
                    | TargetSpec::AnyPlayer
                    | TargetSpec::PlayerWho(_)
                    | TargetSpec::PlayerOrObject(_)
                    | TargetSpec::OpponentOrObject(_),
            },
        ] if source & K::INFECT.union(K::LIFELINK).bits() == 0 => {
            let amount = number(*amount, count)?;
            Some(Impact::Damage {
                amount,
                before,
                after: before - amount,
                lethal: false,
            })
        }
        _ => None,
    }
}

fn object(
    view: &PlayerView,
    source: u128,
    card: &PublicObject,
    effects: &[Effect],
    count: Count<'_>,
) -> Option<Impact> {
    let indestructible = card.keywords & K::INDESTRUCTIBLE.bits() != 0;
    let shield = card.counter_count(baylee_view::CounterKind::Shield) > 0;
    match effects {
        [
            Effect::DealDamage {
                amount,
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
            let amount = number(*amount, count)?;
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
            then @ ..,
        ] if then.is_empty() || blow_after_destroying(then).is_some() => {
            if indestructible || shield {
                return Some(Impact::Protected);
            }
            let hit = blow_after_destroying(then).and_then(|amount| {
                Some(Hit {
                    who: card.controller,
                    amount: number(amount, count)?,
                    before: i64::from(view.seat(card.controller)?.life),
                })
            });
            Some(hit.map_or(Impact::Destroy, Impact::DestroyAndHit))
        }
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
