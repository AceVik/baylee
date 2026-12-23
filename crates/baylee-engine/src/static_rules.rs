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

use crate::effects::ContinuousEffect;
use crate::object::GameObject;
use crate::state::GameState;
use baylee_cards_dsl::{Filter, Modifier, PlayerRel, StaticRule};
use baylee_core::ids::PlayerId;

mod lane_mixed2;
pub(crate) use lane_mixed2::{
    cant_become_untapped, damage_of_power, station_power, stays_without_loyalty, tapped_worth,
    triggers_again,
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
fn payload_names(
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
