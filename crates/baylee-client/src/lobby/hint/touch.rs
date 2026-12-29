//! A thumb must be able to leave the screen before the explanation goes away.

use super::Hinted;
use bevy::prelude::*;

// Keep the change-detection wrapper until the comparison is complete.
pub(super) fn update(hint: &mut ResMut<Hinted>, current: Option<(Entity, Vec2, &str)>) {
    let current = current.filter(|(_, _, text)| !text.is_empty());
    if hint.by_touch == current.is_some()
        && hint.source == current.map(|(e, ..)| e)
        && hint.text.as_deref() == current.map(|(_, _, text)| text)
        && current.is_none_or(|(_, at, _)| at == hint.at)
        && hint.dismissed.is_none()
    {
        return;
    }
    **hint = Hinted {
        source: current.map(|(e, ..)| e),
        text: current.map(|(_, _, text)| text.to_owned()),
        at: current.map_or(Vec2::ZERO, |(_, at, _)| at),
        by_touch: current.is_some(),
        epoch: hint.epoch.wrapping_add(1),
        ..default()
    };
}

pub(super) struct Placement {
    pub left: Val,
    pub right: Val,
    pub top: Val,
    pub bottom: Val,
    pub above: bool,
    pub width: f32,
    pub padding: UiRect,
    pub font: f32,
}

/// Coordinates are UI units. Keep the reading size and the thumb clearance
/// in logical window points even on a scaled 1280 × 720 canvas. A phone gets
/// smaller letters on a wider sheet: held to its middle a long sentence still
/// has to end inside the window.
pub(super) fn placement(at: Vec2, canvas: Vec2, inset: Vec2, scale: f32, small: f32) -> Placement {
    let unit = scale.max(0.25).recip();
    let above = at.y > canvas.y * 0.46;
    let (widest, letters) = if canvas.y * scale < 500. {
        (460., 13.)
    } else {
        (348., 15.)
    };
    let gap = 38. * unit;
    let edge = inset.x + 10. * unit;
    let width = (canvas.x - 2. * edge).clamp(1., widest * unit);
    let start =
        (at.x.min(canvas.x - at.x) - 48. * unit).clamp(edge, (canvas.x - edge - width).max(edge));
    let (left, right) = if at.x > canvas.x * 0.5 {
        (Val::Auto, px(start))
    } else {
        (px(start), Val::Auto)
    };
    let (top, bottom) = if above {
        (Val::Auto, px(canvas.y - at.y + gap))
    } else {
        (px(at.y + gap), Val::Auto)
    };
    Placement {
        left,
        right,
        top,
        bottom,
        above,
        width,
        padding: UiRect::axes(px(13. * unit), px(9. * unit)),
        font: small.max(letters * unit),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cutouts_fingers_and_the_canvas_fit_leave_a_readable_hint() {
        for scale in [0.45, 0.54, 1., 1.5] {
            let canvas = Vec2::new(844., 390.) / scale;
            let inset = Vec2::new(56., 20.) / scale;
            let a = placement(Vec2::ZERO, canvas, inset, scale, 12.);
            let b = placement(canvas, canvas, inset, scale, 12.);
            assert!(!a.above && b.above);
            assert_eq!(a.left, b.right);
            assert_eq!(a.top, b.bottom);
            assert!(matches!(a.left, Val::Px(x) if x >= inset.x && x+a.width <= canvas.x-inset.x));
            assert!(a.font * scale >= 12.99);
        }
    }
}
