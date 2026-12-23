//! [`Effect::PlayRemembered`]: a permission over the cards an instruction
//! around it remembered, with a price, a restriction or a number of uses.

#[allow(clippy::wildcard_imports)] // family modules share the resolve vocabulary
use super::*;
use crate::effects::{ContinuousEffect, EffectFilter, EffectOrigin};
use baylee_cards_dsl::Filter;

pub(super) fn exec(
    state: &mut GameState,
    res: &Resolution,
    filter: &'static Filter,
    grant: baylee_cards_dsl::ZonePlayGrant,
    duration: baylee_cards_dsl::Duration,
    limit: Option<u8>,
) {
    let you = res.controller;
    if limit == Some(0) || !wave14d::temp_duration_ready(state, res, duration, you) {
        return;
    }
    let Some(remembered) = res.subject.remembered_objects.clone() else {
        return;
    };
    let modifier = baylee_cards_dsl::Modifier::ZonePlayGrant(grant);
    let timestamp = state.next_timestamp();
    let mut made: Option<(baylee_core::ids::EffectId, baylee_core::ids::EffectId)> = None;
    for card in remembered.iter().map(|card| card.reference) {
        // A card that has moved on is another object (CR 400.7), and a token
        // or a copy of a spell is no card.
        if !subjects::is_current(state, card)
            || !state
                .object(card.object)
                .is_some_and(crate::object::GameObject::is_card)
        {
            continue;
        }
        let id = state.effects.register(ContinuousEffect {
            id: baylee_core::ids::EffectId::new(0),
            source: Some(res.source),
            controller: you,
            origin: EffectOrigin::Resolution,
            layer: modifier.layer(),
            timestamp,
            duration,
            filter: if *filter == Filter::Any {
                EffectFilter::ObjectIs(card.object, card.version)
            } else {
                EffectFilter::DslAbout(filter, card.object, card.version)
            },
            modifier,
        });
        made = Some((made.map_or(id, |(first, _)| first), id));
    }
    let Some((first, last)) = made else {
        return;
    };
    if let Some(uses) = limit {
        state.effects.share_uses(first, last, uses);
    }
    state.invalidate_projections();
    state.refresh_characteristics();
}
