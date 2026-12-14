//! All tufts and spines move with the base of the tail. The body drape
//! and the tail have separate pivots, so they sway at different rates.

use super::{Palette, Sculpt, Species, flight::feather, outfit};
use bevy::prelude::*;

pub(super) fn make(p: &Palette, species: Species) -> Option<Sculpt> {
    let mut m = Sculpt::default();
    match species {
        Species::Base if p.feline => return Some(outfit::tail(p)),
        Species::Fox | Species::Wolf => brush(&mut m, p, species == Species::Fox),
        Species::Drake | Species::Lizard | Species::Demon => scales(&mut m, p, species),
        Species::Hare => {
            m.bead(p.ivory, vec3(0., -3., -9.), vec3(8.7, 9.7, 8.6));
            for dx in [-4., 0., 4.] {
                m.lock(
                    p.skin,
                    1.,
                    &[
                        (vec3(dx, -6., -9.), 4.),
                        (vec3(dx, 0., -11.), 4.8),
                        (vec3(dx * 1.12, 9., -16.), 0.28),
                    ],
                );
            }
        }
        Species::Minotaur => {
            m.sweep(
                p.skin,
                1.,
                &[
                    (Vec3::ZERO, 3.2),
                    (vec3(3., -11., -12.), 2.8),
                    (vec3(11., -37., -19.), 2.),
                    (vec3(24., -49., -26.), 1.84),
                ],
            );
            m.lock(
                p.hair,
                0.93,
                &[
                    (vec3(24., -49., -26.), 2.),
                    (vec3(28., -54., -31.), 5.),
                    (vec3(34., -65., -34.), 0.45),
                ],
            );
        }
        Species::Stag | Species::Satyr => {
            let coat = if species == Species::Satyr {
                p.hair
            } else {
                p.skin
            };
            m.lock(
                coat,
                0.84,
                &[
                    (Vec3::ZERO, 4.),
                    (vec3(0., -5., -10.), 6.),
                    (vec3(0., -15., -14.), 1.),
                ],
            );
            m.bead(p.ivory, vec3(0., -10., -11.), vec3(4., 8., 4.));
        }
        Species::Boar => {
            let path: [_; 24] = std::array::from_fn(|i| {
                let t = i as f32 / 23.;
                let a = 10.1 * t;
                (
                    vec3(7. * a.sin(), 7. * a.cos() - 7., -t * 26.),
                    2.4 - 1.65 * t,
                )
            });
            m.sweep(p.skin, 1., &path);
        }
        Species::Raven | Species::Hawk | Species::Owl => {
            let length = if species == Species::Owl { 31. } else { 51. };
            for i in -3_i8..=3 {
                let t = f32::from(i);
                let end = vec3(t * 6., -length + t.powi(2) * 1.72, -length * 0.83);
                feather(&mut m, [p.skin, p.ink], vec3(t, 0., t.abs()), end, 5.5);
            }
        }
        _ => return None,
    }
    Some(m)
}

fn brush(m: &mut Sculpt, p: &Palette, fox: bool) {
    let path = |t: f32| {
        vec3(
            49. * t.sin() * (1. + 0.24 * t),
            -27. * (3.4 * t).sin() + if fox { 7. * t } else { -22. * t },
            -42. * (1.64 * t).sin(),
        )
    };
    let shade = if fox { p.ivory.tone(1.24) } else { p.ink };
    m.painted_rings(14, 21, path(-0.02), path(1.04), p.skin, |i, a| {
        let t = i as f32 / 20.;
        let tangent = (path(t + 0.01) - path(t - 0.01)).normalize();
        let lateral = tangent.cross(Vec3::Y).normalize();
        let up = lateral.cross(tangent);
        let volume = (t * std::f32::consts::PI).sin().max(0.).sqrt();
        let locks = (a * 6. + t * 1.6).cos();
        let radius = 4. - t * 3.2 + volume * (8.3 + locks);
        let tip = ((t - 0.69) * 14. + locks * 0.85).clamp(0., 1.);
        let fur = p.skin.mix(shade, tip).tone(0.91 + 0.25 * locks);
        (path(t) + radius * (lateral * a.sin() + up * a.cos()), fur)
    });
    // Break the silhouette with staggered guard hairs. Their tips follow
    // the bend of the brush while the undercoat stays continuous.
    for (row, t) in [0.46, 0.63, 0.82].into_iter().enumerate() {
        let tangent = (path(t + 0.01) - path(t - 0.01)).normalize();
        let lateral = tangent.cross(Vec3::Y).normalize();
        let up = lateral.cross(tangent);
        let base = if row == 2 { shade } else { p.skin };
        let depth = if row == 2 { 7. } else { 9.5 };
        for i in 0..7_u8 {
            let angle = f32::from(i) * std::f32::consts::TAU / 7. + t * 1.91;
            let outward = lateral * angle.sin() + up * angle.cos();
            let length = 0.13 + 0.039 * (3. * angle).sin();
            let color = base.tone(0.94 + 0.28 * angle.cos());
            m.lock(
                color,
                0.92,
                &[
                    (path(t - 0.12) + outward * depth * 0.57, 2.1),
                    (path(t) + outward * depth, 3.15 - t),
                    (path(t + length * 0.66) + outward * (depth + 1.), 2.3),
                    (path(t + length) + outward * (depth + 2.4), 0.13),
                ],
            );
        }
    }
}

fn scales(m: &mut Sculpt, p: &Palette, species: Species) {
    let demon = species == Species::Demon;
    let path = |t: f32| {
        vec3(
            64. * t.powi(2) - 4. * t,
            -30. * (3.46 * t).sin() + if demon { t * 18. } else { -t * 15. },
            -61. * (t * 1.71).sin(),
        )
    };
    let width = |t: f32| if demon { 3.8 - t } else { 10.8 - 10. * t };
    let points: [_; 18] = std::array::from_fn(|i| {
        let t = i as f32 / 17.;
        (path(t), width(t))
    });
    m.sweep(p.skin, 0.89, &points);
    if demon {
        let end = path(1.);
        m.sweep(
            p.ink,
            0.53,
            &[
                (end - vec3(6., 6., 0.), 1.1),
                (end, 9.),
                (end + vec3(8., 11., 0.), 0.28),
            ],
        );
    } else {
        for i in 1..13_u8 {
            let t = f32::from(i) / 14.;
            let base = path(t) + Vec3::Y * width(t) * 0.74;
            let tip = base + vec3(3. + 4. * t, 14. - 10. * t, -5.);
            let edge = if species == Species::Drake {
                p.ivory
            } else {
                p.gold
            };
            m.sweep(
                p.skin.tone(0.57),
                0.74,
                &[(base, 4. - 2.3 * t), (tip, 0.16)],
            );
            m.sweep(
                edge,
                0.84,
                &[(base.lerp(tip, 0.68), 1.36 - 0.68 * t), (tip, 0.15)],
            );
        }
    }
}
