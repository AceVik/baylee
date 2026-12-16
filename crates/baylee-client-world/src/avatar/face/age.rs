//! Fine expression lines follow the same surface as the facial landmarks.
//! Age changes the depth and tint of these strokes, never the pose.

use super::{Palette, SIDES, Sculpt, surface};
use bevy::prelude::*;

pub(super) fn creases(mesh: &mut Sculpt, p: &Palette) {
    let maturity = ((p.age - 0.26) / 0.74).max(0.);
    if maturity <= 0. {
        return;
    }
    let stroke = |mesh: &mut Sculpt, amount: f32, arc: &dyn Fn(f32) -> Vec2| {
        mesh.painted_panel(9, |t| {
            let point = arc(t);
            let taper = 4. * t * (1. - t);
            let shade = amount * maturity * taper;
            let thickness = 0.035 + 0.15 * shade;
            let tangent = (arc((t + 0.025).min(1.)) - arc((t - 0.025).max(0.))).normalize();
            let edge = |distance: f32| {
                let offset = point + tangent.perp() * distance;
                surface(p, offset.x, offset.y) + Vec3::Z * (0.12 * taper)
            };
            [
                (edge(-thickness), p.skin.tone(0.94 + 0.12 * shade)),
                (edge(thickness), p.skin.tone(0.89 - 0.64 * shade)),
            ]
        });
    };
    for side in SIDES {
        // Begin beyond the outer canthus even on the widest eye setting.
        let corner = 8.22 + p.sculpt.eye_offset() + 3.92 * p.sculpt.eye_scale();
        for lift in [-1.6, -0.31] {
            stroke(mesh, 0.84, &|t| {
                let f = if side < 0. { 1. - t } else { t };
                vec2(
                    side * (corner + 3.26 * f),
                    lift * f - 0.31 + p.sculpt.eye_tilt * 0.5,
                )
            });
        }
        // Smile folds run from the wings of the nose past the mouth.
        stroke(mesh, 0.92, &|t| {
            let f = if side < 0. { t } else { 1. - t };
            let root = 4.13 + p.sculpt.nose_width * 0.94;
            let end = 7.68 + p.sculpt.mouth_width * 1.14;
            let x = root + (end - root) * (1. - (1. - f).powi(2));
            vec2(side * x, -8.13 - f * 6.12 - (1. - f) * p.sculpt.nose_length)
        });
    }
    for height in [7.28, 8.89] {
        stroke(mesh, 0.54, &|t| {
            let x = (2. * t - 1.) * 10.;
            vec2(x, height + 0.27 * (x * 0.43).cos() - 0.005 * x * x)
        });
    }
}
