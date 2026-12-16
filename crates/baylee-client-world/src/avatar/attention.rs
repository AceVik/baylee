//! Short-lived attention belongs to the actor. A costume is shared, so
//! storing gaze there would turn every twin towards the same visitor.

use bevy::prelude::*;

/// Angular target in head space. A figure facing away cannot glance
/// through its shoulder. Losing focus softly returns to the resting pose.
pub(super) fn glance(window: &Window, yaw: f32) -> Vec2 {
    let Some(cursor) = window.cursor_position().filter(|_| window.focused) else {
        return Vec2::ZERO;
    };
    let size = window.size().max(Vec2::ONE);
    let delta = (cursor / size - vec2(0.5, 0.32)) * vec2(0.38, 0.16);
    delta.clamp(vec2(-0.19, -0.06), vec2(0.19, 0.09)) * yaw.cos().max(0.)
}

#[derive(Clone, Copy, Default)]
pub(super) struct Attention {
    pub gaze: Vec2,
    pub engaged: f32,
    pub talking: f32,
}

impl Attention {
    /// Smooth both the turn towards the visitor and the release of the
    /// gesture. Hold the last beat while fading out to avoid a wrist snap.
    pub fn advance(&mut self, dt: f32, gaze: Vec2, speaking: bool) {
        let weight = 1. - (-6.5 * dt).exp();
        self.gaze = self.gaze.lerp(gaze, weight);
        if speaking {
            self.engaged += (1. - self.engaged) * weight;
            self.talking += dt;
        } else {
            self.engaged *= 1. - weight;
            if self.engaged < 0.0001 {
                self.engaged = 0.;
                self.talking = 0.;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glance_is_bounded_and_follows_only_when_facing_the_screen() {
        let mut window = Window {
            focused: true,
            ..default()
        };
        window.set_cursor_position(Some(window.size() * 0.98));
        let aim = glance(&window, 0.);
        assert!(aim.x > 0.15 && aim.x < 0.2 && (0.08..0.1).contains(&aim.y));
        assert_eq!(glance(&window, std::f32::consts::PI), Vec2::ZERO);
        window.focused = false;
        assert_eq!(glance(&window, 0.), Vec2::ZERO);
    }

    #[test]
    fn response_is_frame_rate_independent_and_rearms_after_a_conversation() {
        let mut slow = Attention::default();
        let mut fast = Attention::default();
        let target = vec2(0.18, 0.08);
        for _ in 0..15 {
            slow.advance(1. / 30., target, true);
            for _ in 0..4 {
                fast.advance(1. / 120., target, true);
            }
        }
        assert!(fast.gaze.distance(slow.gaze) < 1e-5);
        assert!((fast.engaged - slow.engaged).abs() < 1e-5);
        assert!((fast.talking - slow.talking).abs() < 1e-5);
        fast.advance(0.05, Vec2::ZERO, false);
        assert!((0.6..0.8).contains(&fast.engaged));
        fast.advance(2., Vec2::ZERO, false);
        assert_eq!((fast.engaged, fast.talking), (0., 0.));
    }
}
