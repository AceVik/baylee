//! Project one object's characteristics through the prepared layer plan.

use super::{
    LayerPlan, applies, apply, apply_pt_counters, next_type_effect, prohibited_keywords, pt_count,
    restrictions, update_intrinsic_mana_summary,
};
use crate::{
    eval,
    object::{BasePt, Characteristics, GameObject},
    state::GameState,
};
use baylee_cards_dsl::{KeywordSet, LAYERS, Layer, Modifier};
use baylee_core::{
    ids::PlayerId,
    types::{SubtypeSet, TypeSet},
};
use smallvec::SmallVec;

/// A pre-entry projection is on the battlefield only in the hypothetical
/// object. Its own CDA is not yet in the battlefield's static-effect table.
fn prospective_entry_pt_cda(state: &GameState, obj: &GameObject) -> Option<Modifier> {
    if obj.zone != crate::zone::Zone::Battlefield
        || !state.entries.contains(obj.id)
        || state
            .object(obj.id)
            .is_none_or(|live| live.zone == crate::zone::Zone::Battlefield)
    {
        return None;
    }
    obj.printed_abilities(state.bases.as_ref())
        .iter()
        .find_map(|ability| match ability {
            baylee_cards_dsl::AbilityDef::Static(sa)
                if sa.filter == baylee_cards_dsl::Filter::This
                    && sa.condition.is_none()
                    && matches!(
                        sa.modifier,
                        Modifier::CharacteristicPT { .. }
                            | Modifier::CharacteristicPTSeparate { .. }
                    ) =>
            {
                Some(sa.modifier)
            }
            _ => None,
        })
}

pub(crate) fn recompute_cow<'a>(
    state: &GameState,
    obj: &'a GameObject,
    plan: &LayerPlan,
) -> (std::borrow::Cow<'a, Characteristics>, PlayerId, bool) {
    recompute_observing(state, obj, plan, |_, _, _| {})
}

/// Keeps the base power and toughness beside the projection from the first
/// effect on that moves them, so the filter of a later one can ask.
fn keep_base_pt(c: &mut std::borrow::Cow<'_, Characteristics>, set_pt: Option<BasePt>) {
    if let Some(base) = set_pt
        && c.base_pt.is_none()
        && (base.power != c.power || base.toughness != c.toughness)
    {
        c.to_mut().base_pt = Some(base);
    }
}

#[allow(clippy::too_many_lines)]
pub(super) fn recompute_observing<'a>(
    state: &GameState,
    obj: &'a GameObject,
    plan: &LayerPlan,
    mut applied: impl FnMut(Layer, &super::ContinuousEffect, &Characteristics),
) -> (std::borrow::Cow<'a, Characteristics>, PlayerId, bool) {
    // CR 406.3a: a face-down card in exile has no characteristics, including
    // its printed characteristic-defining abilities.
    if obj.zone == crate::zone::Zone::Exile && obj.status.contains(crate::object::Status::FACE_DOWN)
    {
        return (
            std::borrow::Cow::Borrowed(&obj.base),
            obj.base_controller,
            false,
        );
    }
    let mut c: std::borrow::Cow<'a, Characteristics> = std::borrow::Cow::Borrowed(&obj.base);
    // CR 202.3e: on the stack, X is the number chosen for it.
    let want_x = if obj.zone == crate::zone::Zone::Stack {
        obj.x_value
    } else {
        0
    };
    if c.x_on_stack != want_x {
        c.to_mut().x_on_stack = want_x;
    }
    // "As long as this permanent's dash cost was paid, it has haste"
    // (CR 702.109a): an ability of the permanent itself, so it is there
    // before any effect applies and an effect that removes abilities
    // (layer 6) removes it too.
    if obj.riders.contains(&crate::object::Rider::Dashed) && !c.keywords.contains(KeywordSet::HASTE)
    {
        c.to_mut().keywords = c.keywords.union(KeywordSet::HASTE);
    }
    if obj.zone == crate::zone::Zone::Battlefield {
        // CR 702.136a: choosing haste for Riot grants haste indefinitely while
        // on the battlefield.
        if obj.riders.contains(&crate::object::Rider::RiotHaste)
            && !c.keywords.contains(KeywordSet::HASTE)
        {
            c.to_mut().keywords = c.keywords.union(KeywordSet::HASTE);
        }
        // CR 701.60c: a suspected permanent has menace and "This creature
        // can't block" for as long as it's suspected.
        if obj.riders.contains(&crate::object::Rider::Suspected) {
            let keywords = c
                .keywords
                .union(KeywordSet::MENACE)
                .union(KeywordSet::CANT_BLOCK);
            if keywords != c.keywords {
                c.to_mut().keywords = keywords;
            }
        }
    }
    // Layer 2 starts from the *base* controller, not from whatever the
    // last refresh projected: an effect that has since ended must leave
    // no trace.
    let mut controller = obj.base_controller;
    let mut read_board = false;
    // CR 613.6: an effect that began in layer 4 continues on the same
    // objects in layer 7b. This belongs to this projection, never the game
    // state: the next refresh starts from the copiable values again.
    let mut animations: SmallVec<[u32; 4]> = SmallVec::new();
    let all = state.effects.as_slice();
    let mut prohibited = KeywordSet::EMPTY;
    let mut max_ability_ts = 0_u64;
    let mut changeling_defined = false;
    let mut stated = KeywordSet::EMPTY;
    // CR 208.4b: what layers 7a and 7b made of power and toughness.
    let mut set_pt: Option<BasePt> = None;
    for layer in LAYERS {
        // CR 208.5: a creature nothing gave a power or toughness has 0, and
        // what modifies them adds to that.
        // COMPAT(rules_revision 10): below it counters were added to nothing.
        if layer == Layer::PtModify
            && state.rules_revision >= 10
            && obj.zone == crate::zone::Zone::Battlefield
            && c.types.contains(TypeSet::CREATURE)
            && (c.power.is_none() || c.toughness.is_none())
        {
            let c = c.to_mut();
            c.power.get_or_insert(0);
            c.toughness.get_or_insert(0);
        }
        if layer == Layer::PtModify && state.per_turn.track_base_pt.0 {
            if c.base_pt.is_some() {
                c.to_mut().base_pt = None;
            }
            set_pt = Some(BasePt {
                power: c.power,
                toughness: c.toughness,
            });
        }
        if layer == Layer::Text {
            // Text changes affect the type line and printed/copied keywords
            // here, before type-setting effects and later ability grants.
            let text = eval::live_context(state, obj.id).text;
            if text != crate::text_changes::TextChangeMap::IDENTITY {
                let old_types = c.subtypes;
                let new_types = text.land_types(old_types);
                let new_keywords = text.keywords(c.keywords);
                if new_types != old_types || new_keywords != c.keywords {
                    let c_mut = c.to_mut();
                    c_mut.subtypes = new_types;
                    if new_types != old_types {
                        update_intrinsic_mana_summary(state, obj, c_mut, old_types);
                    }
                    c_mut.keywords = new_keywords;
                }
            }
        }
        // CR 702.73a, CR 613.3: changeling defines a characteristic, so it
        // applies before every other effect of this layer, and one that sets
        // or takes creature types is not undone by it.
        // COMPAT(rules_revision 6): below it the types came back at the end.
        if layer == Layer::Type
            && state.rules_revision >= 6
            && c.keywords.contains(KeywordSet::CHANGELING)
        {
            changeling_defined = true;
            if !c.subtypes.contains_all(SubtypeSet::ALL_CREATURE) {
                c.to_mut().subtypes = c.subtypes.union(SubtypeSet::ALL_CREATURE);
            }
        }
        if layer == Layer::Type
            && obj.riders.contains(&crate::object::Rider::Bestowed)
            && matches!(
                obj.zone,
                crate::zone::Zone::Stack | crate::zone::Zone::Battlefield
            )
        {
            let c_mut = c.to_mut();
            let old_subtypes = c_mut.subtypes;
            c_mut.types = c_mut
                .types
                .difference(TypeSet::CREATURE)
                .union(TypeSet::ENCHANTMENT);
            if !c_mut.types.contains(TypeSet::KINDRED) {
                c_mut.subtypes = c_mut.subtypes.difference(SubtypeSet::ALL_CREATURE);
            }
            c_mut
                .subtypes
                .insert(baylee_core::generated::subtypes::enchantment::AURA);
            if c_mut.subtypes != old_subtypes {
                update_intrinsic_mana_summary(state, obj, c_mut, old_subtypes);
            }
            c_mut.power = None;
            c_mut.toughness = None;
        }
        if layer == Layer::Type
            && obj.zone == crate::zone::Zone::Battlefield
            && !obj.status.contains(crate::object::Status::PHASED_OUT)
            && state.is_ring_bearer(obj.id)
        {
            let c_mut = c.to_mut();
            c_mut.supertypes = c_mut
                .supertypes
                .union(baylee_core::types::SupertypeSet::LEGENDARY);
        }
        if layer == Layer::Type
            && obj.zone == crate::zone::Zone::Battlefield
            && obj.riders.contains(&crate::object::Rider::ImpendingPaid)
        {
            read_board = true;
            if obj.counters.get(baylee_cards_dsl::CounterKind::Time) >= 1 {
                let c_mut = c.to_mut();
                let old_subtypes = c_mut.subtypes;
                c_mut.types = c_mut.types.difference(TypeSet::CREATURE);
                if !c_mut.types.contains(TypeSet::KINDRED) {
                    c_mut.subtypes = c_mut.subtypes.difference(SubtypeSet::ALL_CREATURE);
                }
                if c_mut.subtypes != old_subtypes {
                    update_intrinsic_mana_summary(state, obj, c_mut, old_subtypes);
                }
                c_mut.power = None;
                c_mut.toughness = None;
            }
        }
        if !plan.layer(layer).is_empty() {
            let dynamic_types = layer == Layer::Type && plan.conditional_animation;
            let mut remaining: SmallVec<[u32; 16]> = if dynamic_types {
                plan.layer(layer).into()
            } else {
                SmallVec::new()
            };
            for ordered_idx in plan.candidates(layer, obj.id) {
                let idx = if dynamic_types {
                    next_type_effect(state, obj, &c, all, &mut remaining)
                } else {
                    ordered_idx
                };
                let fx = &all[idx as usize];
                // CR 613.1: each layer sees the characteristics as modified by
                // every earlier layer, so the filter is evaluated against the
                // in-progress projection — an "all creatures get +1/+1" anthem
                // has to see a land that layer 4 just animated.
                let animation = crate::artifact_animation::animates(fx.modifier);
                let carried = crate::artifact_animation::carries_its_set(fx.modifier);
                let applies_now = if carried && layer != Layer::Type {
                    animations.contains(&idx)
                } else {
                    applies(state, fx, obj, &c)
                        && (!animation || !c.types.contains(TypeSet::CREATURE))
                };
                if applies_now {
                    prohibited = prohibited.union(prohibited_keywords(&fx.modifier));
                    stated = stated.union(restrictions::stated(state, fx, obj, layer));
                    if carried && layer == Layer::Type {
                        animations.push(idx);
                    }
                    if layer == Layer::Ability {
                        max_ability_ts = max_ability_ts.max(fx.timestamp);
                    }
                    #[cfg(any(test, feature = "test-support"))]
                    crate::ability_log::static_applied(fx);
                    let c_mut = c.to_mut();
                    apply(
                        c_mut,
                        &mut controller,
                        fx,
                        state,
                        obj,
                        &mut read_board,
                        layer,
                    );
                    // CR 613.8: when an ability-removing effect waits on a
                    // later-timestamp dependency (e.g. "creatures with flying
                    // lose all abilities" after a later "creatures have
                    // flying"), every layer-6 grant applied before it in the
                    // dependency order is wiped, not only older timestamps.
                    if layer == Layer::Ability
                        && matches!(
                            fx.modifier,
                            Modifier::LoseAllAbilities
                                | Modifier::AnimateNoncreatureArtifact
                                | Modifier::AnimateNoncreatureArtifactWithoutAbilitiesUntilEndOfTurnAfterDeparture
                        )
                    {
                        c_mut.abilities_lost = Some(Characteristics::lost_at(max_ability_ts));
                    }
                    // A prohibited grant must not be visible to later filters either.
                    c_mut.keywords = c_mut.keywords.difference(prohibited);
                    keep_base_pt(&mut c, set_pt);
                    let c_mut = c.to_mut();
                    applied(layer, fx, c_mut);
                }
            }
        }
        // CR 613.11: a rule another object states about this one is applied
        // after its characteristics are settled, whatever took its abilities.
        if layer == Layer::Ability && !stated.difference(c.keywords).is_empty() {
            c.to_mut().keywords = c.keywords.union(stated);
        }
        // CR 702.98a: "This permanent can't block as long as it has a +1/+1
        // counter on it." Evaluated after layer-6 effects so losing Unleash
        // (e.g. Dress Down) restores the ability to block.
        if layer == Layer::Ability
            && obj.zone == crate::zone::Zone::Battlefield
            && c.keywords.contains(KeywordSet::UNLEASH)
        {
            read_board = true;
            if obj.counters.get(baylee_cards_dsl::CounterKind::P1P1) >= 1
                && !prohibited.contains(KeywordSet::CANT_BLOCK)
                && !c.keywords.contains(KeywordSet::CANT_BLOCK)
            {
                c.to_mut().keywords = c.keywords.union(KeywordSet::CANT_BLOCK);
            }
        }
        // CR 604.3: a characteristic-defining P/T works in every zone. On
        // the battlefield it is a registered static and applied above; off
        // it, nothing is registered, so the card applies its own here.
        if layer == Layer::PtCda
            && let Some(modifier) = state.off_battlefield_pt_cda(obj).or_else(|| {
                // COMPAT(rules_revision 1): below it an arrival was judged
                // without its own characteristic-defining P/T (CR 614.12).
                if state.rules_revision < 1 || c.rules_text_lost || c.abilities_lost.is_some() {
                    None
                } else {
                    prospective_entry_pt_cda(state, obj)
                }
            })
        {
            let context = eval::live_context(state, obj.id);
            match modifier {
                Modifier::CharacteristicPT {
                    count,
                    toughness_plus,
                } => {
                    let n = pt_count(state, obj, &c, controller, count, context, &mut read_board);
                    let c_mut = c.to_mut();
                    c_mut.power = Some(n);
                    c_mut.toughness = Some(n.saturating_add(i16::from(toughness_plus)));
                }
                Modifier::CharacteristicPTSeparate { power, toughness } => {
                    let p = pt_count(state, obj, &c, controller, power, context, &mut read_board);
                    let t = pt_count(
                        state,
                        obj,
                        &c,
                        controller,
                        toughness,
                        context,
                        &mut read_board,
                    );
                    let c_mut = c.to_mut();
                    c_mut.power = Some(p);
                    c_mut.toughness = Some(t);
                }
                _ => unreachable!("registered characteristic definition"),
            }
        }
        if layer == Layer::PtCounters && !obj.counters.is_empty() {
            apply_pt_counters(&mut c, obj, state);
            keep_base_pt(&mut c, set_pt);
        }
    }
    if c.base_pt
        .is_some_and(|base| base.power == c.power && base.toughness == c.toughness)
    {
        c.to_mut().base_pt = None;
    }
    // Changeling (CR 702.73) that a later layer gave: every creature type, in
    // eight word ORs.
    if !changeling_defined
        && c.keywords.contains(KeywordSet::CHANGELING)
        && !c.subtypes.contains_all(SubtypeSet::ALL_CREATURE)
    {
        c.to_mut().subtypes = c.subtypes.union(SubtypeSet::ALL_CREATURE);
    }
    if state.effects.may_guard_permanents() {
        controller = crate::permanent_guards::permitted_controller(state, obj, &c, controller);
        read_board = true;
    }
    (c, controller, read_board)
}
