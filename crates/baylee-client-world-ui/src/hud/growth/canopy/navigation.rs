//! Camera and selection live across snapshot rebuilds. Only the graph layer
//! moves during navigation. Selecting a talent animates its illustration,
//! leaving the button itself and its pointer target in place.
use super::{EXTENT, diameter, point};
use crate::input::{Draft, Panel};
use baylee_client_kit::motion::{self, ReduceMotion};
use baylee_world_protocol::rpg::Talent;
use bevy::{
    ecs::system::SystemParam,
    input::mouse::{AccumulatedMouseScroll, MouseScrollUnit},
    prelude::*,
    window::PrimaryWindow,
};

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Lens {
    Out,
    Overview,
    In,
    Selection,
}

#[derive(Component)]
pub(crate) struct Viewport;

#[derive(Component)]
pub(crate) struct Layer;

#[derive(Component)]
pub(crate) struct SelectedArt;

#[derive(Clone, Copy, Debug, PartialEq)]
struct View {
    zoom: f32,
    offset: Vec2,
}

impl Default for View {
    fn default() -> Self {
        Self {
            zoom: 1.,
            offset: Vec2::ZERO,
        }
    }
}

impl View {
    fn scale(self, size: Vec2) -> f32 {
        (size / EXTENT).min_element() * self.zoom
    }

    fn bounded(mut self, size: Vec2) -> Self {
        let max = ((EXTENT * self.scale(size) - size) * 0.5).max(Vec2::ZERO);
        self.offset = self.offset.clamp(-max, max);
        self
    }

    fn transform(self, size: Vec2) -> UiTransform {
        UiTransform {
            scale: Vec2::splat(self.scale(size)),
            translation: Val2::px(self.offset.x, self.offset.y),
            ..default()
        }
    }
}

pub(crate) struct CameraState {
    shown: View,
    target: View,
    from: View,
    progress: f32,
    selection: f32,
    drag: Option<Vec2>,
    selected: Option<Talent>,
    size: Vec2,
}

impl Default for CameraState {
    fn default() -> Self {
        Self {
            shown: default(),
            target: default(),
            from: default(),
            progress: 1.,
            selection: 1.,
            drag: None,
            selected: None,
            size: Vec2::ZERO,
        }
    }
}

impl CameraState {
    fn aim(&mut self, view: View) {
        let next = view.bounded(self.size);
        if next != self.target {
            self.from = self.shown;
            self.target = next;
            self.progress = 0.;
        }
    }

    /// Keep wheel increments even if the previous one is still easing.
    /// Anchor to the point under the pointer in the *displayed* image.
    fn magnify(&mut self, amount: f32, anchor: Vec2) {
        let zoom = (self.target.zoom * amount).clamp(1., 3.5);
        let offset = anchor + (self.shown.offset - anchor) * (zoom / self.shown.zoom);
        self.aim(View { zoom, offset });
        self.drag = None;
    }

    fn reveal(&mut self, selected: Talent) {
        let scale = self.target.scale(self.size);
        let position = point(selected) * scale;
        let edge =
            (position + self.target.offset).abs() + Vec2::splat(diameter(selected) * scale * 0.5);
        if edge.cmpgt(self.size * 0.5).any() {
            self.aim(View {
                offset: -position,
                ..self.target
            });
        }
    }

    /// Recover the current selection even after panning away. Prefer a
    /// readable icon size and keep any closer zoom chosen by the player.
    fn focus(&mut self, selected: Talent) {
        let fit = View::default().scale(self.size);
        let zoom = (62. / (diameter(selected) * fit)).clamp(1.75, 3.5);
        let zoom = zoom.max(self.target.zoom);
        self.aim(View {
            zoom,
            offset: -point(selected) * fit * zoom,
        });
        self.drag = None;
    }

    fn select(&mut self, node: Talent) {
        if self.selected != Some(node) {
            if self.selected.is_some() {
                self.selection = 0.;
            }
            self.reveal(node);
            self.selected = Some(node);
        }
    }

    /// Stop at exactly the last displayed position on pointer down. Direct
    /// manipulation has no follow delay or drift on release.
    fn drag(&mut self, local: Vec2, start: bool) {
        if start {
            self.drag = Some(local - self.shown.offset);
            self.progress = 1.;
            self.target = self.shown;
        } else if let Some(origin) = self.drag {
            self.shown = View {
                offset: local - origin,
                ..self.shown
            }
            .bounded(self.size);
            self.target = self.shown;
        }
    }

    fn advance(&mut self, delta: f32, still: bool) {
        if self.progress < 1. {
            self.progress = motion::step(self.progress, motion::ZOOM_IN, delta, still);
            // One interpolation parameter keeps scale and translation in
            // lockstep, preserving the cursor anchor throughout the zoom.
            self.shown = if self.progress >= 1. {
                self.target
            } else {
                let t = 1. - (1. - self.progress).powi(3);
                View {
                    zoom: self.from.zoom + t * (self.target.zoom - self.from.zoom),
                    offset: self.from.offset.lerp(self.target.offset, t),
                }
                .bounded(self.size)
            };
        }
    }
}

#[derive(SystemParam)]
pub(crate) struct NavigationInput<'w, 's> {
    windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    wheel: Option<Res<'w, AccumulatedMouseScroll>>,
    mouse: Option<Res<'w, ButtonInput<MouseButton>>>,
    outside: Option<Res<'w, baylee_client_table::outside::OuterKeys>>,
    time: Res<'w, Time>,
    reduce: Option<Res<'w, ReduceMotion>>,
}

impl NavigationInput<'_, '_> {
    fn pointer(&self, state: &mut CameraState, frame: &ComputedNode, pose: &UiGlobalTransform) {
        if self.outside.as_ref().is_some_and(|keys| keys.report) {
            state.drag = None;
            return;
        }
        let Some(at) = self
            .windows
            .single()
            .ok()
            .filter(|window| window.focused)
            .and_then(Window::physical_cursor_position)
        else {
            state.drag = None;
            return;
        };
        let local = (at - pose.translation) * frame.inverse_scale_factor();
        let inside = frame.contains_point(*pose, at);
        if let Some(mouse) = self.mouse.as_deref() {
            if mouse.pressed(MouseButton::Left) {
                state.drag(local, inside && mouse.just_pressed(MouseButton::Left));
            } else {
                state.drag = None;
            }
        }
        if inside
            && let Some(wheel) = self.wheel.as_deref()
            && wheel.delta.y.is_finite()
            && wheel.delta.y != 0.
        {
            let steps = match wheel.unit {
                MouseScrollUnit::Line => wheel.delta.y,
                MouseScrollUnit::Pixel => wheel.delta.y / 70.,
            };
            state.magnify(1.20_f32.powf(steps.clamp(-4., 4.)), local);
        }
    }
}

pub(crate) fn navigate(
    mut draft: ResMut<Draft>,
    input: NavigationInput,
    viewport: Query<(&ComputedNode, &UiGlobalTransform), With<Viewport>>,
    mut layers: Query<&mut UiTransform, With<Layer>>,
    mut selected: Query<&mut UiTransform, (With<SelectedArt>, Without<Layer>)>,
    mut state: Local<CameraState>,
) {
    let Panel::Growth(page) = draft.panel else {
        if state.selected.is_some() {
            *state = default();
        }
        return;
    };
    let (Ok((frame, pose)), Ok(mut layer)) = (viewport.single(), layers.single_mut()) else {
        state.drag = None;
        return;
    };
    if frame.size().min_element() > 0. {
        let size = frame.size() * frame.inverse_scale_factor();
        if state.size != size {
            state.size = size;
            state.shown = state.shown.bounded(size);
            state.target = state.target.bounded(size);
            state.drag = None;
        }
        input.pointer(&mut state, frame, pose);
    }
    if state.size.min_element() == 0. {
        // First layout has no physical bounds yet.
        layer.set_if_neq(UiTransform::from_scale(Vec2::splat(0.001)));
        return;
    }
    state.select(page.node);
    if draft.lens.is_some() {
        match draft.lens.take() {
            Some(Lens::In) => {
                let anchor = point(page.node) * state.shown.scale(state.size) + state.shown.offset;
                state.magnify(1.35, anchor);
                state.reveal(page.node);
            }
            Some(Lens::Out) => state.magnify(1. / 1.35, Vec2::ZERO),
            Some(Lens::Overview) => state.magnify(0., Vec2::ZERO),
            Some(Lens::Selection) => state.focus(page.node),
            None => {}
        }
    }
    let still = ReduceMotion::on(input.reduce.as_deref());
    let delta = input.time.delta_secs();
    state.advance(delta, still);
    layer.set_if_neq(state.shown.transform(state.size));
    if state.selection < 1. {
        state.selection = motion::step(state.selection, motion::ZOOM_IN, delta, still);
        if let Ok(mut art) = selected.single_mut() {
            let scale = 0.5 + 0.5 * motion::opening(state.selection);
            art.set_if_neq(UiTransform::from_scale(Vec2::splat(scale)));
        }
    }
}
