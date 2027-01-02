//! Which side of the table a target question's effect belongs on, read from
//! the rules of the effect and never from a card's name.
//!
//! One reading for everyone who needs it: the house's `meaning` table takes
//! its signs from [`effect_benefit`], and Encoder 10 reads the verdict through
//! `TargetingContext::side`. It says what an effect does to what it names and
//! nothing about whether naming that is a good idea.
//!
//! Deliberately partial, like the table it came from. An effect it cannot read
//! says nothing, and a question it has no side for reads as `None`:
//! a fight (two questions wanting opposite sides), a redirect or a copy (they
//! mean what the spell they turn means), a time or lore counter (the card under
//! it decides), and a hand attack that pays its victim back (Vendilion Clique
//! reads as a gift by its rider, and is played at oneself as well).
//!

use baylee_core::types::TargetSide;

use baylee_cards_dsl::{
    AbilityDef, Amount, CounterKind, Effect, Filter, KeywordSet, Modifier, PlayerRel, TargetSpec,
    Trigger,
};

/// A deliberately partial evaluator: an amount this side of the wire cannot
/// count answers zero rather than a guess.
///
/// The magnitude and the sign are read separately, and the sign is
/// [`Amount::is_negative`] rather than a list of the negative variants. This
/// was such a list — `NegX` and `NegXFixed` each with an arm of its own —
/// and it was the fourth copy of the same question in the workspace. The
/// next negative amount added to the DSL would have been read here as a
/// bonus, silently, in a heuristic nobody asserts a sign on.
#[must_use]
pub fn amount(n: Amount, x: u32) -> i32 {
    if let Amount::Negated(inner) = n {
        return -amount(*inner, x);
    }
    let magnitude = match n {
        Amount::Fixed(v) | Amount::NegXFixed(v) => i32::try_from(v).unwrap_or(i32::MAX),
        Amount::X | Amount::NegX | Amount::XPlusCommanderCasts | Amount::TimesKicked => {
            i32::try_from(x).unwrap_or(i32::MAX)
        }
        Amount::DoubleX => i32::try_from(x.saturating_mul(2)).unwrap_or(i32::MAX),
        _ => 0,
    };
    if n.is_negative() {
        -magnitude
    } else {
        magnitude
    }
}

/// Whether [`amount`] reads `n` as a number, or answers zero for want of one.
const fn is_counted(n: Amount) -> bool {
    match n {
        Amount::Negated(inner) => is_counted(*inner),
        Amount::Fixed(_)
        | Amount::NegXFixed(_)
        | Amount::X
        | Amount::NegX
        | Amount::XPlusCommanderCasts
        | Amount::TimesKicked
        | Amount::DoubleX => true,
        _ => false,
    }
}

/// The sign of a change by `power` and `toughness` where [`amount`] cannot
/// count one of them: a creature that gets as much as its own power, or +1/+1
/// for each Forest, is helped by however much that is, and one that gets −X/−X
/// is hurt. `0` where both are counted.
#[must_use]
pub fn uncounted_sign(power: Amount, toughness: Amount, x: u32) -> i32 {
    if is_counted(power) && is_counted(toughness) {
        return 0;
    }
    let sign = |n: Amount| match (is_counted(n), n.is_negative()) {
        (true, _) => amount(n, x).signum(),
        (false, true) => -1,
        (false, false) => 1,
    };
    (sign(power) + sign(toughness)).signum()
}

/// The pumps in `effects` that [`effect_benefit`] calls neither help nor harm
/// for want of a number, by their [`uncounted_sign`].
#[must_use]
pub fn uncounted_pumps(effects: &[Effect], x: u32) -> i32 {
    effects
        .iter()
        .filter(|effect| !acts_elsewhere(effect))
        .map(|effect| {
            let own = match effect {
                Effect::PumpTarget {
                    power, toughness, ..
                } if effect_benefit(effect, x) == Some(0) => uncounted_sign(*power, *toughness, x),
                _ => 0,
            };
            let (then, otherwise) = effect.branches();
            own + uncounted_pumps(then, x) + uncounted_pumps(otherwise, x)
        })
        .sum()
}

/// Whether `effect` binds its own subjects or grants something for later:
/// its children do not act once on the current target, so they say nothing
/// about it.
#[must_use]
pub const fn acts_elsewhere(effect: &Effect) -> bool {
    matches!(
        effect,
        Effect::CreateDelayedObserver { .. }
            | Effect::ReflexiveTrigger { .. }
            | Effect::ReflexiveAbility { .. }
            | Effect::RegisterDelayedTrigger { .. }
            | Effect::DestroyAllThenForEachDestroyed { .. }
            | Effect::ForEachCreatureDamagedBySourceThatDiedThisTurn { .. }
            | Effect::ForEachTarget { .. }
            | Effect::WheneverCombatEventThisTurn { .. }
            | Effect::GrantTriggeredIfAbsent { .. }
            | Effect::ForEachRemembered { .. }
            | Effect::WithSecondTarget(..)
            | Effect::WithThirdTarget(..)
    )
}

const fn counter_benefit(kind: CounterKind) -> Option<i32> {
    match kind {
        CounterKind::Minus { .. }
        | CounterKind::Poison
        | CounterKind::Rad
        | CounterKind::Stun
        | CounterKind::Finality => Some(-1),
        CounterKind::Plus { .. }
        | CounterKind::Loyalty
        | CounterKind::Lifelink
        | CounterKind::Deathtouch
        | CounterKind::Flying
        | CounterKind::Indestructible
        | CounterKind::Hone
        | CounterKind::Shadow
        | CounterKind::FirstStrike
        | CounterKind::DoubleStrike
        | CounterKind::Haste
        | CounterKind::Hexproof
        | CounterKind::Menace
        | CounterKind::Reach
        | CounterKind::Trample
        | CounterKind::Vigilance
        | CounterKind::Energy
        | CounterKind::Charge
        | CounterKind::Shield
        | CounterKind::Level => Some(1),
        // A lore or a time counter has no sign of its own, and a custom
        // one means whatever the card that prints it says.
        CounterKind::Time
        | CounterKind::Lore
        | CounterKind::Bore
        | CounterKind::Defense
        | CounterKind::Custom(_) => None,
    }
}

/// Whether `filter` asks who the targeted player is ("each creature target
/// player controls"): only the resolution, and whoever weighs its target,
/// knows.
#[must_use]
pub fn asks_the_targeted_player(filter: &Filter) -> bool {
    match filter {
        Filter::ControlledBy(PlayerRel::Chosen) | Filter::OwnedBy(PlayerRel::Chosen) => true,
        Filter::And(parts) | Filter::Or(parts) => parts.iter().any(asks_the_targeted_player),
        Filter::Not(inner) => asks_the_targeted_player(inner),
        _ => false,
    }
}

/// What `effect` itself does to what it names: `1` helps, `-1` hurts, `0` has
/// no sign of its own; `None` where this reading has no row, and what the
/// effect runs inside itself ([`Effect::branches`]) keeps its word.
#[must_use]
#[allow(clippy::too_many_lines)]
pub fn effect_benefit(effect: &Effect, x: u32) -> Option<i32> {
    match effect {
        Effect::AddCounter { kind, .. } | Effect::PutCountersDivided { kind, .. } => {
            counter_benefit(*kind)
        }
        Effect::PutCounterChoice { choices, .. } => put_counter_choice_benefit(choices),
        Effect::AddCounterFilter { filter, kind, .. } if asks_the_targeted_player(filter) => {
            counter_benefit(*kind)
        }
        Effect::PhaseOutFilter(filter) if asks_the_targeted_player(filter) => Some(-1),
        Effect::PumpTarget {
            power,
            toughness,
            keywords,
            ..
        } => {
            let sign = amount(*power, x)
                .saturating_add(amount(*toughness, x))
                .signum();
            if sign == 0 && keywords.bits() & !KeywordSet::DEFENDER.bits() != 0 {
                Some(1)
            } else {
                Some(sign)
            }
        }
        Effect::DoublePT {
            subject: baylee_cards_dsl::DoublePtSubject::Targets,
            double_power,
            double_toughness,
            keywords,
            ..
        } => {
            if *double_power
                || *double_toughness
                || (keywords.bits() & !KeywordSet::DEFENDER.bits() != 0)
            {
                Some(1)
            } else {
                Some(0)
            }
        }
        Effect::CreateContinuousEffect { modifier, .. }
        | Effect::AddTempModifier { modifier, .. }
        | Effect::AddGlobalTempModifier { modifier, .. } => Some(modifier_benefit(modifier)),
        Effect::GainControlEx { to, .. } => Some(match to {
            PlayerRel::You => -1,
            _ => 0,
        }),
        Effect::Destroy { .. }
        | Effect::DestroyTargetSlots { .. }
        | Effect::Exile { .. }
        | Effect::ReturnToHand { .. }
        | Effect::PutTargetOnBottomOfLibrary
        | Effect::ChangeController { .. }
        | Effect::CounterTargetSpell
        | Effect::CounterTargetSpellToExile
        | Effect::CounterTargetSpellTo(_)
        | Effect::CounterTargetAbility
        | Effect::CounterTargetSpellOrAbility
        | Effect::DestroyTargetAndSameName { .. }
        | Effect::DestroyAllAttachedToTarget { .. }
        | Effect::BecomesBlocked(_)
        | Effect::DealDamage { .. }
        | Effect::TargetDealsDamageToController { .. }
        | Effect::DamagePermanentAndController { .. }
        | Effect::DealDamageExcessToController { .. }
        | Effect::DealDamageEvenly { .. }
        | Effect::DealDamageWithCappedLifeGain { .. }
        | Effect::DealDamageWithLimitedLifeGain { .. }
        | Effect::DealDamageDivided { .. }
        | Effect::PhaseOutUntilSourceLeaves { .. }
        | Effect::TapTarget
        | Effect::TapTargetSlot(baylee_cards_dsl::TargetSlot::First)
        | Effect::TapAllOf {
            who: PlayerRel::Chosen | PlayerRel::TargetPlayerOrController,
            ..
        }
        | Effect::DontUntapNextUntapStep {
            who: PlayerRel::Chosen,
            ..
        }
        // The attacker named is blocked; whose creature blocks is no matter.
        | Effect::JoinBlock { .. } => Some(-1),
        Effect::PhaseOut { target: Some(spec) } => {
            Some(if spec_only_yours(*spec) { 1 } else { -1 })
        }
        Effect::MustBlockSourceIfAbleThisCombat
        | Effect::MustBlockIfAble { .. }
        | Effect::Detain { .. }
        | Effect::Goad { .. }
        | Effect::GoadAll { .. } => Some(-2),
        Effect::Blink { .. }
        | Effect::PutEachCounterKindFromSource { .. }
        | Effect::PutAllCountersFrom { .. }
        | Effect::PutAllCountersFromIntoFound { .. }
        | Effect::Empower { .. }
        | Effect::ChooseDistinctPowersOnBattlefield { .. }
        | Effect::ExileAndReturnAtEndStep
        | Effect::UntapTarget
        | Effect::UntapTargetSlot(baylee_cards_dsl::TargetSlot::First)
        | Effect::AttachSlot {
            to: baylee_cards_dsl::TargetSlot::First,
            ..
        }
        | Effect::AttachChosen { .. }
        | Effect::AttachChosenThen { .. }
        | Effect::AttachObject { .. }
        | Effect::AttachLtbAttachments { .. }
        | Effect::PutOntoBattlefieldAttached { .. }
        | Effect::PutOntoBattlefieldAttacking { .. }
        | Effect::JoinAttack(_)
        | Effect::CreateTokenAttached { .. }
        | Effect::CreateTokenCopy { .. }
        | Effect::CreateTokenCopyOfDeparted { .. }
        | Effect::GrantFlashback
        | Effect::GraveyardToHand { .. }
        | Effect::GraveyardToTop { .. }
        | Effect::GainLifeFor {
            who: PlayerRel::Chosen,
            ..
        }
        | Effect::DrawCardsFor {
            who: PlayerRel::Chosen,
            ..
        }
        | Effect::PreventDamageDivided { .. } => Some(1),
        Effect::CreateEmblemFor {
            who: PlayerRel::Chosen,
            abilities,
        } => Some(if emblem_hurts_its_owner(abilities) {
            -1
        } else {
            1
        }),
        _ => None,
    }
}

const fn is_emblem_owner(who: PlayerRel) -> bool {
    matches!(who, PlayerRel::You | PlayerRel::ActivePlayer)
}

fn attacks_emblem_owner(attacker: &Filter) -> bool {
    match attacker {
        Filter::AttackingYou => true,
        Filter::And(all) => all.iter().any(attacks_emblem_owner),
        _ => false,
    }
}

/// Whether an emblem with `abilities` hurts the player who has it: it costs
/// them life, or it answers an attack on them, which only the attacker's side
/// would print on somebody else's emblem.
#[must_use]
pub fn emblem_hurts_its_owner(abilities: &[AbilityDef]) -> bool {
    abilities.iter().any(|ability| {
        let AbilityDef::Triggered {
            trigger, effects, ..
        } = ability
        else {
            return false;
        };
        matches!(trigger, Trigger::Attacks(attacker) if attacks_emblem_owner(attacker))
            || effects.iter().any(|effect| match effect {
                Effect::LoseLife { target, .. } => is_emblem_owner(*target),
                Effect::DealDamage {
                    target: TargetSpec::Player(who),
                    ..
                } => is_emblem_owner(*who),
                _ => false,
            })
    })
}

fn put_counter_choice_benefit(choices: &[baylee_cards_dsl::CounterKind]) -> Option<i32> {
    let mut sign: Option<i32> = None;
    for &kind in choices {
        if let Some(s) = counter_benefit(kind) {
            match sign {
                None => sign = Some(s),
                Some(prev) if prev == s => {}
                Some(_) => return None,
            }
        }
    }
    sign
}

fn modifier_benefit(modifier: &Modifier) -> i32 {
    match modifier {
        Modifier::ModifyPT(p, t) => (i32::from(*p) + i32::from(*t)).signum(),
        Modifier::AddKeyword(_) | Modifier::SpellsCantBeCountered { .. } => 1,
        Modifier::PlayerCantCast { .. } | Modifier::PlayerCantActivateNonMana { .. } => -1,
        Modifier::Goaded
        | Modifier::MustBlock
        | Modifier::MustAttackPlayer(_)
        | Modifier::MustAttackDefender(_)
        | Modifier::MustAttackSeats(_)
        | Modifier::CantPhaseIn => -2,
        _ => 0,
    }
}

/// Whether `effect` hurts what it names whatever a rider gives back: Swords
/// to Plowshares exiles, and its life for the controller changes nothing.
fn hurts(effect: &Effect, x: u32) -> bool {
    match effect {
        Effect::Destroy { .. }
        | Effect::DestroyTargetSlots { .. }
        | Effect::Exile { .. }
        | Effect::ReturnToHand { .. }
        | Effect::PutTargetOnBottomOfLibrary
        | Effect::ChangeController { .. }
        | Effect::GainControlEx {
            to: PlayerRel::You, ..
        }
        | Effect::CounterTargetSpell
        | Effect::CounterTargetSpellToExile
        | Effect::CounterTargetSpellTo(_)
        | Effect::CounterTargetAbility
        | Effect::CounterTargetSpellOrAbility
        | Effect::DestroyTargetAndSameName { .. }
        | Effect::DestroyAllAttachedToTarget { .. }
        | Effect::BecomesBlocked(_)
        | Effect::PhaseOutUntilSourceLeaves { .. } => true,
        Effect::DealDamage { amount: n, .. }
        | Effect::DealDamageEvenly { amount: n, .. }
        | Effect::DealDamageExcessToController { amount: n, .. }
        | Effect::DealDamageWithCappedLifeGain { amount: n }
        | Effect::DealDamageWithLimitedLifeGain { amount: n, .. } => amount(*n, x) > 0,
        Effect::DamagePermanentAndController {
            permanent_amount,
            controller_amount,
            ..
        } => amount(*permanent_amount, x) > 0 || amount(*controller_amount, x) > 0,
        Effect::DealDamageDivided { amount: n } => match n {
            baylee_cards_dsl::DivisionAmount::Counted(n) => amount(**n, x) > 0,
            announced => announced.total(x).is_some_and(|total| total > 0),
        },
        _ => false,
    }
}

/// An effect list's signs together.
#[derive(Clone, Copy, Default)]
struct Reading {
    benefit: i32,
    hurts: bool,
    clock: bool,
}

impl Reading {
    fn absorb(&mut self, other: Self) {
        self.benefit += other.benefit;
        self.hurts |= other.hurts;
        self.clock |= other.clock;
    }
}

fn read(effects: &[Effect], x: u32) -> Reading {
    let mut result = Reading::default();
    for effect in effects {
        if acts_elsewhere(effect) {
            continue;
        }
        let mut reading = Reading::default();
        let (then, otherwise) = effect.branches();
        if !then.is_empty() || !otherwise.is_empty() {
            reading = read(then, x);
            reading.absorb(read(otherwise, x));
        }
        if let Some(benefit) = effect_benefit(effect, x) {
            reading.benefit = benefit;
        }
        reading.hurts |= hurts(effect, x);
        reading.clock |= matches!(
            effect,
            Effect::AddCounter {
                kind: CounterKind::Time | CounterKind::Lore,
                ..
            } | Effect::PutCountersDivided {
                kind: CounterKind::Time | CounterKind::Lore,
                ..
            }
        );
        result.absorb(reading);
    }
    result
}

/// Whether `effects` turn or copy a spell, behind a "you may" too.
fn turns_a_spell(effects: &[Effect]) -> bool {
    effects.iter().any(|effect| {
        matches!(
            effect,
            Effect::ChangeTarget { .. }
                | Effect::ChooseNewTargets
                | Effect::ChangeOneTarget { .. }
                | Effect::ChooseNewTargetsOfEvent
                | Effect::CopyTargetSpell { .. }
                | Effect::CopyThisSpell { .. }
        ) || {
            let (then, otherwise) = effect.branches();
            turns_a_spell(then) || turns_a_spell(otherwise)
        }
    })
}

/// The side the selected `effects` of a target question want, X read as `x`.
#[must_use]
pub fn effects_side(effects: &[Effect], x: u32) -> Option<TargetSide> {
    side(effects, x, uncounted_pumps(effects, x))
}

/// [`effects_side`] without the pumps [`amount`] cannot count: what the house
/// read before it had them (`AIProfile::UNCOUNTED_PUMPS`), and what the encoders of
/// the trained nets read.
#[must_use]
pub fn counted_side(effects: &[Effect], x: u32) -> Option<TargetSide> {
    side(effects, x, 0)
}

fn side(effects: &[Effect], x: u32, uncounted: i32) -> Option<TargetSide> {
    if turns_a_spell(effects)
        || effects.iter().any(|effect| {
            matches!(
                effect,
                Effect::Fight { .. }
                    | Effect::DamageEqualToPower { .. }
                    | Effect::BottomCardFromHand { .. }
            )
        })
    {
        return None;
    }
    let mut reading = read(effects, x);
    reading.benefit += uncounted;
    if reading.clock {
        None
    } else if reading.hurts || reading.benefit < 0 {
        Some(TargetSide::Harmful)
    } else if reading.benefit > 0 {
        Some(TargetSide::Helpful)
    } else {
        None
    }
}

/// Whether a target specification is restricted to permanents the caster controls.
fn spec_only_yours(spec: baylee_cards_dsl::TargetSpec) -> bool {
    fn filter_only_yours(filter: &Filter) -> bool {
        match filter {
            Filter::ControlledByYou => true,
            Filter::And(parts) => parts.iter().any(filter_only_yours),
            Filter::Or(parts) => !parts.is_empty() && parts.iter().all(filter_only_yours),
            _ => false,
        }
    }
    matches!(spec, baylee_cards_dsl::TargetSpec::Object(f) if filter_only_yours(f))
}

/// Whether granted trigger `effects` clearly help (`Some(1)`) or hurt (`Some(-1)`)
/// the enchanted creature's controller.
pub fn granted_trigger_sign(effects: &[Effect]) -> Option<i32> {
    if Effect::is_cumulative_upkeep(effects) {
        return Some(-1);
    }
    match effects {
        [
            Effect::DrawCards { .. }
            | Effect::MayDo {
                effects: [Effect::DrawCards { .. }],
            },
        ] => Some(1),
        _ => match effects_side(effects, 0) {
            Some(TargetSide::Helpful) => Some(1),
            _ => None,
        },
    }
}

/// Whether a static ability's filter is the creature its Aura is attached to.
#[must_use]
pub fn enchants(filter: &Filter) -> bool {
    match filter {
        Filter::AttachedToBySource => true,
        Filter::And(parts) => parts.iter().any(enchants),
        _ => false,
    }
}

/// Whether a static ability's filter names permanents controlled by the
/// Aura's enchanted player (`Filter::ControlledByEnchantedPlayer`).
#[must_use]
pub fn enchants_players_permanents(filter: &Filter) -> bool {
    match filter {
        Filter::ControlledByEnchantedPlayer => true,
        Filter::And(parts) => parts.iter().any(enchants_players_permanents),
        _ => false,
    }
}

fn effect_sign_for_enchanted_player(effects: &[Effect]) -> i32 {
    let mut sign = 0_i32;
    for effect in effects {
        sign += match effect {
            Effect::LoseLife {
                target: PlayerRel::EnchantedPlayer,
                ..
            }
            | Effect::DealDamage {
                target: baylee_cards_dsl::TargetSpec::Player(PlayerRel::EnchantedPlayer),
                ..
            }
            | Effect::DiscardForPlayers {
                who: PlayerRel::EnchantedPlayer,
                ..
            }
            | Effect::Mill {
                target: PlayerRel::EnchantedPlayer,
                ..
            }
            | Effect::SacrificeFilter {
                who: PlayerRel::EnchantedPlayer,
                ..
            } => -1,
            Effect::GainLifeFor {
                who: PlayerRel::EnchantedPlayer,
                ..
            }
            | Effect::DrawCardsFor {
                who: PlayerRel::EnchantedPlayer,
                ..
            } => 1,
            _ => 0,
        };
        let (then, otherwise) = effect.branches();
        sign +=
            effect_sign_for_enchanted_player(then) + effect_sign_for_enchanted_player(otherwise);
    }
    sign
}

/// The side an Aura printing `abilities` wants its creature or player on, by
/// what its statics and triggers do to that host. `None` for a static with no
/// row here (a control Aura, a mana Aura's trigger) and for one that nets out
/// at nothing.
#[must_use]
#[allow(clippy::too_many_lines)] // one row for each modifier
pub fn aura_side(abilities: &[AbilityDef]) -> Option<TargetSide> {
    let mut sign = 0_i32;
    for ability in abilities {
        match ability {
            AbilityDef::Static(s) if enchants(&s.filter) => {
                sign += match &s.modifier {
                    Modifier::ModifyPT(power, toughness) => {
                        (i32::from(*power) + i32::from(*toughness)).signum()
                    }
                    Modifier::AddKeyword(keywords) if keywords.contains(KeywordSet::DEFENDER) => -1,
                    Modifier::AddKeyword(_)
                    | Modifier::GrantActivated { .. }
                    | Modifier::GrantActivatedDefinition(_) => 1,
                    Modifier::GrantTriggered { effects, .. }
                    | Modifier::GrantTriggeredUpToOne { effects, .. }
                    | Modifier::GrantTriggeredDefinition(AbilityDef::Triggered {
                        effects, ..
                    }) => granted_trigger_sign(effects)?,
                    Modifier::CantAttack
                    | Modifier::CantBlock(_)
                    | Modifier::CantAttackYouOrYourPlaneswalkers => -1,
                    Modifier::Goaded
                    | Modifier::MustAttackPlayer(_)
                    | Modifier::MustAttackSeats(_) => -2,
                    _ => return None,
                };
            }
            AbilityDef::Static(s) if enchants_players_permanents(&s.filter) => {
                sign += match &s.modifier {
                    Modifier::ModifyPT(power, toughness) => {
                        (i32::from(*power) + i32::from(*toughness)).signum()
                    }
                    Modifier::CantAttack
                    | Modifier::CantBlock(_)
                    | Modifier::CantAttackYouOrYourPlaneswalkers => -1,
                    _ => 0,
                };
            }
            AbilityDef::Static(s) => match &s.modifier {
                Modifier::PlayersCantCast {
                    who: PlayerRel::EnchantedPlayer,
                    ..
                }
                | Modifier::SpellCastLimitPerTurn {
                    who: PlayerRel::EnchantedPlayer,
                    ..
                }
                | Modifier::MatchingSpellCastLimitPerTurn {
                    who: PlayerRel::EnchantedPlayer,
                    ..
                }
                | Modifier::LifeGainNoLifeInstead {
                    who: PlayerRel::EnchantedPlayer,
                }
                | Modifier::PlayersCantGainLife(PlayerRel::EnchantedPlayer)
                | Modifier::PlayersCantWin(PlayerRel::EnchantedPlayer)
                | Modifier::DoesInstead(baylee_cards_dsl::DeedInstead::LoseTwiceTheLife {
                    who: PlayerRel::EnchantedPlayer,
                }) => sign -= 1,
                Modifier::PlayerHexproof {
                    who: PlayerRel::EnchantedPlayer,
                }
                | Modifier::PlayerShroud {
                    who: PlayerRel::EnchantedPlayer,
                }
                | Modifier::PlayerProtectionFrom {
                    who: PlayerRel::EnchantedPlayer,
                    ..
                }
                | Modifier::PlayerProtectionFromEverything {
                    who: PlayerRel::EnchantedPlayer,
                }
                | Modifier::PreventNoncombatDamageToPlayers {
                    who: PlayerRel::EnchantedPlayer,
                    ..
                }
                | Modifier::NamedPlayersCantLose(PlayerRel::EnchantedPlayer) => sign += 1,
                _ => {}
            },
            AbilityDef::Triggered {
                trigger, effects, ..
            } => {
                if matches!(
                    trigger,
                    baylee_cards_dsl::Trigger::PlayerAttacked(PlayerRel::EnchantedPlayer)
                        | baylee_cards_dsl::Trigger::AttackersDeclaredAtTarget {
                            attacked: baylee_cards_dsl::AttackedTargetKind::EnchantedPlayer,
                            ..
                        }
                ) {
                    sign -= 1;
                }
                sign += effect_sign_for_enchanted_player(effects);
            }
            _ => {}
        }
    }
    match sign.signum() {
        1 => Some(TargetSide::Helpful),
        -1 => Some(TargetSide::Harmful),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
