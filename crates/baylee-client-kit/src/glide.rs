//! Move over the finished layout. Retarget from the current visual
//! position so that a second arrival cannot restart the first movement.
use crate::motion;
use bevy::prelude::*;

/// Remaining distance on the log's quiet ease-out curve.
pub fn remaining(t: f32) -> f32 {
    (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

/// A translation in logical pixels, independent of the layout's scale.
#[derive(Component, Clone, Copy, Debug)]
pub struct Glide {
    from: Vec2,
    t: f32,
}

impl Default for Glide {
    fn default() -> Self {
        Self {
            from: Vec2::ZERO,
            t: 1.0,
        }
    }
}

impl Glide {
    /// Positions in the same coordinate system, before the transform.
    pub fn retarget(&mut self, old: Vec2, new: Vec2) {
        self.from = self.offset() + (old - new);
        self.t = if self.from == Vec2::ZERO { 1.0 } else { 0.0 };
    }

    /// True until the last frame has been applied.
    pub fn moving(self) -> bool {
        self.t < 1.0
    }

    /// Advance by seconds. Reduced motion always settles immediately.
    pub fn advance(&mut self, span: f32, delta: f32, still: bool) {
        self.t = motion::step(self.t, span, delta, still);
    }

    /// Current distance from the layout position.
    pub fn offset(self) -> Vec2 {
        self.from * remaining(self.t)
    }

    /// Preserve scale and rotation, including an independent arrival effect.
    pub fn apply(self, transform: &mut UiTransform) {
        let delta = self.offset();
        transform.translation = Val2::px(delta.x, delta.y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retarget_during_a_glide_keeps_the_painted_position() {
        let mut g = Glide::default();
        g.retarget(Vec2::ZERO, Vec2::splat(80.0));
        g.advance(0.18, 0.09, false);
        assert_eq!(g.offset(), Vec2::splat(-10.0));
        g.retarget(Vec2::splat(80.0), Vec2::splat(90.0));
        let mut ui = UiTransform::from_scale(Vec2::splat(0.96));
        g.apply(&mut ui);
        assert_eq!(ui.translation, Val2::px(-20.0, -20.0));
        assert_eq!(ui.scale, Vec2::splat(0.96));
        g.advance(0.18, 0.2, false);
        assert!(!g.moving());
        assert_eq!(g.offset(), Vec2::ZERO);
        g.retarget(Vec2::ONE, Vec2::ZERO);
        g.advance(0.18, 0.0, true);
        assert!(!g.moving());
        assert_eq!(g.offset(), Vec2::ZERO);
    }
}
