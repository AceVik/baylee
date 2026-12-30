//! The rules of the lane "mixed2": power that is tapped for, loyalty of zero,
//! negative power in combat and abilities that trigger once more.

use super::{holds, of_kind};
use crate::effects::{ContinuousEffect, EffectFilter, applies_to, applies_to_snapshot};
use crate::event::JournalEntry;
use crate::object::GameObject;
use crate::state::GameState;
use crate::zone::Zone;
use baylee_cards_dsl::{Modifier, StaticRule, TapPower, TapUse};
use baylee_core::generated::subtypes::artifact;
use baylee_core::ids::ObjectId;

/// Whether `object` stays on the battlefield with no loyalty (CR 704.5i).
pub(crate) fn stays_without_loyalty(state: &GameState, object: &GameObject) -> bool {
    holds(state, object, StaticRule::StaysWithoutLoyalty)
}

/// The combat damage a creature assigns by its own power (CR 510.1a): none by
/// a negative one, unless a rule reads it as though it were positive.
pub(crate) fn damage_of_power(state: &GameState, object: &GameObject, power: i16) -> i16 {
    if power < 0 && holds(state, object, StaticRule::NegativePowerDealsDamage) {
        power.saturating_neg()
    } else {
        power
    }
}

/// How many more times than once a triggered ability of `source` triggers
/// (CR 603.2d).
///
/// An ability that triggers as its permanent leaves looks back (CR 603.10a):
/// `entry` identifies the instruction and the state keeps the effects that
/// applied to that incarnation just before it.
pub(crate) fn triggers_again(
    state: &GameState,
    source: &GameObject,
    entry: Option<&JournalEntry>,
) -> u32 {
    const RULE: StaticRule = StaticRule::TriggersAgain;
    if !state.effects.may_have_rules(RULE.bit()) {
        return 0;
    }
    // COMPAT(rules_revision 8): below it the surviving rules and those
    // of a departed source count together for the entire batch.
    if state.rules_revision >= crate::trigger::ended_grants::REVISION
        && let Some(entry) = entry.filter(|e| crate::trigger::ended_grants::is_departure(e))
    {
        let count = state
            .departure_at(entry.seq)
            .into_iter()
            .flat_map(|span| &span.grants)
            .filter(|grant| {
                grant.effect.modifier == Modifier::Rule(RULE)
                    && grant
                        .recipient(source.id)
                        .is_some_and(|r| r.identity.version == source.version)
            })
            .count();
        return u32::try_from(count).unwrap_or(u32::MAX);
    }
    let left = entry
        .filter(|e| {
            matches!(e.event, crate::event::GameEvent::ZoneChanged { object, .. }
                if object == source.id)
        })
        .and_then(|e| e.departure.as_ref())
        .map(|departure| departure.version);
    let says = |fx: &ContinuousEffect| match fx.filter {
        EffectFilter::ObjectIs(id, version) if id == source.id && left == Some(version) => true,
        _ => applies_to(state, fx, source),
    };
    let now = state
        .effects
        .iter()
        .filter(|fx| fx.modifier == Modifier::Rule(RULE));
    let then = state
        .ltb_trigger_grants
        .iter()
        .filter(|fx| fx.modifier == Modifier::Rule(RULE));
    let ended = |fx: &ContinuousEffect| match fx.filter {
        EffectFilter::ObjectIs(id, version) => {
            id == source.id && (version == source.version || left == Some(version))
        }
        _ => false,
    };
    let count = now.filter(|fx| says(fx)).count() + then.filter(|fx| ended(fx)).count();
    u32::try_from(count).unwrap_or(u32::MAX)
}

/// Whether a rule about `said` is about being tapped for `act`.
fn covers(said: TapUse, act: TapUse) -> bool {
    said == act || (said == TapUse::Station && act == TapUse::StationSpacecraft)
}

/// What `object` is worth when it is tapped for `act` in place of `power`, and
/// whether that is its toughness, which nothing said about its power changes.
pub(crate) fn tapped_worth(
    state: &GameState,
    object: &GameObject,
    act: TapUse,
    power: i32,
) -> (i32, bool) {
    worth(state, object, act, power, applies_to)
}

fn worth(
    state: &GameState,
    object: &GameObject,
    act: TapUse,
    power: i32,
    names: fn(&GameState, &ContinuousEffect, &GameObject) -> bool,
) -> (i32, bool) {
    const ANY: StaticRule = StaticRule::TapsWithPower {
        uses: &[],
        value: TapPower::Toughness,
    };
    let toughness = i32::from(object.characteristics().toughness.unwrap_or(0));
    let (mut times, mut more) = (1i32, 0i32);
    for (effect, rule) in of_kind(state, ANY) {
        let StaticRule::TapsWithPower { uses, value } = rule else {
            continue;
        };
        if !uses.iter().any(|&said| covers(said, act)) || !names(state, effect, object) {
            continue;
        }
        match value {
            TapPower::Toughness => return (toughness, true),
            TapPower::ToughnessIfGreater if toughness > power => return (toughness, true),
            TapPower::ToughnessIfGreater => {}
            TapPower::More(by) => more = more.saturating_add(i32::from(by)),
            TapPower::Times(by) => times = times.saturating_mul(i32::from(by)),
        }
    }
    (power.saturating_mul(times).saturating_add(more), false)
}

/// The power a station ability of `station` counts of the creature that was
/// tapped for it (CR 702.184a, 702.184c), as the ability on the stack
/// `paid_on` resolves.
///
/// A creature that is gone is asked as it last existed (CR 608.2h), under the
/// rules in play now: what it or another permanent said about the power left
/// with the one that said it.
pub(crate) fn station_power(state: &GameState, paid_on: ObjectId, station: ObjectId) -> u32 {
    let plain = crate::eval::tapped_power(state, paid_on);
    let act = if state
        .object(station)
        .is_some_and(|o| o.characteristics().subtypes.contains(artifact::SPACECRAFT))
    {
        TapUse::StationSpacecraft
    } else {
        TapUse::Station
    };
    let Some((tapped, version)) = state
        .object(paid_on)
        .and_then(|o| o.paid.as_ref())
        .and_then(|paid| paid.tapped)
    else {
        return plain;
    };
    let Some(object) = state.object_or_departed(tapped) else {
        return plain;
    };
    let (worth, _) = if object.zone == Zone::Battlefield && object.version == version {
        let power = i32::from(object.characteristics().power.unwrap_or(0));
        worth(state, object, act, power, applies_to)
    } else {
        let Some(as_it_was) = as_it_left(state, object) else {
            return plain;
        };
        let power = i32::from(as_it_was.characteristics().power.unwrap_or(0));
        worth(state, &as_it_was, act, power, |state, fx, gone| {
            crate::effects::source_is_present(state, fx) && applies_to_snapshot(state, fx, gone)
        })
    };
    u32::try_from(worth).unwrap_or(0)
}

/// `object` as it was when it left the battlefield, if that was its last move.
fn as_it_left(state: &GameState, object: &GameObject) -> Option<GameObject> {
    let was = state.last_known_characteristics(object.id)?;
    let mut gone = object.clone();
    *gone.base_mut() = was.clone();
    gone.cache.clear();
    if let Some((_, controller)) = state
        .ltb_controllers
        .iter()
        .find(|(id, _)| *id == object.id)
    {
        gone.set_controller(*controller);
    }
    if let Some((_, counters)) = state.ltb_counters.iter().find(|(id, _)| *id == object.id) {
        gone.counters = counters.clone();
    }
    gone.zone = Zone::Battlefield;
    Some(gone)
}
