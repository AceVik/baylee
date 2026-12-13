//! Measured placement of the seat's detail card.
use super::{Panel, motion, scale};
use bevy::prelude::*;

/// Wait for measured glyphs, then anchor once at the real transformed edge
/// of the owner. Never feed an animated size back into the anchor.
pub(crate) fn place(
    mut commands: Commands,
    windows: Query<&Window>,
    ui: Option<Res<UiScale>>,
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    sources: Query<(&ComputedNode, &UiGlobalTransform)>,
    mut panels: Query<(
        Entity,
        &mut Panel,
        &ComputedNode,
        &mut Node,
        &mut Visibility,
        &mut UiTransform,
    )>,
) {
    let Ok((entity, mut panel, measured, mut node, mut visibility, mut transform)) =
        panels.single_mut()
    else {
        return;
    };
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    if let Some((t, from)) = panel.closing {
        let next = motion::step(t, motion::ZOOM_OUT, time.delta_secs(), still);
        transform.scale = Vec2::splat(from * motion::shutting(next));
        if next >= 1. {
            commands.entity(entity).try_despawn();
        } else {
            panel.closing = Some((next, from));
        }
        return;
    }
    let (Ok(window), Ok((owner, position))) = (windows.single(), sources.get(panel.source)) else {
        return;
    };
    let factor = measured.inverse_scale_factor() / ui.as_ref().map_or(1., |s| s.0.max(0.001));
    let canvas = scale::space(window, ui.as_deref());
    let size = measured.size() * factor;
    if size.min_element() <= 0. || owner.size().min_element() <= 0. {
        *visibility = Visibility::Hidden;
        return;
    }
    let axes = position.matrix2;
    let extent = (axes.x_axis.abs() * owner.size().x + axes.y_axis.abs() * owner.size().y) * factor;
    let rect = Rect::from_center_size(position.translation * factor, extent);
    let fit = ((canvas - Vec2::splat(24.)) / size)
        .min_element()
        .clamp(0.01, 1.);
    let at = baylee_client_kit::tooltip::detail_anchor(rect, size * fit, canvas)
        - size * ((1. - fit) * 0.5);
    if node.left != px(at.x) || node.top != px(at.y) {
        node.left = px(at.x);
        node.top = px(at.y);
        return;
    }
    visibility.set_if_neq(Visibility::Inherited);
    if panel.progress < 1. {
        panel.progress = motion::step(panel.progress, motion::ZOOM_IN, time.delta_secs(), still);
    }
    let scale = Vec2::splat(fit * motion::opening(panel.progress));
    if transform.scale != scale {
        transform.scale = scale;
    }
}
