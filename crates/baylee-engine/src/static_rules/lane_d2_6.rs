//! The rules of the build package d2-6: whom a creature can attack, who can
//! block it, how its damage is assigned and counted, and what costs can't be
//! paid with.

use super::{holds, of_kind, payload_names};
use crate::effects::{ContinuousEffect, applies_to};
use crate::object::GameObject;
use crate::state::GameState;
use baylee_cards_dsl::{
    AbilityDef, CombatRule, CostBan, CostPart, DamageRule, DefenderIs, Filter, KeywordSet as K,
    Modifier, StaticRule,
};
use baylee_core::ids::{Defender, ObjectId, PlayerId};
use baylee_core::types::TypeSet;

const NOT_THAT_DEFENDER: StaticRule = StaticRule::CantAttackDefender(DefenderIs::Battle);
const DESPITE_DEFENDER: StaticRule = StaticRule::AttacksDespiteDefenderAgainst(DefenderIs::Battle);
const AS_THOUGH_HASTE: StaticRule = StaticRule::AttacksAsThoughHasteAgainst(DefenderIs::Battle);

/// The effects of the kind of `like` that name `creature`, with the defenders
/// each is about.
fn about_defenders<'a>(
    state: &'a GameState,
    creature: &'a GameObject,
    like: StaticRule,
) -> impl Iterator<Item = (&'a ContinuousEffect, DefenderIs)> {
    of_kind(state, like).filter_map(move |(effect, rule)| match rule {
        StaticRule::CantAttackDefender(what)
        | StaticRule::AttacksDespiteDefenderAgainst(what)
        | StaticRule::AttacksAsThoughHasteAgainst(what)
            if applies_to(state, effect, creature) =>
        {
            Some((effect, what))
        }
        _ => None,
    })
}

/// Whether some player or permanent can be attacked by `creature` as though it
/// didn't have defender (CR 702.3b, 609.4). Which one, [`attack_pair_allowed`]
/// answers.
pub(crate) fn attacks_some_despite_defender(state: &GameState, creature: &GameObject) -> bool {
    about_defenders(state, creature, DESPITE_DEFENDER)
        .next()
        .is_some()
}

/// The same for a creature that attacks as though it had haste (CR 702.10b).
pub(crate) fn attacks_some_as_though_haste(state: &GameState, creature: &GameObject) -> bool {
    about_defenders(state, creature, AS_THOUGH_HASTE)
        .next()
        .is_some()
}

/// Whether any ability in this game is about a creature and one defender.
pub(crate) fn may_bind_attack_pairs(state: &GameState) -> bool {
    state
        .effects
        .may_have_rules(NOT_THAT_DEFENDER.bit() | DESPITE_DEFENDER.bit() | AS_THOUGH_HASTE.bit())
}

/// Whether these rules let `creature` attack `defender`: none forbids the pair
/// (CR 508.1c), and what would keep it from attacking at all is lifted for this
/// very defender. Asked of a creature [`crate::combat::can_attack`] allows.
pub(crate) fn attack_pair_allowed(
    state: &GameState,
    creature: &GameObject,
    defender: Defender,
) -> bool {
    let fits = |like: StaticRule| {
        about_defenders(state, creature, like).any(|(effect, what)| {
            crate::eval::defender_fits_effect(what, state, defender, effect, creature.id)
        })
    };
    let everywhere = |modifier: Modifier| {
        state
            .effects
            .iter()
            .any(|effect| effect.modifier == modifier && applies_to(state, effect, creature))
    };
    !fits(NOT_THAT_DEFENDER)
        && (!creature.characteristics().keywords.contains(K::DEFENDER)
            || everywhere(Modifier::AttacksDespiteDefender)
            || fits(DESPITE_DEFENDER))
        && (!crate::combat::summoning_sick(state, creature)
            || everywhere(Modifier::AttacksAsThoughHaste)
            || fits(AS_THOUGH_HASTE))
}

/// Whether `creature` is under this rule of combat.
fn in_combat(state: &GameState, creature: &GameObject, rule: CombatRule) -> bool {
    holds_exactly(state, creature, StaticRule::InCombat(rule))
}

/// Whether the very rule `rule`, not another of its group, names `object`.
fn holds_exactly(state: &GameState, object: &GameObject, rule: StaticRule) -> bool {
    of_kind(state, rule).any(|(effect, found)| found == rule && applies_to(state, effect, object))
}

/// Whether a tapped creature can block as though it were untapped (CR 509.1a,
/// 609.4).
pub(crate) fn blocks_while_tapped(state: &GameState, blocker: &GameObject) -> bool {
    in_combat(state, blocker, CombatRule::BlocksWhileTapped)
}

/// Whether `blocker` blocks a creature with landwalk as though it had none
/// (CR 702.14c, 609.4).
pub(crate) fn blocks_despite_landwalk(state: &GameState, blocker: &GameObject) -> bool {
    in_combat(state, blocker, CombatRule::BlocksDespiteLandwalk)
}

/// Whether `attacker` is too strong for `blocker` to block (CR 509.1b): its
/// power is no less than the blocker's own toughness.
pub(crate) fn too_strong_to_block(
    state: &GameState,
    blocker: &GameObject,
    attacker: &GameObject,
) -> bool {
    in_combat(state, blocker, CombatRule::CantBlockPowerFromItsToughness)
        && attacker.characteristics().power.unwrap_or(0)
            >= blocker.characteristics().toughness.unwrap_or(0)
}

/// How many creatures have to block `attacker` for it to be blocked at all:
/// every one its defending player controls, the tapped ones too, where a rule
/// says so (CR 509.1b).
pub(crate) fn blocked_by_all_or_none(state: &GameState, attacker: &GameObject) -> Option<u32> {
    if !in_combat(state, attacker, CombatRule::BlockedByAllOrNone) {
        return None;
    }
    let defending = crate::combat::historical_defending_player(state, attacker.id)?;
    let creatures = state
        .battlefield_seen()
        .filter(|&id| {
            state.object(id).is_some_and(|object| {
                object.controller == defending
                    && object.characteristics().types.contains(TypeSet::CREATURE)
            })
        })
        .count();
    Some(u32::try_from(creatures).unwrap_or(u32::MAX))
}

/// The effects that say "must be blocked by a [creature of a kind] if able", in
/// registration order (CR 509.1c).
pub(crate) fn blocked_by_a_kind(state: &GameState) -> Vec<(&ContinuousEffect, &'static Filter)> {
    const ANY: StaticRule = StaticRule::InCombat(CombatRule::BlockedByOneOf(&Filter::Any));
    of_kind(state, ANY)
        .filter_map(|(effect, rule)| match rule {
            StaticRule::InCombat(CombatRule::BlockedByOneOf(kind)) => Some((effect, kind)),
            _ => None,
        })
        .collect()
}

/// Whether `blocker` is of the kind `effect` wants `attacker` blocked by.
pub(crate) fn is_the_wanted_blocker(
    state: &GameState,
    (effect, kind): (&ContinuousEffect, &'static Filter),
    blocker: ObjectId,
    attacker: ObjectId,
) -> bool {
    state
        .object(attacker)
        .is_some_and(|object| applies_to(state, effect, object))
        && state
            .object(blocker)
            .is_some_and(|object| payload_names(state, effect, kind, object))
}

/// Whether a blocked creature assigns its combat damage as though it weren't
/// blocked, without being asked (CR 510.1b, 609.4).
pub(crate) fn assigns_as_though_unblocked(state: &GameState, attacker: ObjectId) -> bool {
    state
        .object(attacker)
        .is_some_and(|object| in_combat(state, object, CombatRule::AssignsAsThoughUnblocked))
}

/// Whether `attacker` has trample over planeswalkers (CR 702.19c).
pub(crate) fn tramples_over_planeswalkers(state: &GameState, attacker: ObjectId) -> bool {
    state
        .object(attacker)
        .is_some_and(|object| in_combat(state, object, CombatRule::TramplesOverPlaneswalkers))
}

/// The keywords damage to `recipient` is dealt with: those of its source, and
/// wither or infect where all damage is dealt as though the source had them
/// (CR 120.3b, 120.3d, 702.80a, 702.90b).
pub(crate) fn damage_keywords(
    state: &GameState,
    own: K,
    recipient: crate::event::DamageTarget,
) -> K {
    const ANY: StaticRule = StaticRule::Damage(DamageRule::EveryDamageAsThoughWither);
    of_kind(state, ANY)
        .filter(|(effect, _)| crate::effects::source_is_present(state, effect))
        .fold(own, |keywords, (effect, rule)| match rule {
            StaticRule::Damage(DamageRule::EveryDamageAsThoughWither) => keywords.union(K::WITHER),
            StaticRule::Damage(DamageRule::ToYouAsThoughInfect)
                if recipient == crate::event::DamageTarget::Player(effect.controller) =>
            {
                keywords.union(K::INFECT)
            }
            _ => keywords,
        })
}

/// What the damage on `creature` is measured against to be lethal (CR 120.6,
/// 704.5g): its toughness, or its power where a rule says so. No damage is
/// never lethal, so a creature with no power left still needs one point.
pub(crate) fn lethal_measure(state: &GameState, creature: &GameObject) -> i16 {
    let chars = creature.characteristics();
    if holds_exactly(
        state,
        creature,
        StaticRule::Damage(DamageRule::LethalByPower),
    ) {
        chars.power.unwrap_or(0).max(1)
    } else {
        chars.toughness.unwrap_or(0)
    }
}

/// How many loyalty counters `n` damage takes from `walker` (CR 120.3c): one is
/// left where a rule keeps the last from being removed that way.
pub(crate) fn loyalty_lost(state: &GameState, walker: ObjectId, n: u16) -> u16 {
    let Some(object) = state.object(walker) else {
        return n;
    };
    let loyalty = object.counters.get(baylee_cards_dsl::CounterKind::Loyalty);
    if n >= loyalty && holds(state, object, StaticRule::DamageLeavesOneLoyalty) {
        loyalty.saturating_sub(1)
    } else {
        n
    }
}

const COST_BAN: StaticRule = StaticRule::CantPayWith(CostBan {
    life: true,
    life_for_mana: true,
    sacrifice: None,
});

/// The bans on costs in force. Each is about every player, so all that decides
/// is whether its source is there.
fn cost_bans(state: &GameState) -> impl Iterator<Item = (&ContinuousEffect, CostBan)> {
    of_kind(state, COST_BAN).filter_map(|(effect, rule)| match rule {
        StaticRule::CantPayWith(ban) if crate::effects::source_is_present(state, effect) => {
            Some((effect, ban))
        }
        _ => None,
    })
}

/// Whether any ability in this game has kept players from paying with something.
pub(crate) fn may_ban_costs(state: &GameState) -> bool {
    state.effects.may_have_rules(COST_BAN.bit())
}

/// Whether nobody can sacrifice `permanent` to cast a spell or activate an
/// ability.
pub(crate) fn no_sacrifice_to_pay(state: &GameState, permanent: ObjectId) -> bool {
    may_ban_costs(state)
        && state.object(permanent).is_some_and(|object| {
            cost_bans(state).any(|(effect, ban)| {
                ban.sacrifice
                    .is_some_and(|filter| payload_names(state, effect, filter, object))
            })
        })
}

/// The parts of the cost printed on an ability somebody activates.
fn printed_parts(ability: &AbilityDef) -> &'static [CostPart] {
    match ability {
        AbilityDef::Activated { cost, .. }
        | AbilityDef::ActivatedConditional { cost, .. }
        | AbilityDef::ModalActivated { cost, .. }
        | AbilityDef::Unearth { cost }
        | AbilityDef::Encore { cost } => cost.parts,
        _ => &[],
    }
}

/// Whether the cost printed on `ability` of `source` holds something `player`
/// can't pay with, before anybody chooses what. What is chosen is kept off the
/// list of choices instead (`cost_wizard::options`).
pub(crate) fn printed_cost_is_banned(
    state: &GameState,
    player: PlayerId,
    source: ObjectId,
    ability: &AbilityDef,
    mana_ability: bool,
) -> bool {
    if !may_ban_costs(state) {
        return false;
    }
    let no_life = cost_bans(state).any(|(_, ban)| {
        if mana_ability {
            ban.life_for_mana
        } else {
            ban.life
        }
    });
    printed_parts(ability).iter().any(|part| match part {
        CostPart::PayLife(n) => no_life && *n > 0,
        CostPart::PayCommanderColors => no_life && !state.commander_colors(player).is_empty(),
        CostPart::SacrificeSelf => no_sacrifice_to_pay(state, source),
        CostPart::SacrificeAll(_) => crate::engine::cost_wizard::options_with_context(
            state,
            player,
            crate::eval::live_context(state, source),
            part,
        )
        .into_iter()
        .any(|id| no_sacrifice_to_pay(state, id)),
        _ => false,
    })
}

/// Whether `player` can pay `amount` life for a mana ability.
pub(crate) fn life_pays_for_mana(state: &GameState, player: PlayerId, amount: i32) -> bool {
    amount <= 0
        || (state.can_pay_life(player, amount)
            && !cost_bans(state).any(|(_, ban)| ban.life_for_mana))
}

impl GameState {
    /// How much life `player` has to pay for a spell or for an ability that
    /// isn't a mana ability: [`Self::life_payable`], and none under a rule that
    /// players can't pay life for them (CR 118.3).
    pub(crate) fn life_to_act(&self, player: PlayerId) -> i32 {
        if cost_bans(self).any(|(_, ban)| ban.life) {
            0
        } else {
            self.life_payable(player)
        }
    }

    /// Whether `player` can pay `amount` life for a spell or for an ability
    /// that isn't a mana ability. Zero always is payable (CR 119.4b).
    pub(crate) fn can_pay_life_to_act(&self, player: PlayerId, amount: i32) -> bool {
        amount <= 0 || self.life_to_act(player) >= amount
    }
}

/// Whether `you` may aim at `object` as though it didn't have shroud
/// (CR 702.18a, 609.4): the permission belongs to the player who controls the
/// effect.
pub(crate) fn targetable_despite_shroud(
    state: &GameState,
    object: &GameObject,
    you: PlayerId,
) -> bool {
    of_kind(state, StaticRule::TargetableDespiteShroud)
        .any(|(effect, _)| effect.controller == you && applies_to(state, effect, object))
}

/// How many effects ask `creature` to attack `defender` because it is the
/// permanent they come from (CR 508.1d), and still the same object
/// (CR 400.7).
pub(crate) fn attack_requirements(
    state: &GameState,
    creature: &GameObject,
    defender: Defender,
) -> u32 {
    let (Defender::Planeswalker(attacked) | Defender::Battle(attacked)) = defender else {
        return 0;
    };
    let wanted = of_kind(state, StaticRule::AttacksItsSource { version: 0 })
        .filter(|(effect, rule)| {
            effect.source == Some(attacked)
                && matches!(rule, StaticRule::AttacksItsSource { version }
                    if state.object(attacked).is_some_and(|object| object.version == *version))
                && applies_to(state, effect, creature)
        })
        .count();
    u32::try_from(wanted).unwrap_or(u32::MAX)
}
