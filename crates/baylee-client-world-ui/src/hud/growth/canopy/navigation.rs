//! Pan a single layer. Wheel movement updates its transform, without
//! re-creating buttons, tooltips or any part of the rest of the HUD.
use super::{
    layout::{EXTENT, point},
    *,
};
use crate::input::{Draft, Panel};
use bevy::{
    input::mouse::{AccumulatedMouseScroll, MouseScrollUnit},
    window::PrimaryWindow,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Lens {
    Out,
    Overview,
    In,
}

#[derive(Component)]
pub(crate) struct Viewport;

#[derive(Component)]
pub(crate) struct Layer;

pub(crate) struct CameraState {
    zoom: f32,
    offset: Vec2,
    drag: Option<Vec2>,
    selected: Option<Talent>,
    size: Vec2,
}

impl Default for CameraState {
    fn default() -> Self {
        Self {
            zoom: 1.,
            offset: Vec2::ZERO,
            drag: None,
            selected: None,
            size: Vec2::ZERO,
        }
    }
}

impl CameraState {
    fn scale(&self) -> f32 {
        (self.size / EXTENT).min_element() * self.zoom
    }

    fn magnify(&mut self, amount: f32, anchor: Vec2) {
        let before = self.zoom;
        self.zoom = (before * amount).clamp(1., 3.5);
        self.offset = anchor + (self.offset - anchor) * (self.zoom / before);
        self.drag = None;
    }

    fn constrain(&mut self) {
        let max = ((EXTENT * self.scale() - self.size) * 0.5).max(Vec2::ZERO);
        self.offset = self.offset.clamp(-max, max);
    }

    fn reveal(&mut self, selected: Talent) {
        let position = point(selected) * self.scale();
        let limit = (self.size * 0.5 - Vec2::splat(56. * self.scale())).max(Vec2::ZERO);
        if (position + self.offset).abs().cmpgt(limit).any() {
            self.offset = -position;
        }
        self.selected = Some(selected);
    }
}

pub(crate) fn navigate(
    mut draft: ResMut<Draft>,
    windows: Query<&Window, With<PrimaryWindow>>,
    wheel: Option<Res<AccumulatedMouseScroll>>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    viewport: Query<(&ComputedNode, &UiGlobalTransform), With<Viewport>>,
    mut layers: Query<&mut UiTransform, With<Layer>>,
    mut state: Local<CameraState>,
) {
    let Panel::Growth(page) = draft.panel else {
        if state.selected.is_some() {
            *state = default();
        }
        return;
    };
    let (Ok((frame, pose)), Ok(mut layer), Ok(window)) =
        (viewport.single(), layers.single_mut(), windows.single())
    else {
        state.drag = None;
        return;
    };
    let physical = frame.inverse_scale_factor();
    if frame.size().min_element() > 0. {
        state.size = frame.size() * physical;
        if let Some(at) = window.physical_cursor_position().filter(|_| window.focused) {
            let local = (at - pose.translation) * physical;
            let inside = frame.contains_point(*pose, at);
            if let Some(mouse) = mouse {
                if inside && mouse.just_pressed(MouseButton::Left) {
                    state.drag = Some(local - state.offset);
                }
                if !mouse.pressed(MouseButton::Left) {
                    state.drag = None;
                } else if let Some(start) = state.drag {
                    state.offset = local - start;
                }
            }
            if inside
                && let Some(wheel) = wheel
                && wheel.delta.y != 0.
            {
                let steps = match wheel.unit {
                    MouseScrollUnit::Line => wheel.delta.y,
                    MouseScrollUnit::Pixel => wheel.delta.y / 70.,
                };
                state.magnify(1.20_f32.powf(steps.clamp(-4., 4.)), local);
            }
        } else {
            state.drag = None;
        }
    }
    if state.size.min_element() == 0. {
        // First layout has no physical bounds yet.
        *layer = UiTransform::from_scale(Vec2::splat(0.001));
        return;
    }
    if state.selected != Some(page.node) {
        state.reveal(page.node);
    }
    if draft.lens.is_some() {
        match draft.lens.take() {
            Some(Lens::In) => {
                let anchor = point(page.node) * state.scale() + state.offset;
                state.magnify(1.35, anchor);
                state.reveal(page.node);
            }
            Some(Lens::Out) => state.magnify(1. / 1.35, Vec2::ZERO),
            Some(Lens::Overview) => state.magnify(0., Vec2::ZERO),
            None => {}
        }
    }
    state.constrain();
    let next = UiTransform {
        scale: Vec2::splat(state.scale()),
        translation: Val2::px(state.offset.x, state.offset.y),
        ..default()
    };
    if *layer != next {
        *layer = next;
    }
}

#[test]
fn zoom_preserves_cursor_anchor_and_overview_fits_the_whole_graph() {
    let mut nav = CameraState {
        size: EXTENT,
        ..default()
    };
    let cursor = Vec2::new(180., -80.);
    nav.magnify(2., cursor);
    nav.constrain();
    assert_eq!(cursor * nav.scale() + nav.offset, cursor);
    nav.magnify(8., cursor);
    assert_eq!(nav.zoom, 3.5);
    nav.offset = Vec2::splat(4000.);
    nav.constrain();
    assert_eq!(nav.offset, EXTENT * 1.25);
    nav.magnify(0., cursor);
    nav.constrain();
    assert_eq!(nav.offset, Vec2::ZERO);
    assert_eq!(nav.scale(), 1.);
}
