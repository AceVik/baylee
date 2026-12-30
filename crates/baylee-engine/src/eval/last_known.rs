//! What a permanent was as it last left the battlefield, for what asks after
//! it is gone (CR 603.10a, 608.2h).
//!
//! `COMPAT(rules_revision 6)`: below it these questions read the card where it
//! is now, which carries no counters and no attachments, so "if it has a
//! counter on it" and "an equipped creature dies" were always answered no.

use super::matches_with_context;
use crate::object::GameObject;
use crate::state::GameState;
use crate::text_changes::RuleContext;
use crate::zone::Zone;
use baylee_cards_dsl::Filter;
use baylee_core::ids::{ObjectId, PlayerId, SubtypeId};

const REVISION: u16 = 6;

/// Whether an attachment with `subtype` is on `obj`, or was as `obj` left the
/// battlefield.
pub(super) fn wears(state: &GameState, obj: &GameObject, subtype: SubtypeId) -> bool {
    // COMPAT(rules_revision 9): a returned host's new attachments could
    // also satisfy a question about its previous incarnation.
    if state.rules_revision >= 9
        && obj.zone == Zone::Battlefield
        && state
            .object(obj.id)
            .is_none_or(|now| now.version != obj.version)
    {
        return wore(state, obj, subtype);
    }
    let now = state.battlefield_seen().any(|id| {
        state.object(id).is_some_and(|worn| {
            worn.attached_to == Some(obj.id) && worn.characteristics().subtypes.contains(subtype)
        })
    });
    now || (state.rules_revision >= REVISION && wore(state, obj, subtype))
}

fn wore(state: &GameState, obj: &GameObject, subtype: SubtypeId) -> bool {
    let live = state
        .object(obj.id)
        .is_some_and(|now| now.zone == Zone::Battlefield && now.version == obj.version);
    if live {
        return false;
    }
    // A snapshot names its own departure; a card where it went to, the last.
    let worn = (obj.zone == Zone::Battlefield)
        .then(|| state.journal.departure_attachments(obj.id, obj.version))
        .flatten()
        .or_else(|| {
            let (_, worn) = state
                .ltb_attachments
                .iter()
                .find(|(host, _)| *host == obj.id)?;
            Some(worn.as_slice())
        });
    worn.is_some_and(|worn| {
        worn.iter().any(|&id| {
            state
                .last_known_characteristics(id)
                .or_else(|| {
                    state
                        .object_or_departed(id)
                        .map(GameObject::characteristics)
                })
                .is_some_and(|was| was.subtypes.contains(subtype))
        })
    })
}

/// What `source` is to the ability on top of the stack: the incarnation it
/// comes from, or that as it last existed (CR 113.7a, 608.2h), also when the
/// card has come back since.
fn source_of_ability(state: &GameState, source: ObjectId) -> Option<&GameObject> {
    let top = *state.zones.list(crate::zone::ZoneLocation::Stack).last()?;
    let ability = state.object(top)?;
    if ability.ability?.source != source {
        return None;
    }
    let version = ability.riders.iter().find_map(|rider| match *rider {
        crate::object::Rider::AbilitySourceVersion(version) => Some(version),
        _ => None,
    })?;
    state.damage_source(source, Some(version))
}

/// The incarnation the ability on top of the stack comes from, once the card
/// is no longer that one: what a comparison with a number of its source has to
/// ask then ("mana value X or less, where X is the number of counters on …").
pub(super) fn departed_source_version(state: &GameState, source: ObjectId) -> Option<u32> {
    if state.rules_revision < REVISION {
        return None;
    }
    let was = source_of_ability(state, source)?.version;
    state
        .object(source)
        .is_none_or(|now| now.version != was)
        .then_some(was)
}

/// The counters of `kind` on `source`, or that were on it as it left the
/// battlefield.
pub(super) fn counters(
    state: &GameState,
    source: ObjectId,
    kind: baylee_cards_dsl::CounterKind,
) -> Option<u16> {
    if state.rules_revision >= REVISION
        && let Some(was) = source_of_ability(state, source)
    {
        return Some(was.counters.get(kind));
    }
    let object = state.object(source)?;
    let was = (state.rules_revision >= REVISION && object.zone != Zone::Battlefield)
        .then(|| state.ltb_counters.iter().find(|(id, _)| *id == source))
        .flatten();
    Some(was.map_or_else(|| object.counters.get(kind), |(_, was)| was.get(kind)))
}

/// `Condition::SourceMatches` for the incarnation an ability came from:
/// `None` where the question is one for the object as it is now, because
/// nothing names an incarnation or because the filter asks where it is.
pub(super) fn source_matches(
    state: &GameState,
    filter: &Filter,
    you: PlayerId,
    context: RuleContext,
    version: Option<u32>,
) -> Option<bool> {
    // The reader guards a test on a permanent with a battlefield filter.
    // "If it is untapped" asks about that permanent as it last existed.
    // A real zone question ("if it is in exile") still reads the live card.
    // COMPAT(rules_revision 9): every guard used to force a live read.
    if state.rules_revision < REVISION
        || (asks_for_a_zone(filter) && (state.rules_revision < 9 || !permanent_property(filter)))
    {
        return None;
    }
    let was = state.damage_source(context.source, Some(version?))?;
    Some(matches_with_context(filter, state, was, you, context))
}

/// The incarnation the ability on top of the stack came from, if `source` is
/// that ability's source: "each creature that dealt damage to this creature"
/// is about the creature that died, though its card came back before the
/// ability resolved (CR 400.7).
pub(super) fn asked_by_its_own_ability(state: &GameState, source: ObjectId) -> Option<u32> {
    if state.rules_revision < REVISION {
        return None;
    }
    let &top = state.zones.list(crate::zone::ZoneLocation::Stack).last()?;
    let ability = state.object(top)?;
    if ability.ability.is_none_or(|loc| loc.source != source) {
        return None;
    }
    let version = ability
        .riders
        .iter()
        .find_map(|rider| match rider {
            crate::object::Rider::AbilitySourceVersion(version) => Some(*version),
            _ => None,
        })
        .or_else(|| state.recorded_ability_source(top).map(|r| r.version))?;
    // Only a permanent was dealt damage.
    state
        .source_object(baylee_core::ids::DamageSourceRef {
            object: source,
            version,
        })
        .filter(|was| was.zone == Zone::Battlefield)
        .map(|_| version)
}

/// Whether `obj`, a creature as it left the battlefield, was paired with
/// `source` until then (CR 702.95b). The first of the two to leave takes the
/// pairing off the other, so either's last state may be the one that has it.
///
/// `COMPAT(rules_revision 8)`: below it a pair was one no more as soon as one of
/// them was gone, for the abilities each had through it as well.
pub(super) fn was_paired(state: &GameState, source: ObjectId, obj: &GameObject) -> bool {
    if state.rules_revision < 8 || obj.zone != Zone::Battlefield {
        return false;
    }
    let is_there = state
        .object(obj.id)
        .is_some_and(|now| now.zone == Zone::Battlefield && now.version == obj.version);
    if is_there {
        return false;
    }
    let named_by_the_source = || {
        let &(_, version) = state.ltb_versions.iter().find(|(id, _)| *id == source)?;
        let was = state.source_object(baylee_core::ids::DamageSourceRef {
            object: source,
            version,
        })?;
        Some(was.paired_with_raw() == Some((obj.id, obj.version)))
    };
    obj.paired_with_raw()
        .is_some_and(|(partner, _)| partner == source)
        || named_by_the_source().unwrap_or(false)
}

pub(crate) fn permanent_property(filter: &Filter) -> bool {
    use baylee_cards_dsl::ZoneRef::Battlefield;
    use baylee_core::generated::subtypes::enchantment::AURA;
    matches!(
        filter,
        Filter::And(
            [Filter::InZone(Battlefield), Filter::Untapped]
                | [
                    Filter::InZone(Battlefield),
                    Filter::This,
                    Filter::PowerAtLeast(_)
                        | Filter::AttackedThisTurn
                        | Filter::Equipped
                        | Filter::Enchanted
                        | Filter::HasSubtype(AURA)
                        | Filter::Not(Filter::HasSubtype(AURA))
                ]
        )
    )
}

fn asks_for_a_zone(filter: &Filter) -> bool {
    match filter {
        Filter::InZone(_) => true,
        Filter::And(all) | Filter::Or(all) => all.iter().any(asks_for_a_zone),
        Filter::Not(inner) => asks_for_a_zone(inner),
        _ => false,
    }
}
