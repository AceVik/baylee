//! The exceptions a static ability makes to a rule of the game
//! ([`StaticRule`], CR 604.1, 613.11).
//!
//! The place that applies the ordinary rule asks here, by name, whether a static
//! ability in play reads this permanent or this player by another one. In a game
//! that never had such an ability each question costs one test of a bit
//! ([`crate::effects::EffectTable::may_have_rules`]).
//!
//! Nothing is kept: the answers follow from the effects on the table, which the
//! state hash holds already.

use crate::effects::{ContinuousEffect, EffectFilter};
use crate::object::GameObject;
use crate::state::GameState;
use baylee_cards_dsl::{
    AbilityDef, ActivatedAbilityKind, Activations, Cost, Filter, Modifier, PlayerRel, StaticRule,
    TypeSet,
};
use baylee_core::ids::{Defender, PlayerId};

mod lane_d2_6;
pub(crate) use lane_d2_6::{
    assigns_as_though_unblocked, attack_pair_allowed, attack_requirements,
    attacks_some_as_though_haste, attacks_some_despite_defender, blocked_by_a_kind,
    blocked_by_all_or_none, blocks_despite_landwalk, blocks_while_tapped, damage_keywords,
    is_the_wanted_blocker, lethal_measure, life_pays_for_mana, loyalty_lost, may_ban_costs,
    may_bind_attack_pairs, no_sacrifice_to_pay, printed_cost_is_banned, targetable_despite_shroud,
    too_strong_to_block, tramples_over_planeswalkers,
};
mod lane_mixed2;
pub(crate) use lane_mixed2::{
    damage_of_power, station_power, stays_without_loyalty, tapped_worth, triggers_again,
};

/// The effects that carry a rule of the same kind as `like`, whatever its
/// payload, in registration order. Whom each is about is the next question.
fn of_kind(
    state: &GameState,
    like: StaticRule,
) -> impl Iterator<Item = (&ContinuousEffect, StaticRule)> {
    let effects = state
        .effects
        .may_have_rules(like.bit())
        .then(|| state.effects.iter());
    effects
        .into_iter()
        .flatten()
        .filter_map(move |effect| match effect.modifier {
            Modifier::Rule(rule) if rule.bit() == like.bit() => Some((effect, rule)),
            _ => None,
        })
}

/// Whether a rule without a payload names `object`.
pub(crate) fn holds(state: &GameState, object: &GameObject, rule: StaticRule) -> bool {
    of_kind(state, rule).any(|(effect, _)| crate::effects::applies_to(state, effect, object))
}

/// Whether the filter a rule carries names `object`, read as the ability's
/// controller and source read it.
pub(crate) fn payload_names(
    state: &GameState,
    effect: &ContinuousEffect,
    filter: &'static Filter,
    object: &GameObject,
) -> bool {
    crate::eval::matches_with_context(
        filter,
        state,
        object,
        effect.controller,
        crate::text_changes::RuleContext {
            source: effect.source.unwrap_or(object.id),
            text: state.effect_text(effect),
            resolved_name: None,
            resolved_subtype: effect.filter.chosen_subtype(),
            reference: None,
            event_mana_value: None,
        },
    )
}

/// Whether the player-scoped rule of `effect` is said of `player`.
fn names_player(
    state: &GameState,
    effect: &ContinuousEffect,
    who: PlayerRel,
    player: PlayerId,
) -> bool {
    crate::casting::player_locks::affects_player(state, effect, who, player)
}

/// Whether `blocker` may block a creature with shadow though it has none
/// itself (CR 702.28b, 609.4).
pub(crate) fn blocks_despite_shadow(state: &GameState, blocker: &GameObject) -> bool {
    holds(state, blocker, StaticRule::BlocksDespiteShadow)
}

/// Whether `blocker` may block `attacker` as though it had reach (CR 702.9b,
/// 609.4).
pub(crate) fn blocks_as_though_with_reach(
    state: &GameState,
    blocker: &GameObject,
    attacker: &GameObject,
) -> bool {
    const ANY: StaticRule = StaticRule::BlocksAsThoughWithReach(&Filter::Any);
    of_kind(state, ANY).any(|(effect, rule)| {
        matches!(rule, StaticRule::BlocksAsThoughWithReach(attackers)
            if payload_names(state, effect, attackers, attacker))
            && crate::effects::applies_to(state, effect, blocker)
    })
}

/// Whether a rule keeps `attachment` from being attached to `host`
/// (CR 301.5c, 701.3b, 704.5n).
pub(crate) fn cant_be_attached_to(
    state: &GameState,
    attachment: &GameObject,
    host: &GameObject,
) -> bool {
    const ANY: StaticRule = StaticRule::CantBeAttachedTo(&Filter::Any);
    of_kind(state, ANY).any(|(effect, rule)| {
        matches!(rule, StaticRule::CantBeAttachedTo(hosts)
            if payload_names(state, effect, hosts, host))
            && crate::effects::applies_to(state, effect, attachment)
    })
}

/// Whether a cost with the tap or untap symbol of `object`'s own ability is
/// refused because the creature came under its controller's control this turn
/// (CR 302.6, 702.10c).
pub(crate) fn too_new_to_tap(state: &GameState, object: &GameObject) -> bool {
    crate::combat::summoning_sick(state, object)
        && !holds(state, object, StaticRule::ActivatesAsThoughWithHaste)
}

/// How many more lands than one `player` may play on their turn by such a rule
/// (CR 305.2). Two of them add up.
pub(crate) fn extra_land_plays(state: &GameState, player: PlayerId) -> u8 {
    const ANY: StaticRule = StaticRule::ExtraLandPlays {
        who: PlayerRel::You,
        count: 1,
    };
    of_kind(state, ANY).fold(0, |total: u8, (effect, rule)| match rule {
        StaticRule::ExtraLandPlays { who, count } if names_player(state, effect, who, player) => {
            total.saturating_add(count)
        }
        _ => total,
    })
}

const PAY_INSTEAD: StaticRule = StaticRule::AlternativeActivationCost {
    kind: ActivatedAbilityKind::Equip,
    cost: &Cost::FREE,
    first_each_turn: false,
};

/// Whether any ability in this game has let a player pay another activation
/// cost instead: the one bit an ordinary game asks for each price.
pub(crate) fn may_pay_instead(state: &GameState) -> bool {
    state.effects.may_have_rules(PAY_INSTEAD.bit())
}

/// The cost `player` may pay rather than the one `ability` of `source` prints
/// (CR 118.9), the oldest where several say so: only one of them can stand in
/// for a cost (CR 118.9a).
pub(crate) fn alternative_activation_cost(
    state: &GameState,
    player: PlayerId,
    source: &GameObject,
    ability: &AbilityDef,
) -> Option<&'static Cost> {
    of_kind(state, PAY_INSTEAD).find_map(|(effect, rule)| {
        let StaticRule::AlternativeActivationCost {
            kind,
            cost,
            first_each_turn,
        } = rule
        else {
            return None;
        };
        let said_of_all = matches!(effect.filter, EffectFilter::Dsl(Filter::Any));
        (kind.names(ability)
            && names_player(state, effect, PlayerRel::You, player)
            && (said_of_all || crate::effects::applies_to(state, effect, source))
            && !(first_each_turn && state.per_turn.keyword_activated(player, kind)))
        .then_some(cost)
    })
}

/// How many times more than once each power-up ability of `object` can be
/// activated.
pub(crate) fn extra_power_ups(state: &GameState, object: &GameObject) -> usize {
    of_kind(state, StaticRule::PowerUpOnceMore)
        .filter(|(effect, _)| crate::effects::applies_to(state, effect, object))
        .count()
}

/// The players and permanents only so many creatures can attack, each with the
/// strictest number said of it (CR 508.1c), a permanent once per permanent.
pub(crate) fn attack_caps(state: &GameState) -> Vec<(Defender, usize)> {
    let mut caps: Vec<(Defender, usize)> = Vec::new();
    let mut cap = |defender, count: u8| match caps.iter_mut().find(|(d, _)| *d == defender) {
        Some((_, least)) => *least = (*least).min(usize::from(count)),
        None => caps.push((defender, usize::from(count))),
    };
    for (effect, rule) in of_kind(state, StaticRule::YouAreAttackedByAtMost(0)) {
        if let StaticRule::YouAreAttackedByAtMost(count) = rule
            && names_player(state, effect, PlayerRel::You, effect.controller)
        {
            cap(Defender::Player(effect.controller), count);
        }
    }
    for (effect, rule) in of_kind(state, StaticRule::AttackedByAtMost(0)) {
        let StaticRule::AttackedByAtMost(count) = rule else {
            continue;
        };
        for id in state.battlefield_seen() {
            let Some(object) = state.object(id) else {
                continue;
            };
            let types = object.characteristics().types;
            let defender = if types.contains(TypeSet::BATTLE) {
                Defender::Battle(id)
            } else if types.contains(TypeSet::PLANESWALKER) {
                Defender::Planeswalker(id)
            } else {
                continue;
            };
            if crate::effects::applies_to(state, effect, object) {
                cap(defender, count);
            }
        }
    }
    caps
}

/// Whether a rule keeps `player` from searching libraries (CR 701.23, 101.2).
pub(crate) fn cant_search_libraries(state: &GameState, player: PlayerId) -> bool {
    const ANY: StaticRule = StaticRule::CantSearchLibraries {
        who: PlayerRel::You,
    };
    of_kind(state, ANY).any(|(effect, rule)| {
        matches!(rule, StaticRule::CantSearchLibraries { who }
            if names_player(state, effect, who, player))
    })
}

/// How many loyalty abilities of `object` a player may activate each turn
/// (CR 606.3).
pub(crate) fn loyalty_activations(state: &GameState, object: &GameObject) -> usize {
    1 + usize::from(holds(state, object, StaticRule::LoyaltyTwice))
}

/// Whether `player` activates equip abilities any time they could cast an
/// instant.
pub(crate) fn equips_as_an_instant(state: &GameState, player: PlayerId) -> bool {
    of_kind(state, StaticRule::EquipsAsAnInstant).any(|(effect, _)| effect.controller == player)
}

/// Whether `player` can't play `land` from where it is (CR 101.2).
pub(crate) fn cant_play_land(state: &GameState, player: PlayerId, land: &GameObject) -> bool {
    const ANY: StaticRule = StaticRule::CantPlayLands {
        who: PlayerRel::You,
        cards: &Filter::Any,
    };
    of_kind(state, ANY).any(|(effect, rule)| {
        matches!(rule, StaticRule::CantPlayLands { who, cards }
            if names_player(state, effect, who, player)
                && payload_names(state, effect, cards, land))
    })
}

const CANT_ACTIVATE: StaticRule = StaticRule::CantActivate {
    who: PlayerRel::You,
    sources: &Filter::Any,
    which: Activations::Every,
};

/// Whether any ability in this game has forbidden activations by such a rule.
pub(crate) fn may_forbid_activations(state: &GameState) -> bool {
    state.effects.may_have_rules(CANT_ACTIVATE.bit())
}

/// Whether `player` can't activate `ability` of `source`; `None` is the mana
/// ability of a basic land type (CR 305.6, 602.5).
pub(crate) fn cant_activate(
    state: &GameState,
    player: PlayerId,
    source: &GameObject,
    ability: Option<&AbilityDef>,
    mana: bool,
) -> bool {
    of_kind(state, CANT_ACTIVATE).any(|(effect, rule)| {
        matches!(rule, StaticRule::CantActivate { who, sources, which }
            if which.names(ability, mana)
                && names_player(state, effect, who, player)
                && payload_names(state, effect, sources, source))
    })
}

/// Whether `creature` can't be tapped to crew a Vehicle.
pub(crate) fn cant_crew(state: &GameState, creature: &GameObject) -> bool {
    holds(state, creature, StaticRule::CantCrew)
}
