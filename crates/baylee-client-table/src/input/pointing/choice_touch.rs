//! A tap chooses, a hold inspects, a swipe belongs to the scroller.
use super::{
    CardVisual, ChoiceButton, Duel, HoverSource, HoverSpot, Interaction, find_in_lineage,
    lineage_bearer,
};
use crate::hud::ChoicePreview;
use baylee_core::ids::ObjectId;
use bevy::ecs::system::SystemParam;
use bevy::picking::{hover::HoverMap, pointer::PointerId};
use bevy::prelude::*;
use std::time::Duration;

pub(super) const HOLD: Duration = Duration::from_millis(380);
const SLOP: f32 = 9.;

/// Input that owns a press inside the choice drawer.
#[derive(SystemParam)]
pub struct ChoicePresses<'w, 's> {
    pub(super) buttons: Query<'w, 's, &'static ChoiceButton>,
    previews: Query<'w, 's, &'static ChoicePreview>,
    touches: Option<Res<'w, Touches>>,
}

impl ChoicePresses<'_, '_> {
    pub(super) fn dragged(&self, click: &PointerClick) -> bool {
        let PointerId::Touch(id) = click.pointer.id else {
            return false;
        };
        self.touches
            .as_ref()
            .and_then(|touches| touches.get_released(id))
            .is_some_and(|touch| touch.distance().length_squared() > SLOP * SLOP)
    }

    pub(super) fn accepts(
        &self,
        duel: &Duel,
        click: &PointerClick,
        button: &ChoiceButton,
        parents: &Query<&ChildOf>,
    ) -> bool {
        if button.decision_id != duel.interaction.as_ref().and_then(Interaction::decision_id) {
            return false;
        }
        let preview = find_in_lineage(click.entity, &self.previews, parents);
        if matches!(click.pointer.id, PointerId::Touch(_))
            && ((preview.is_some() && click.duration >= HOLD) || self.dragged(click))
        {
            return false;
        }
        // A change of block aim may put another card at the same row index.
        preview.is_none_or(|p| crate::choices::preview_object(duel, button.index) == Some(p.object))
    }
}

/// The clock of one stationary touch on a card, independent of mouse focus.
#[derive(SystemParam)]
pub struct ChoiceTouch<'w, 's> {
    touches: Option<Res<'w, Touches>>,
    clock: Option<Res<'w, Time<Real>>>,
    started: Local<'s, Option<(u64, Entity, Duration)>>,
}

impl ChoiceTouch<'_, '_> {
    pub(super) fn held(
        &mut self,
        hovers: Option<&HoverMap>,
        previews: &Query<&ChoicePreview>,
        cards: &Query<&CardVisual>,
        parents: &Query<&ChildOf>,
        duel: &Duel,
    ) -> Option<(Entity, ObjectId, Vec2, HoverSource)> {
        let touches = self.touches.as_deref()?;
        let now = self.clock.as_deref()?.elapsed();
        let old = self.started.take();
        for (&pointer, entities) in &hovers?.0 {
            let PointerId::Touch(id) = pointer else {
                continue;
            };
            let Some(touch) = touches.get_pressed(id) else {
                continue;
            };
            if duel.inspection.consumed(pointer) || touch.distance().length_squared() > SLOP * SLOP
            {
                continue;
            }
            if let Some((row, object, source)) = entities.keys().find_map(|&e| {
                lineage_bearer(e, previews, parents)
                    .map(|(row, card)| (row, card.object, HoverSource::Choice))
                    .or_else(|| {
                        lineage_bearer(e, cards, parents)
                            .map(|(row, card)| (row, card.object, HoverSource::HeldTable))
                    })
            }) {
                let start = old
                    .filter(|&(finger, entity, _)| id == finger && row == entity)
                    .map_or(now, |(_, _, t)| t);
                *self.started = Some((id, row, start));
                return (now.saturating_sub(start) >= HOLD)
                    .then(|| (row, object, touch.position(), source));
            }
        }
        None
    }
}

/// Anchor the large print beside the whole tile, accounting for UI and DPI
/// scales just like a row in the zone browser.
pub(super) fn choice_spot(
    row: Entity,
    at: Vec2,
    nodes: &Query<(&ComputedNode, &UiGlobalTransform)>,
    ui: Option<&UiScale>,
) -> HoverSpot {
    if let Ok((node, place)) = nodes.get(row)
        && node.size().min_element() > 0.
    {
        let scale = node.inverse_scale_factor * ui.map_or(1., |s| s.0);
        return HoverSpot::Card(Rect::from_center_size(
            place.translation * scale,
            node.size() * scale,
        ));
    }
    HoverSpot::Point(at)
}

#[cfg(test)]
mod tests;
