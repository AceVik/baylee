//! Continuous, monotonic easing between the three feedback states. One set
//! of coefficients per frame serves all controls, including toggle tracks.
use bevy::{
    ecs::system::SystemParam,
    input_focus::{InputFocus, InputFocusVisible},
    picking::hover::{Hovered, PickingInteraction},
    prelude::*,
    ui::{InteractionDisabled, Pressed},
};

use crate::{focus::Stop, motion::exp_step};

/// The shell draws a ring only when keyboard navigation is visible. The
/// pointer can own focus too, but should leave no glow after it departs.
#[derive(SystemParam)]
pub struct FeedbackFocus<'w> {
    focused: Option<Res<'w, InputFocus>>,
    visible: Option<Res<'w, InputFocusVisible>>,
}

impl FeedbackFocus<'_> {
    pub(crate) fn entity(&self) -> Option<Entity> {
        self.focused
            .as_deref()
            .filter(|_| self.visible.as_ref().is_some_and(|visible| visible.0))
            .and_then(InputFocus::get)
    }
}

pub(crate) type InteractionState<'a> = (
    Option<&'a PickingInteraction>,
    Option<&'a Hovered>,
    Has<Pressed>,
    Has<InteractionDisabled>,
    Option<&'a Stop>,
);

pub(crate) fn target(
    (interaction, hovered, pressed, disabled, _): (
        Option<&PickingInteraction>,
        Option<&Hovered>,
        bool,
        bool,
        Option<&Stop>,
    ),
    focused: bool,
) -> f32 {
    if disabled {
        0.
    } else if pressed || matches!(interaction, Some(PickingInteraction::Pressed)) {
        -1.
    } else if hovered.is_some_and(Hovered::get)
        || matches!(interaction, Some(PickingInteraction::Hovered))
    {
        1.
    } else if focused {
        0.62
    } else {
        0.
    }
}

pub(crate) struct Response {
    light: f32,
    press: f32,
    release: f32,
    cool: f32,
}

impl Response {
    pub(crate) fn new(dt: f32, still: bool) -> Self {
        Self {
            light: exp_step(23., dt, still),
            // From a full hover, reach the pressed side within one 60 Hz
            // frame. The softer return has no overshoot or queued bounce.
            press: exp_step(65., dt, still),
            release: exp_step(32., dt, still),
            cool: exp_step(super::FEEL_RATE, dt, still),
        }
    }

    pub(crate) fn approach(&self, from: f32, target: f32) -> f32 {
        let step = if target < 0. {
            self.press
        } else if from < 0. {
            self.release
        } else if target < from {
            self.cool
        } else {
            self.light
        };
        if step == 0. {
            return from;
        }
        let next = from + (target - from) * step;
        if (next - target).abs() < 0.001 {
            target
        } else {
            next
        }
    }
}
