//! A tap chooses, a hold inspects, a swipe belongs to the scroller.
use super::{
    CardVisual, ChoiceButton, Duel, HoverSource, HoverSpot, Interaction, find_in_lineage,
    lineage_bearer,
};
use crate::hud::{ChoicePreview, HandCardVisual, StackRowCard};
use crate::touch::{
    SLOP, Touched,
    reading::{Area, Hit},
};
use baylee_core::ids::ObjectId;
use bevy::ecs::system::SystemParam;
use bevy::picking::{hover::HoverMap, pointer::PointerId};
use bevy::prelude::*;

mod stack;

/// Input that owns a press inside the choice drawer.
#[derive(SystemParam)]
pub struct ChoicePresses<'w, 's> {
    pub(super) buttons: Query<'w, 's, &'static ChoiceButton>,
    previews: Query<'w, 's, &'static ChoicePreview>,
    touches: Option<Res<'w, Touches>>,
    help: Option<Res<'w, crate::ui_button::TouchHelp>>,
}

impl ChoicePresses<'_, '_> {
    /// Whether a finger's click ends a hold.
    pub(super) fn held(&self, click: &PointerClick) -> bool {
        crate::ui_button::held_long(click, self.help.as_deref())
    }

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
            && ((preview.is_some() && self.held(click)) || self.dragged(click))
        {
            return false;
        }
        // A change of block aim may put another card at the same row index.
        preview.is_none_or(|p| crate::choices::preview_object(duel, button.index) == Some(p.object))
    }
}

type RebuiltRow = Or<(With<HandCardVisual>, With<ChoicePreview>)>;

/// The clock of one stationary touch on a card, independent of mouse focus.
#[derive(SystemParam)]
pub struct ChoiceTouch<'w, 's> {
    touches: Option<Res<'w, Touches>>,
    clock: Option<Res<'w, Time<Real>>>,
    touched: Option<ResMut<'w, Touched>>,
    hand: Query<'w, 's, &'static HandCardVisual>,
    hand_rows: Query<'w, 's, (), With<crate::hud::HandRowCard>>,
    stack: stack::StackSwipe<'w, 's>,
    rows: Query<'w, 's, Entity, RebuiltRow>,
    toggles: Query<'w, 's, &'static crate::hud::stack::StackGroupToggle>,
    scrollbars: Query<'w, 's, &'static bevy::ui_widgets::Scrollbar>,
}

impl ChoiceTouch<'_, '_> {
    pub(super) fn held(
        &mut self,
        hovers: Option<&HoverMap>,
        previews: &Query<&ChoicePreview>,
        cards: &Query<&CardVisual>,
        parents: &Query<&ChildOf>,
        duel: &mut Duel,
        ui: Option<&UiScale>,
    ) -> Option<(Entity, ObjectId, Vec2, HoverSource)> {
        let touches = self.touches.as_deref()?;
        let now = self.clock.as_deref()?.elapsed();
        let touched = self.touched.as_mut()?;
        if touched.reading.idle() && touches.iter().next().is_none() {
            return None;
        }
        let at = |e| {
            if find_in_lineage(e, &self.toggles, parents).is_some()
                || find_in_lineage(e, &self.scrollbars, parents).is_some()
            {
                return None;
            }
            let (row, object, source) = if let Some((row, p)) = lineage_bearer(e, previews, parents)
            {
                (row, p.object, HoverSource::HeldChoice)
            } else if let Some((row, p)) = lineage_bearer(e, &self.hand, parents) {
                let source = if self.stack.rows.contains(row) {
                    HoverSource::HeldStack
                } else {
                    HoverSource::HeldHand
                };
                (row, p.object, source)
            } else {
                let (row, p) = lineage_bearer(e, cards, parents)?;
                (row, p.object, HoverSource::HeldTable)
            };
            let zone = duel
                .view
                .as_ref()
                .and_then(|view| super::hover_zone(view, object));
            Some(Hit {
                row,
                object,
                source,
                zone,
                area: if self.hand_rows.contains(row) {
                    Area::Hand
                } else if source == HoverSource::HeldStack
                    || (source == HoverSource::HeldHand
                        && parents
                            .iter_ancestors(row)
                            .any(|e| self.stack.rows.contains(e)))
                {
                    Area::Stack
                } else {
                    Area::Other
                },
            })
        };
        let under = |pointer| {
            if duel.inspection.consumed(pointer) || duel.tear.is_some() {
                return None;
            }
            hovers?.get(&pointer)?.keys().copied().find_map(at)
        };
        let resolve = |hit: Hit| {
            if duel.tear.is_some() {
                return None;
            }
            if at(hit.row) == Some(hit) {
                return Some(hit);
            }
            // Opening the preview rebuilds the UI, including the row the
            // finger started on. A sideways slide may now be over another
            // card. Follow only the original object, role and zone.
            self.rows.iter().find_map(|row| {
                let next = Hit { row, ..hit };
                (at(row) == Some(next)).then_some(next)
            })
        };
        let frame = touched
            .bypass_change_detection()
            .reading
            .update(touches, now, under, resolve);
        let scale = ui.map_or(1., |u| u.0.max(f32::EPSILON));
        if frame.hand_scroll.abs() > f32::EPSILON {
            duel.hand_scroll = (duel.hand_scroll + frame.hand_scroll / scale).max(0.);
        }
        if let Some((row, by)) = frame.stack_scroll {
            self.stack.drag(row, by / scale, parents);
        }
        frame
            .held
            .map(|(hit, at)| (hit.row, hit.object, at, hit.source))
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
