//! "With cycling", "with flashback", "it has convoke": whether an object has
//! an ability a keyword names, as it is printed or because something gives it
//! (CR 702.1, 113.3).

use baylee_cards_dsl::{
    AbilityDef, Effect, FaceDef, Filter, KeywordSet, Layer, Modifier, NamedAbility,
};

use crate::object::{Characteristics, GameObject, Status};
use crate::state::{CardLookup, GameState};

/// Whether `obj` has the ability `named`. `now` is what it is at the moment of
/// asking, which within the layers is further than what it last was.
pub(super) fn has(
    state: &GameState,
    obj: &GameObject,
    now: &Characteristics,
    named: NamedAbility,
) -> bool {
    match named {
        // Typecycling is a cycling ability too (CR 702.29f).
        NamedAbility::Cycling => {
            obj.abilities(state.bases.as_ref())
                .iter()
                .any(AbilityDef::is_cycling)
                || crate::effects::granted_activated(state, obj.id)
                    .any(|granted| granted.definition.is_cycling())
        }
        NamedAbility::Flashback => {
            printed(state, obj, |face| face.flashback.is_some())
                || crate::casting::flashback_granted(state, obj.id)
        }
        // Disturb is printed on the front, and kept with the back it casts.
        NamedAbility::Disturb => {
            keeps_its_text(obj)
                && card(state, obj).is_some_and(|def| def.faces.iter().any(|face| face.disturb))
        }
        NamedAbility::Convoke => {
            printed(state, obj, |face| face.convoke)
                || obj.characteristics().keywords.contains(KeywordSet::CONVOKE)
        }
        NamedAbility::Cascade => {
            obj.abilities(state.bases.as_ref()).iter().any(
                |ability| matches!(ability, AbilityDef::Triggered { effects, .. } if **effects == [Effect::Cascade]),
            ) || state.effects.iter().any(|fx| {
                matches!(fx.modifier, Modifier::GrantCascade(n) if n > 0)
                    && crate::effects::applies_to(state, fx, obj)
            })
        }
        NamedAbility::Mutate => printed(state, obj, |face| face.mutate.is_some()),
        NamedAbility::Any => any(state, obj, now),
    }
}

/// Keyword bits that stand for a sentence about the object. Written on it
/// they are an ability of its own; said by something else they are not.
const SENTENCES: KeywordSet = KeywordSet::UNBLOCKABLE
    .union(KeywordSet::UNCOUNTERABLE)
    .union(KeywordSet::CANT_BLOCK)
    .union(KeywordSet::CANT_ATTACK);

/// Whether `obj` has an ability of any kind (CR 113.3): one it prints, one a
/// basic land type gives it (CR 305.6), or one an effect grants.
fn any(state: &GameState, obj: &GameObject, now: &Characteristics) -> bool {
    let said = SENTENCES.difference(obj.base.keywords);
    let has_its_text = now.abilities_lost.is_none() && !now.rules_text_lost;
    !now.keywords.difference(said).is_empty()
        || has_its_text
            && (!obj.printed_abilities(state.bases.as_ref()).is_empty()
                || !obj.status.contains(Status::FACE_DOWN)
                    && face(state, obj).is_some_and(says_more_than_keywords))
        || !crate::casting::basic_land_colors(now).is_empty()
        || state.effects.iter().any(|fx| {
            gives_an_ability(&fx.modifier)
                // An ability given to what has none would take away its own
                // reason (CR 613.8); no card does, and asking would not end.
                && !fx.filter.filter().is_some_and(asks_for_any)
                && crate::effects::applies_to(state, fx, obj)
        })
}

/// Whether a face prints an ability that is neither in its list nor among its
/// keywords: an additional cost, flashback, how it enters. Compared with a
/// face that has only what is not rules text, so that a new field counts.
fn says_more_than_keywords(face: &FaceDef) -> bool {
    *face
        != FaceDef {
            name: face.name,
            mana_cost: face.mana_cost,
            types: face.types,
            supertypes: face.supertypes,
            subtypes: face.subtypes,
            power: face.power,
            toughness: face.toughness,
            loyalty: face.loyalty,
            defense: face.defense,
            keywords: face.keywords,
            color_indicator: face.color_indicator,
            castable_from_hand: face.castable_from_hand,
            adventure: face.adventure,
            omen: face.omen,
            flip: face.flip,
            meld_partner: face.meld_partner,
            ..FaceDef::DEFAULT
        }
}

/// Whether a continuous effect gives what it affects an ability that its
/// projected keywords do not show.
fn gives_an_ability(modifier: &Modifier) -> bool {
    match modifier {
        Modifier::AddKeyword(_)
        | Modifier::RemoveKeyword(_)
        | Modifier::LoseKeywords
        | Modifier::LoseAllLandwalk
        | Modifier::LoseAllBandsWithOther
        | Modifier::CantHaveKeywords(_)
        | Modifier::LoseAllAbilities
        | Modifier::LoseAllOtherAbilities
        | Modifier::AddKeywordIfCountersAtLeast { .. }
        | Modifier::CantActivateArtifacts
        | Modifier::LoseAbility(_) => false,
        Modifier::LandwalkMatching(_)
        | Modifier::LandwalkOfSubtype { .. }
        | Modifier::BandsWithOther(_) => true,
        other => other.layer() == Layer::Ability,
    }
}

fn asks_for_any(filter: &Filter) -> bool {
    match filter {
        Filter::WithAbility(NamedAbility::Any) => true,
        Filter::And(parts) | Filter::Or(parts) => parts.iter().any(asks_for_any),
        Filter::Not(inner) => asks_for_any(inner),
        _ => false,
    }
}

/// An object turned face down or without its abilities has none of them.
fn keeps_its_text(obj: &GameObject) -> bool {
    let now = obj.characteristics();
    !obj.status.contains(Status::FACE_DOWN) && !now.rules_text_lost && now.abilities_lost.is_none()
}

fn card<'a>(state: &'a GameState, obj: &GameObject) -> Option<&'a baylee_cards_dsl::CardDef> {
    state.bases.card(obj.printed_face()?.card())
}

fn face<'a>(state: &'a GameState, obj: &GameObject) -> Option<&'a FaceDef> {
    obj.printed_face()
        .zip(card(state, obj))
        .and_then(|(face, def)| def.faces.get(usize::from(face.face())))
}

fn printed(state: &GameState, obj: &GameObject, asks: impl Fn(&FaceDef) -> bool) -> bool {
    keeps_its_text(obj) && face(state, obj).is_some_and(asks)
}
