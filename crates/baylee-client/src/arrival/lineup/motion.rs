//! Both columns settle against the fixed instrument. When the server
//! opens the table, they part in the first moments of that same flight.
use super::{Destination, Journey};
use bevy::{prelude::*, ui::Val2};

/// Fraction of the synchronized flight reserved for the roster to leave.
pub(super) const EXIT: f32 = 0.18;

#[derive(Component)]
pub(crate) struct Passage {
    toward_edge: f32,
    offscreen: f32,
    delay: f32,
}

impl Passage {
    pub(super) const CREST: Self = Self {
        toward_edge: 0.,
        offscreen: 0.,
        delay: 0.,
    };

    pub(super) fn wing(center_x: f32, width: f32, canvas: Vec2, top: f32) -> Self {
        let left = center_x < 0.5 * canvas.x;
        let distance = if left { center_x } else { canvas.x - center_x };
        Self {
            toward_edge: if left { -1. } else { 1. },
            offscreen: distance + width * 0.5 + 32.,
            delay: (top / canvas.y).clamp(0., 1.) * 0.10,
        }
    }

    fn pose(&self, elapsed: f32, progress: f32) -> UiTransform {
        let t = ((elapsed - self.delay) / 0.23).clamp(0., 1.);
        let remaining = (1. - t).powi(3);
        let departure = (progress / EXIT).clamp(0., 1.);
        let away = departure * departure * (2. - departure);
        let offset = self.toward_edge * (remaining * 10. + self.offscreen * away);
        let shrink = if self.toward_edge == 0. { 0.99 } else { 0.08 };
        let scale = (1. - 0.04 * remaining) * (1. - shrink * away);
        UiTransform {
            translation: Val2::px(offset, 0.),
            scale: Vec2::splat(scale),
            ..default()
        }
    }
}

/// The clock is independent of the frame on which a portrait loads.
/// A resize or a late roster update never restarts the entrance.
pub(crate) fn animate(
    journey: Res<Journey>,
    time: Res<Time<Real>>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut elapsed: Local<f32>,
    mut parts: Query<(&Passage, &mut UiTransform, &mut Visibility)>,
) {
    if journey.destination != Destination::Table || parts.is_empty() {
        *elapsed = 0.;
        return;
    }
    let progress = journey.progress(time.elapsed_secs_f64());
    if progress >= EXIT {
        return;
    }
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    *elapsed = if still {
        1.
    } else {
        (*elapsed + time.delta_secs().min(0.05)).min(1.)
    };
    for (part, mut transform, mut shown) in &mut parts {
        shown.set_if_neq(if still && progress > 0. {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
        transform.set_if_neq(if still {
            UiTransform::default()
        } else {
            part.pose(*elapsed, progress)
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wings_settle_together_and_clear_the_screen_before_the_portal_reveals_play() {
        let size = Vec2::new(1280., 720.);
        let left = Passage::wing(250., 420., size, 90.);
        let right = Passage::wing(1030., 420., size, 90.);
        for t in [0., 0.05, 0.10, 0.22, 0.33] {
            let l = left.pose(t, 0.);
            let r = right.pose(t, 0.);
            assert_eq!(l.scale, r.scale);
            assert!(l.scale.x <= 1. && l.scale.x >= 0.96);
            let (Val::Px(a), Val::Px(b)) = (l.translation.x, r.translation.x) else {
                panic!("expected horizontal offsets");
            };
            assert!((a + b).abs() < 0.01);
        }
        assert_eq!(left.pose(1., 0.), UiTransform::default());
        let Val::Px(x) = left.pose(1., EXIT).translation.x else {
            unreachable!()
        };
        assert!(x < -460.);
    }
}
