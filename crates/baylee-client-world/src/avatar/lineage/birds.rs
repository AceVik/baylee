//! Facial discs and hooked bills are built around the same eye pivot as
//! the other heads. Only the eyes and their lids follow the blink joint.

use super::{Avatar, Paint, Palette, SIDES, Sculpt, Species, flight::feather};
use bevy::prelude::*;

fn cranium(p: &Palette, throat: Paint) -> Sculpt {
    let mut skull = Sculpt::default();
    let rows = [
        [-24., 10., 9., 0.],
        [-19., 16., 15., 0.],
        [-13., 19., 18., 0.],
        [-6., 21., 20., -1.],
        [1., 22., 20., -2.],
        [10., 22., 21., -2.],
        [16., 19., 20., -3.],
        [21., 15., 16., -3.],
        [24., 8., 9., -2.],
    ];
    skull.painted_rings(
        32,
        rows.len(),
        vec3(0., -25., 0.),
        vec3(0., 25., -2.),
        p.skin,
        |i, a| {
            let [height, width, depth, offset] = rows[i];
            let (lateral, front) = a.sin_cos();
            let light = 0.79 + 0.18 * (11. * a + height * 0.2).sin() + 0.14 * front;
            let bib = ((-height + front * 12. - 8.) / 11.).clamp(0., 1.);
            (
                vec3(lateral * width, height, front * depth + offset),
                p.skin.mix(throat, bib).tone(light),
            )
        },
    );
    skull
}

pub(super) fn head(p: &Palette, avatar: Avatar, bare: bool) -> (Sculpt, Sculpt) {
    let species = avatar.costume.species;
    let owl = species == Species::Owl;
    let raven = species == Species::Raven;
    let mut eyes = Sculpt::default();
    let throat = match species {
        Species::Raven => p.skin.mix(Paint::from([64, 109, 145]), 0.19),
        Species::Owl => p.ivory.mix(p.skin, 0.11),
        _ => p.ivory.mix(Paint::from([242, 222, 187]), 0.69),
    };
    let mut skull = cranium(p, throat);
    for side in SIDES {
        let point = |x, y, z| vec3(x * side, y, z);
        let socket = if owl {
            point(10.3, 0., 16.8)
        } else {
            point(12.1, 0., 13.9)
        };
        let turn = Quat::from_rotation_y(side * if owl { 0.33 } else { 0.63 });
        if owl {
            disc(&mut skull, p, throat, socket, turn);
        } else {
            skull.oval(p.ink.mix(p.skin, 0.29), socket, vec3(9.7, 6.5, 3.9), turn);
            feather(
                &mut skull,
                [p.ink, p.skin],
                point(13., -1., 17.7),
                point(18., -17., 6.),
                4.,
            );
        }
        let size = if owl {
            6.2
        } else if raven {
            3.65
        } else {
            4.12
        };
        let eye = socket + turn * Vec3::Z * if owl { 4.8 } else { 3.8 };
        iris(&mut eyes, p, eye, turn, size);
        let brow = if owl { throat } else { p.skin };
        skull.sweep(
            brow,
            0.86,
            &[
                (point(2., size * 0.4, 21.), 1.2),
                (point(8., size + 0.1, 21.3), 2.3),
                (point(17., size + 2.5, 17.4), 2.8),
                (point(24., size + 1.4, 8.), 0.25),
            ],
        );
        if bare && owl {
            let lift = f32::from(avatar.appearance.style);
            for dx in [0., 4., 7.] {
                let tip = point(31. - 2.8 * lift - 1.67 * dx, 30. + 4.3 * lift - dx, -4.);
                feather(
                    &mut skull,
                    [p.skin.mix(p.hair, 0.3), p.ink],
                    point(15. - dx, 8., 11.),
                    tip,
                    6.,
                );
            }
        }
        for i in 0..6_u8 {
            let t = f32::from(i);
            let tint = if i % 2 == 0 { 0.77 } else { 1.11 };
            let root = point(17. + t * 0.33, -10. + t * 4.1, 5. - t * 1.5);
            let end = point(21. + t * 0.56, -23. + t * 6., -9. - t * 3.);
            feather(&mut skull, [p.skin.tone(tint), p.ink], root, end, 5.3);
        }
        for dx in [0., 5., 10., 15.] {
            feather(
                &mut skull,
                [throat, throat.tone(0.52)],
                point(dx + 1.1, -8., 16. - 0.26 * dx),
                point(dx * 1.12 + 2., -30. + dx * 0.76, 19. - dx * 0.58),
                5.1,
            );
        }
    }
    if bare && !owl {
        for i in -3_i8..=3 {
            let offset = f32::from(i);
            let crest = p.skin.mix(p.hair, if raven { 0.055 } else { 0.23 });
            let lift = if raven { 33. } else { 27. } + 2. * f32::from(avatar.appearance.style);
            let end = vec3(offset * 5.6, lift - 1.13 * offset.powi(2), -29.);
            feather(
                &mut skull,
                [crest, p.skin],
                vec3(offset * 4., 15., 10.),
                end,
                5.8,
            );
        }
    }
    bill(&mut skull, p, species);
    (skull, eyes)
}

fn disc(m: &mut Sculpt, p: &Palette, throat: Paint, at: Vec3, turn: Quat) {
    let surround = p.skin.mix(p.ink, 0.41);
    m.oval(surround, at, vec3(14.1, 15.3, 5.2), turn);
    for i in 0..20_u8 {
        let angle = f32::from(i) * std::f32::consts::TAU / 20.;
        let radial = vec3(angle.sin(), angle.cos() * 1.11, 0.);
        let root = at + turn * (radial * 3.6 + Vec3::Z * 5.1);
        let end = at + turn * (radial * 13.1 + Vec3::Z * 2.9);
        let shade = 0.91 + 0.11 * (angle * 8.).cos();
        feather(m, [throat.tone(shade), p.skin], root, end, 2.21);
    }
}

fn iris(m: &mut Sculpt, p: &Palette, at: Vec3, turn: Quat, size: f32) {
    let height = match p.face {
        1 | 3 => 0.84,
        2 => 1.08,
        _ => 1.,
    };
    let gold = p.eye.mix(Paint::from([246, 165, 45]), 0.38).tone(1.37);
    for (dye, radius, depth) in [
        (p.ink, 1.12, 0.),
        (gold, 0.92, 0.76),
        (p.eye, 0.71, 1.14),
        (p.ink.tone(0.17), 0.62, 1.46),
    ] {
        m.oval(
            dye,
            at + turn * Vec3::Z * depth,
            vec3(size * radius, size * radius * height, 1.63),
            turn,
        );
    }
    for (dx, dy, radius) in [(-0.25, 0.34, 0.16), (0.32, -0.23, 0.076)] {
        m.bead(
            Paint::from([255; 3]),
            at + turn * vec3(size * dx, size * dy, 2.99),
            Vec3::splat(radius * size),
        );
    }
}

fn bill(m: &mut Sculpt, p: &Palette, species: Species) {
    let (length, hook, color) = match species {
        Species::Raven => (26., 3., Paint::from([59, 63, 81])),
        Species::Owl => (12., 9., Paint::from([206, 132, 50])),
        _ => (20., 11., Paint::from([242, 162, 46])),
    };
    let tip = p.ink.tone(0.55);
    let point = |t: f32| vec3(0., -7. - hook * t.powi(5), 16. + length * t);
    let cuts: [(f32, f32, f32); 6] = [
        (0., 8., 11.),
        (0.21, 6., 9.),
        (0.52, 4.6, 6.),
        (0.76, 3.6, 4.8),
        (0.91, 2.2, 3.6),
        (0.99, 0.68, 1.16),
    ];
    // The bill projects along +Z. Its arched dorsal edge meets a flat
    // cutting edge above the darker seam and the shorter lower mandible.
    m.painted_rings(
        16,
        cuts.len(),
        point(-0.05),
        point(1.02),
        color,
        |i, angle| {
            let (t, width, height) = cuts[i];
            let (lateral, up) = angle.sin_cos();
            let shade = color.mix(tip, ((t - 0.55) * 2.4).clamp(0., 1.));
            let ridge = (up * 0.7 + 0.31).max(0.063);
            let local = vec3(-width * lateral, (up * height).max(-0.43), 0.);
            (point(t) + local, shade.tone(0.41 + 0.83 * ridge))
        },
    );
    m.sweep(
        color.tone(0.53),
        0.57,
        &[
            (point(-0.08) - Vec3::Y * 4., 7.3),
            (point(0.41) - Vec3::Y * 3., 5.5),
            (point(0.71) - Vec3::Y * 1.7, 2.58),
            (point(0.88) - Vec3::Y * 0.6, 0.3),
        ],
    );
    for side in SIDES {
        let pore = vec3(side * 5.5, -2.6, 16. + length * 0.24);
        m.oval(
            tip,
            pore,
            vec3(0.69, 0.84, 1.94),
            Quat::from_rotation_x(0.36),
        );
    }
}
