//! A vertical swipe starts in the spell text and hands any remaining travel
//! to the stack list. Neither is a kit list: choice tiles already have their
//! own drag handler and must never reach this one.

use super::{Entity, Query, StackRowCard, SystemParam};
use crate::hud::{
    Scrolls, scrolled,
    stack::{StackBody, StackTextBox, StackTextRow},
};
use bevy::prelude::*;

type Surface = Or<(With<StackTextBox>, With<Scrolls>)>;
type Position = (&'static mut ScrollPosition, &'static ComputedNode);

#[derive(SystemParam)]
pub(super) struct StackSwipe<'w, 's> {
    pub rows: Query<'w, 's, Option<&'static StackTextRow>, With<StackRowCard>>,
    positions: Query<'w, 's, Position, Surface>,
    body: Query<'w, 's, Entity, With<StackBody>>,
}

impl StackSwipe<'_, '_> {
    pub fn drag(&mut self, row: Entity, by: f32, parents: &Query<&ChildOf>) {
        let entry = std::iter::once(row)
            .chain(parents.iter_ancestors(row))
            .find_map(|e| self.rows.get(e).ok().flatten());
        let mut left = by;
        if let Some(entry) = entry
            && let Ok((mut pos, node)) = self.positions.get_mut(entry.text_box)
        {
            left = move_by(&mut pos, node, left);
        }
        // A virtualised stack can have discarded the row where this drag
        // started. The table still owns exactly one list.
        if left.abs() > f32::EPSILON
            && let Some(panel) = parents
                .iter_ancestors(row)
                .find(|&e| self.positions.contains(e))
                .or_else(|| self.body.single().ok())
            && let Ok((mut pos, node)) = self.positions.get_mut(panel)
        {
            move_by(&mut pos, node, left);
        }
    }
}

fn move_by(pos: &mut ScrollPosition, node: &ComputedNode, by: f32) -> f32 {
    let before = pos.y;
    let after = scrolled(
        before,
        by,
        node.size().y,
        node.content_size().y,
        node.inverse_scale_factor(),
    );
    if (after - before).abs() > f32::EPSILON {
        pos.y = after;
    }
    by - (after - before)
}
