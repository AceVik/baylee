//! A flared gular frill for the lizard and paired, swept-back horns
//! for the drake. The lower jaw and throat share a lighter scale colour.

use bevy::prelude::*;

use super::{Paint, Palette, SIDES, Sculpt, horns::horns};

/// The hair swatch colours the smaller crown spines on scaled folk.
pub(super) fn crown(mesh: &mut Sculpt, p: &Palette, style: u8) {
    let dye = p.skin.mix(p.hair, 0.72);
    let (pairs, sweep, lift) = match style {
        1 => (1, 2.1, 10.),
        2 => (2, 1.35, 15.),
        3 => (3, 1.42, 8.),
        _ => (0, 1., 9.),
    };
    for i in -pairs..=pairs {
        let x = i as f32 * 3.8;
        let root = vec3(x, 15. - x.abs() * 0.21, 12.);
        let tip = root + vec3(x * (sweep - 1.), lift, -2.);
        mesh.sweep(
            dye,
            0.93,
            &[
                (root, 3.2),
                (root.lerp(tip, 0.47) + Vec3::Z * 2.7, 2.7),
                (root.lerp(tip, 0.81) + Vec3::Z * 1.8, 1.61),
                (tip, 0.21),
            ],
        );
    }
}

fn crest(mesh: &mut Sculpt, p: &Palette, edge: Paint, ridge: Paint, drake: bool) {
    if drake {
        horns(
            mesh,
            ridge,
            p.ivory,
            Vec3::X,
            &[
                [11., 11., 6., 6.],
                [16., 18., 3., 6.4],
                [20., 24., -3., 5.2],
                [23., 28., -12., 4.5],
                [24., 32., -21., 3.3],
                [24., 37., -29., 1.99],
                [23., 44., -35., 0.24],
            ],
        );
        horns(
            mesh,
            ridge,
            p.ivory,
            Vec3::X,
            &[
                [16., 8., -3., 5.],
                [23., 11., -7., 4.],
                [29., 15., -12., 3.],
                [33., 20., -19., 1.76],
                [34., 25., -25., 0.2],
            ],
        );
    } else {
        for step in 0..6 {
            let angle = step as f32 * 0.35;
            let (back, up) = angle.sin_cos();
            let base = vec3(0., 20. * up, -17. * back);
            let peak = vec3(0., 34. * up, -33. * back - 9.);
            mesh.sweep(
                edge,
                1.42,
                &[
                    (base, 3.5),
                    (base.lerp(peak, 0.44), 4.),
                    (base.lerp(peak, 0.8), 1.8),
                    (peak, 0.22),
                ],
            );
        }
    }
}

pub(super) fn reptile(mesh: &mut Sculpt, p: &Palette, drake: bool) {
    let throat = p.skin.mix(p.ivory, if drake { 0.21 } else { 0.47 });
    let edge = p.skin.mix(p.jewel, if drake { 0.16 } else { 0.5 });
    let ridge = p.skin.mix(p.ink, 0.57);
    crest(mesh, p, edge, ridge, drake);
    let reach = if drake { 38. } else { 31. };
    jaws(mesh, p, throat, reach);
    for side in SIDES {
        let at = |x: f32, y, z| vec3(x * side, y, z);
        let turn = Quat::from_rotation_y(0.54 * side);
        mesh.oval(
            ridge,
            at(4.9, -6.4, reach - 1.7),
            vec3(3.2, 1.82, 2.9),
            turn,
        );
        mesh.oval(
            p.ink.tone(0.19),
            at(5.4, -5.9, reach + 0.38),
            vec3(1.38, 1., 1.04),
            turn,
        );
        mesh.sweep(
            edge,
            0.89,
            &[
                (at(3., 2., 19.), 0.34),
                (at(8., 4.7, 19.1), 2.02),
                (at(14., 6.6, 15.6), 2.57),
                (at(19., 8., 10.), 1.9),
                (at(24., 11., 3.), 0.15),
            ],
        );
        for i in 0..3 {
            let rise = i as f32;
            let root = at(12. - 1.7 * rise, 9. + 4.4 * rise, 14.2 - rise);
            mesh.oval(p.skin.tone(1.31), root, vec3(4., 2.7, 2.4), turn);
        }
        if drake {
            for i in 0..4 {
                let drop = i as f32 * 4.6;
                mesh.sweep(
                    ridge,
                    0.83,
                    &[
                        (at(15., 1. - drop, 4.), 3.9),
                        (at(21., -drop, 3.), 4.7),
                        (at(26. - drop * 0.34, -drop * 1.25, -2.), 3.1),
                        (at(32. - drop * 0.61, 2. - drop * 1.78, -13.), 0.16),
                    ],
                );
            }
            mesh.sweep(
                p.ivory,
                0.96,
                &[
                    (at(10.2, -11.2, reach - 7.), 1.32),
                    (at(10., -14.8, reach - 6.9), 1.02),
                    (at(9.4, -18., reach - 7.8), 0.12),
                ],
            );
        } else {
            frill(mesh, p, side);
        }
    }
}

/// Each station is forward distance, width, upper arch and chin depth.
/// Two close rows of dark scales form the crease along the mouth.
fn jaws(mesh: &mut Sculpt, p: &Palette, throat: Paint, reach: f32) {
    let stations: [[f32; 4]; 7] = [
        [12., 15., 13., 10.],
        [17., 13., 10.4, 9.],
        [22., 11., 8., 8.],
        [reach - 7., 10.5, 6.5, 7.],
        [reach - 3., 10.1, 6.8, 6.],
        [reach, 8.3, 5.8, 4.],
        [reach + 2., 5., 3.5, 2.1],
    ];
    mesh.painted_rings(
        24,
        stations.len(),
        vec3(0., -11., 12.),
        vec3(0., -12., reach + 2.6),
        p.ink,
        |i, a| {
            let [z, width, arch, jaw] = stations[i];
            let (lateral, down) = a.sin_cos();
            let seam = -12. - (z - 18.) * 0.057 + lateral.abs();
            let (height, shade) = if down.abs() < 0.01 {
                (0., p.ink)
            } else if down > 0. {
                (-jaw * down, throat)
            } else {
                (-arch * down, p.skin)
            };
            let value = 0.96 + 0.16 * (a * 6. + i as f32 * 0.77).cos();
            (vec3(lateral * width, seam + height, z), shade.tone(value))
        },
    );
}

fn frill(mesh: &mut Sculpt, p: &Palette, side: f32) {
    let root = vec3(16. * side, 0., -1.);
    let tips = [
        vec3(23., 24., -17.),
        vec3(34., 16., -14.),
        vec3(40., 4., -12.),
        vec3(38., -9., -9.),
        vec3(30., -19., -6.),
        vec3(20., -24., -4.),
    ]
    .map(|point| point * vec3(side, 1., 1.));
    let web = p.skin.mix(Paint::from([240, 95, 29]), 0.81);
    for pair in tips.windows(2) {
        for back in [false, true] {
            mesh.painted_panel(6, |f| {
                let span = 1. - 0.16 * (f * std::f32::consts::PI).sin();
                let spoke = pair[0].lerp(pair[1], f);
                let mut strip = [
                    (root.lerp(spoke, 0.13), p.skin.tone(0.59)),
                    (root.lerp(spoke, span), web.tone(span)),
                ];
                if back {
                    strip.reverse();
                }
                strip
            });
        }
    }
    for tip in tips {
        mesh.sweep(
            p.skin,
            0.84,
            &[
                (root, 2.),
                (root.lerp(tip, 0.52), 1.57),
                (root.lerp(tip, 0.87), 0.91),
                (tip, 0.27),
            ],
        );
    }
}
