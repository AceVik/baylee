//! Where a call stands on the glass, and the hand that moves it.
use super::{Calls, Placed, Size, draw::Surface};
use crate::shellkit::pointer::Grabbable;
use bevy::{
    math::Vec2,
    picking::{
        events::{PointerDrag, PointerDragEnd},
        pointer::PointerButton,
    },
    prelude::*,
};

/// The air between a call and the edge of the glass.
pub(super) const MARGIN: f32 = 12.;

/// `at`, moved so that a surface of `size` is whole on the glass.
pub(super) fn within(at: Vec2, size: Vec2, glass: Vec2) -> Vec2 {
    let most = (glass - size - MARGIN).max(Vec2::splat(MARGIN));
    at.clamp(Vec2::splat(MARGIN), most)
}

/// Carries the bar or the window. It stays where it is put for the session.
pub(super) fn carry(
    drags: Option<MessageReader<PointerDrag>>,
    ends: Option<MessageReader<PointerDragEnd>>,
    mut surfaces: Query<(&ComputedNode, &UiGlobalTransform, &mut Grabbable), With<Surface>>,
    calls: Res<Calls>,
    mut placed: ResMut<Placed>,
) {
    let (Some(mut drags), Some(mut ends)) = (drags, ends) else {
        return;
    };
    let placed = placed.bypass_change_detection();
    for drag in drags.read().filter(|d| d.button == PointerButton::Primary) {
        let Ok((node, place, mut grab)) = surfaces.get_mut(drag.entity) else {
            continue;
        };
        if calls.size == Size::Full {
            continue;
        }
        grab.held = true;
        let scale = node.inverse_scale_factor();
        let from = *placed
            .from
            .get_or_insert_with(|| (place.translation - node.size() / 2.) * scale);
        placed.at = Some(from + drag.distance);
    }
    for end in ends.read().filter(|e| e.button == PointerButton::Primary) {
        if let Ok((_, _, mut grab)) = surfaces.get_mut(end.entity) {
            grab.held = false;
            placed.from = None;
        }
    }
}

#[test]
fn a_call_is_always_whole_on_the_glass() {
    let glass = Vec2::new(1280., 720.);
    let size = Vec2::new(480., 270.);
    assert_eq!(within(Vec2::splat(-50.), size, glass), Vec2::splat(MARGIN));
    assert_eq!(
        within(Vec2::splat(9000.), size, glass),
        glass - size - MARGIN
    );
    // Larger than the glass: its head stays reachable.
    assert_eq!(
        within(Vec2::ZERO, Vec2::splat(4000.), glass),
        Vec2::splat(MARGIN)
    );
}
