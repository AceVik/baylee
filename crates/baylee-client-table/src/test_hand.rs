//! A mouse or a finger over an interface that is laid out and not drawn.
//!
//! It says what the window system says, and bevy's own picking finds what
//! lies there: which node is on top, what lets a press through and what a
//! carried card covers are the client's own, and a test need not know them.

use bevy::camera::{ComputedCameraValues, RenderTargetInfo};
use bevy::input::ButtonState;
use bevy::input::mouse::{MouseButton, MouseButtonInput};
use bevy::input::touch::{TouchInput, TouchPhase};
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use bevy::window::{CursorMoved, PrimaryWindow, WindowEvent, WindowFocused};
use std::time::Duration;

/// How long a frame of these tests lasts.
pub const FRAME: Duration = Duration::from_millis(16);

/// The window the interface of a laid out app stands in, and a clock that
/// goes on by [`FRAME`] with every update.
pub fn window(app: &mut App, size: Vec2) -> Entity {
    app.insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .add_systems(PostUpdate, show_what_is_not_hidden);
    let target_info = Some(RenderTargetInfo {
        physical_size: size.as_uvec2(),
        scale_factor: 1.0,
    });
    app.world_mut().spawn((
        Camera2d,
        bevy::ui::IsDefaultUiCamera,
        Camera {
            computed: ComputedCameraValues {
                target_info,
                ..default()
            },
            ..default()
        },
    ));
    let resolution = bevy::window::WindowResolution::new(size.x as u32, size.y as u32)
        .with_scale_factor_override(1.0);
    app.world_mut()
        .spawn((
            Window {
                resolution,
                ..default()
            },
            PrimaryWindow,
        ))
        .id()
}

/// Bevy hands visibility down with its renderer, which is not here.
pub fn show_what_is_not_hidden(mut nodes: Query<(&Visibility, &mut InheritedVisibility)>) {
    for (own, mut seen) in &mut nodes {
        seen.set_if_neq(if *own == Visibility::Hidden {
            InheritedVisibility::HIDDEN
        } else {
            InheritedVisibility::VISIBLE
        });
    }
}

/// Lets time go by.
pub fn wait(app: &mut App, time: Duration) {
    for _ in 0..time.as_millis().div_ceil(FRAME.as_millis()) {
        app.update();
    }
}

/// The window loses the keyboard, as it does when another comes before it.
pub fn look_away(app: &mut App, window: Entity) {
    app.world_mut()
        .get_mut::<Window>(window)
        .expect("a window")
        .focused = false;
    app.world_mut().write_message(WindowFocused {
        window,
        focused: false,
    });
    app.update();
}

/// A mouse, or one finger.
#[derive(Clone, Copy, Debug)]
pub struct Hand {
    window: Entity,
    finger: Option<u64>,
    at: Vec2,
}

impl Hand {
    /// The mouse of this window.
    pub const fn mouse(window: Entity) -> Self {
        Self {
            window,
            finger: None,
            at: Vec2::ZERO,
        }
    }

    /// A finger over it.
    pub const fn finger(window: Entity, id: u64) -> Self {
        Self {
            window,
            finger: Some(id),
            at: Vec2::ZERO,
        }
    }

    /// The mouse goes there, or the finger that is down.
    pub fn goes(&mut self, app: &mut App, to: Vec2) {
        self.at = to;
        if self.finger.is_some() {
            self.touches(app, TouchPhase::Moved);
            return;
        }
        let moved = CursorMoved {
            window: self.window,
            position: to,
            delta: None,
        };
        app.world_mut().write_message(moved.clone());
        app.world_mut()
            .write_message(WindowEvent::CursorMoved(moved));
        app.update();
    }

    /// Goes there in steps, as a hand does.
    pub fn travels(&mut self, app: &mut App, to: Vec2) {
        let from = self.at;
        for step in 1..=8_u8 {
            self.goes(app, from.lerp(to, f32::from(step) / 8.0));
        }
    }

    /// Presses here.
    pub fn presses(&mut self, app: &mut App, at: Vec2) {
        if self.finger.is_none() {
            self.goes(app, at);
        }
        self.goes_down(app, at);
    }

    /// Goes down here, where a mouse is already: all of it in one frame.
    pub fn goes_down(&mut self, app: &mut App, at: Vec2) {
        self.at = at;
        if self.finger.is_some() {
            self.touches(app, TouchPhase::Started);
        } else {
            self.clicks(app, ButtonState::Pressed);
        }
    }

    /// Lets go.
    pub fn lets_go(&mut self, app: &mut App) {
        if self.finger.is_some() {
            self.touches(app, TouchPhase::Ended);
        } else {
            self.clicks(app, ButtonState::Released);
        }
    }

    /// The system takes the finger away: a gesture of its own, or a call.
    pub fn is_taken_away(&mut self, app: &mut App) {
        self.touches(app, TouchPhase::Canceled);
    }

    fn touches(&self, app: &mut App, phase: TouchPhase) {
        let touch = TouchInput {
            phase,
            position: self.at,
            window: self.window,
            force: None,
            id: self.finger.expect("a finger"),
        };
        app.world_mut().write_message(touch);
        app.world_mut()
            .write_message(WindowEvent::TouchInput(touch));
        app.update();
    }

    fn clicks(&self, app: &mut App, state: ButtonState) {
        let click = MouseButtonInput {
            button: MouseButton::Left,
            state,
            window: self.window,
        };
        app.world_mut().write_message(click);
        app.world_mut()
            .write_message(WindowEvent::MouseButtonInput(click));
        app.update();
    }
}
