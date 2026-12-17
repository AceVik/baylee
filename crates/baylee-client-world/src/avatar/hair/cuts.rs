//! Close cuts, curled locks and woven crowns. The shorter cuts leave the
//! temple exposed, with the cap supplying the cropped underlayer.

use super::{Gender, Palette, Sculpt};
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

pub(super) fn crop(m: &mut Sculpt, p: &Palette) {
    let pixie = p.gender == Gender::Feminine;
    for i in -3_i8..=3 {
        let f = f32::from(i);
        let x = f * 4.7;
        let dip = f * f * 0.79;
        let tip = if pixie {
            vec3(0.82 * x - 7., 13. + f * 1.65, 20. - dip)
        } else {
            vec3(x + 1., 29. - dip, 5.)
        };
        let path = if pixie {
            [
                (vec3(x * 0.51, 21., -10.), 3.),
                (vec3(x + 2., 26. - dip, -3.), 4.4),
                (vec3(x, 24. - dip, 9.), 5.),
                (vec3(x - 4., 19. - dip, 16. - 0.52 * dip), 3.7),
                (tip, 0.22),
            ]
        } else {
            [
                (vec3(x, 14. - dip, 13.), 3.),
                (vec3(x, 19. - dip, 16.), 3.8),
                (vec3(x, 24. - dip, 13.), 4.),
                (vec3(x, 27. - dip, 9.), 3.3),
                (tip, 0.22),
            ]
        };
        m.lock(p.hair.tone(0.98 + (f * 2.).sin() * 0.12), 0.78, &path);
    }
}

pub(super) fn crest(m: &mut Sculpt, p: &Palette) {
    let swept = p.gender == Gender::Feminine;
    for i in 0..10_u8 {
        let t = f32::from(i) / 9.;
        let (y, z) = (0.68 + t * 2.67).sin_cos();
        let radial = vec3(0., y, z);
        let back = vec3(0., z, -y);
        let lean = if swept {
            -23. + 13. * t
        } else {
            1.3 * (t * 18.).sin()
        };
        let height = if swept { 32. } else { 41. - 9. * t };
        let at = |r: f32, offset: f32, bend: f32| {
            radial * r + back * offset + vec3(lean * bend, 0., -2.)
        };
        m.lock(
            p.hair.tone(0.84 + 0.29 * (t * 13.).cos().abs()),
            0.85,
            &[
                (at(19., 0., 0.), 4.),
                (at(25., 0., 0.08), 6.6),
                (at(height - 4., 3., 0.46), 4.8),
                (at(height, 6., 0.82), 2.9),
                (at(height - if swept { 9. } else { 1. }, 11., 1.), 0.22),
            ],
        );
    }
}

pub(super) fn side(m: &mut Sculpt, p: &Palette, s: f32, style: u8) {
    let drop = match (style, p.gender == Gender::Feminine, s < 0.) {
        (5, true, true) => 29.,
        (4, true, _) => 20.,
        _ => 11.,
    };
    m.lock(
        p.hair,
        0.64,
        &[
            (vec3(16. * s, 14., 8.), 3.),
            (vec3(20. * s, 11., 10.), 3.9),
            (vec3(21. * s, 12. - 0.51 * drop, 10.), 2.9),
            (vec3(20. * s, 12. - drop, 12.), 0.23),
        ],
    );
}

pub(super) fn curls(m: &mut Sculpt, p: &Palette) {
    let high = p.gender == Gender::Feminine;
    for i in 0..9_u8 {
        let a = TAU * f32::from(i) / 9.;
        let (s, c) = a.sin_cos();
        let outward = vec3(s, 0., c);
        let along = vec3(c, 0., -s);
        let lift = if high { 19. } else { 14. };
        let center = vec3(0., lift + 4. * c + 1.5 * (3. * a).sin(), -2.);
        let path: [_; 10] = std::array::from_fn(|j| {
            let t = j as f32 / 9.;
            let (y, x) = (t * TAU * 1.14).sin_cos();
            let depth = 14. + 9. * (PI * t).sin();
            (
                center + outward * depth + along * (6.1 * x) + Vec3::Y * (5.8 * y),
                5.2 - 2.1 * t,
            )
        });
        m.lock(p.hair.tone(0.91 + 0.16 * (4. * a).cos()), 0.96, &path);
    }
}

pub(super) fn ringlet(m: &mut Sculpt, p: &Palette, s: f32) {
    let long = p.gender == Gender::Feminine;
    for i in 0..2_u8 {
        let f = f32::from(i);
        let length = if long { 37. - 6. * f } else { 22. - 4. * f };
        let path: [_; 12] = std::array::from_fn(|j| {
            let t = j as f32 / 11.;
            let (x, z) = (t * 11. + f).sin_cos();
            let point = vec3(
                s * (19. + 4. * t + 3. * x),
                14. - length * t,
                5. - f * 15. + 4. * z,
            );
            (point, 4.6 - 4.4 * t * t)
        });
        m.lock(p.hair.tone(1.05 - f * 0.18), 0.94, &path);
    }
}

pub(super) fn woven(m: &mut Sculpt, p: &Palette) {
    // Transport the braid's local frame along a horizontal wreath or a
    // sagittal arch. The two frequencies weave each strand over and under.
    let wreath = p.gender == Gender::Feminine;
    for i in 0..3_u8 {
        let phase = f32::from(i) * TAU / 3.;
        let path: [_; 32] = std::array::from_fn(|j| {
            let t = j as f32 / 31.;
            let a = if wreath {
                TAU * (t - 0.5)
            } else {
                0.5 + 2.93 * t
            };
            let (s, c) = a.sin_cos();
            let (wave, over) = (phase + t * TAU * 5.).sin_cos();
            let lift = 4. * wave * over;
            let point = if wreath {
                let r = 22. + lift;
                vec3(r * s, 12. + 5. * c + 3.3 * wave, r * c - 2.)
            } else {
                let r = 27. + lift;
                vec3(4.7 * wave, r * s, r * c - 2.)
            };
            #[expect(clippy::approx_constant, reason = "artist-specified braid thickness")]
            let thickness = if wreath { 3.14 } else { 4. };
            (point, thickness)
        });
        m.lock(p.hair.tone(0.8 + f32::from(i) * 0.17), 1., &path);
    }
    if wreath {
        m.bead(p.gold, vec3(0., 17., 24.), vec3(2.4, 3.8, 1.3));
        m.bead(p.jewel, vec3(0., 17., 25.), vec3(1.55, 1.55, 0.8));
    }
}
