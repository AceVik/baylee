//! A street can be much busier than its width on the chart. Reserve the
//! actual projected pins first, then fit as many measured labels as possible.
//! Visibility doesn't affect layout, so moving a patrol never causes reflow.

use super::track::{Anchor, Subject};
use bevy::prelude::*;

#[derive(Component)]
pub(super) struct Frame;

#[derive(Component)]
pub(super) struct Caption {
    pub(super) priority: u8,
    pub(super) index: usize,
}

fn bounds(node: &ComputedNode, pose: &UiGlobalTransform) -> Rect {
    let (scale, _, center) = pose.to_scale_angle_translation();
    Rect::from_center_size(center, node.size() * scale.abs())
}

pub(super) fn place(
    frames: Query<(&ComputedNode, &UiGlobalTransform), With<Frame>>,
    pins: Query<(&Anchor, &ComputedNode, &UiGlobalTransform)>,
    mut labels: Query<(
        Entity,
        &Caption,
        &ComputedNode,
        &UiGlobalTransform,
        &mut Visibility,
    )>,
    mut used: Local<Vec<Rect>>,
    mut order: Local<Vec<(u8, usize, Entity)>>,
) {
    let Ok((node, at)) = frames.single() else {
        return;
    };
    let frame = bounds(node, at);
    used.clear();
    order.clear();
    for (anchor, node, at) in &pins {
        if anchor.chart.mini || matches!(anchor.subject, Subject::Ground | Subject::Slope) {
            continue;
        }
        used.push(bounds(node, at));
    }
    order.extend(
        labels
            .iter()
            .map(|(id, tag, ..)| (tag.priority, tag.index, id)),
    );
    order.sort_unstable();
    for &(_, _, id) in &*order {
        let Ok((_, _, node, at, mut visibility)) = labels.get_mut(id) else {
            continue;
        };
        let rect = bounds(node, at);
        if !rect.is_empty()
            && frame.contains(rect.min)
            && frame.contains(rect.max)
            && used.iter().all(|other| other.intersect(rect).is_empty())
        {
            used.push(rect);
            visibility.set_if_neq(Visibility::Inherited);
        } else {
            visibility.set_if_neq(Visibility::Hidden);
        }
    }
}
