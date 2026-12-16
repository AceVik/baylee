//! Broad brows, cleft chins and swept ears. The profile of the jaws,
//! nose and tusks changes independently of body size and hair.

use super::{Avatar, Paint, Palette, SIDES, Sculpt, Species};
use bevy::prelude::*;

struct Profile {
    jaw: f32,
    chin: f32,
    nose: f32,
    width: f32,
    tusk: f32,
    ear: Vec3,
    eye: f32,
}

pub(super) fn head(p: &Palette, avatar: Avatar, bare: bool) -> (Sculpt, Sculpt) {
    let species = avatar.costume.species;
    let profile = match species {
        Species::Goblin => Profile {
            jaw: 12.,
            chin: 20.,
            nose: 34.,
            width: 3.8,
            tusk: 4.7,
            ear: vec3(52., 15., -11.),
            eye: 3.57,
        },
        Species::Troll => Profile {
            jaw: 17.,
            chin: 26.,
            nose: 39.,
            width: 5.3,
            tusk: 19.,
            ear: vec3(42., 5., -22.),
            eye: 2.45,
        },
        Species::Ogre => Profile {
            jaw: 24.,
            chin: 22.,
            nose: 29.,
            width: 8.6,
            tusk: 6.7,
            ear: vec3(31., 3., -2.),
            eye: 1.98,
        },
        _ => Profile {
            jaw: 19.,
            chin: 28.,
            nose: 26.,
            width: 6.7,
            tusk: 11.,
            ear: vec3(37., 14., -11.),
            eye: 2.26,
        },
    };
    let mut skull = Sculpt::default();
    let mut eyes = Sculpt::default();
    let jaw = profile.jaw;
    let chin = profile.chin;
    let rows = [
        [-24., jaw * 0.41, 5., chin - 8.],
        [-22., jaw * 0.87, 12., chin - 13.],
        [-18., jaw, 16., chin - 16.],
        [-13., jaw + 0.2, 18., chin - 20.],
        [-9., jaw * 0.49 + 9.1, 18.5, 1.],
        [-6., 21.3, 19.8, 0.],
        [-3., 22., 20., 0.],
        [0., 22., 19., -1.],
        [4., 23., 20.8, -1.1],
        [9., 22.6, 21., -1.4],
        [16., 21., 19., -2.],
        [22., 15., 14., -3.],
        [25., 6., 6., -4.],
    ];
    skull.painted_rings(
        32,
        rows.len(),
        vec3(0., -25., chin - 8.),
        vec3(0., 26., -4.),
        p.skin,
        |i, a| {
            let [height, width, depth, offset] = rows[i];
            let (lateral, front) = a.sin_cos();
            let z = offset + depth * front;
            let hollow = (1. - ((height + 9.) / 6.).powi(2)).max(0.);
            let shade = 0.98 - 0.21 * lateral.abs() - 0.43 * hollow * lateral.powi(2);
            (vec3(lateral * width, height, z), p.skin.tone(shade))
        },
    );
    skull.skin();
    for side in SIDES {
        profile.sight(&mut skull, &mut eyes, p, side);
        profile.ear(&mut skull, p, side);
    }
    profile.jaws(&mut skull, p);
    profile.bridge(&mut skull, p);
    if bare {
        crest(&mut skull, p, avatar);
    }
    (skull, eyes)
}

impl Profile {
    fn sight(&self, m: &mut Sculpt, eyes: &mut Sculpt, p: &Palette, side: f32) {
        let at = |x, y, z| vec3(x * side, y, z);
        let socket = at(9.8, 0., 16.86);
        let tilt = 0.13 + 0.03 * f32::from(p.face);
        let turn = Quat::from_rotation_y(side * 0.39) * Quat::from_rotation_z(side * tilt);
        let lid = p.ink.mix(p.skin, 0.11);
        let radius = self.eye;
        m.oval(lid, socket, vec3(7.6, radius + 1.94, 2.), turn);
        let iris = p.eye.mix(Paint::from([254, 177, 64]), 0.28);
        for (shade, size, front) in [
            (p.ivory, vec3(radius + 2.5, radius, 1.), 1.6),
            (lid, vec3(radius * 1.04, radius, 0.78), 2.2),
            (
                iris.tone(1.7),
                vec3(radius * 0.89, radius * 0.88, 0.66),
                2.56,
            ),
            (p.ink, vec3(0.9, radius * 0.89, 0.47), 2.97),
        ] {
            eyes.oval(
                shade,
                socket + turn * vec3(-0.49 * side, 0., front),
                size,
                turn,
            );
        }
        eyes.bead(
            Paint::from([255; 3]),
            socket + turn * vec3(-1., 0.8, 3.57),
            Vec3::splat(0.48),
        );
        m.sweep(
            p.skin,
            0.92,
            &[
                (at(1., 4., 18.), 2.4),
                (at(6., radius + 1.76, 19.), 3.68),
                (at(13., radius + 3.2, 16.1), 3.64),
                (at(19.2, 6., 10.), 2.5),
                (at(21., 4., 6.), 0.51),
            ],
        );
        m.sweep(
            p.hair.tone(0.53),
            0.61,
            &[
                (at(3., radius, 21.7), 0.47),
                (at(7., radius + 1., 22.), 1.41),
                (at(13., radius + 2.7, 19.4), 1.25),
                (at(20., 7., 13.), 0.09),
            ],
        );
        m.sweep(
            p.skin.tone(1.13),
            0.85,
            &[
                (at(6.7, -radius - 2., 18.5), 1.1),
                (at(13., -5., 16.), 3.15),
                (at(17., -4., 12.1), 2.92),
                (at(21., -2., 6.), 0.18),
            ],
        );
        if p.face == 3 && side < 0. {
            m.sweep(
                p.ivory,
                0.81,
                &[
                    (at(16., 13., 11.), 0.09),
                    (at(12., 7., 19.6), 0.61),
                    (at(11., 3., 21.), 0.23),
                ],
            );
        }
    }

    fn ear(&self, m: &mut Sculpt, p: &Palette, side: f32) {
        let root = vec3(side * 18., -3., 0.);
        let tip = self.ear * vec3(side, 1., 1.);
        let at = |t: f32| root.lerp(tip, t);
        let blush = p.skin.tone(0.45).mix(Paint::from([138, 64, 46]), 0.26);
        for (color, size, front) in [(p.skin, 1., 0.), (blush, 0.68, 3.1)] {
            let shift = |t: f32| at(t) + vec3(0., 4.9 * t * t, front * (1. - t * t));
            m.sweep(
                color,
                0.47,
                &[
                    (shift(0.), 6.4 * size),
                    (shift(0.27), 8.3 * size),
                    (shift(0.56), 5.91 * size),
                    (shift(0.84), 2.48 * size),
                    (shift(1. - 0.05 * front), 0.19),
                ],
            );
        }
        let stud = at(0.23) + vec3(0., -3.1, 2.);
        let hoop: [_; 12] = std::array::from_fn(|i| {
            let angle = std::f32::consts::TAU * i as f32 / 11.;
            (
                stud + vec3(
                    angle.sin() * 1.72,
                    3.2 * (angle.cos() - 1.),
                    1.82 * angle.sin(),
                ),
                0.61,
            )
        });
        m.sweep(p.gold, 1., &hoop);
        m.bead(p.gold.tone(1.3), stud, Vec3::splat(1.27));
    }

    fn jaws(&self, m: &mut Sculpt, p: &Palette) {
        let shade = p.skin.mix(Paint::from([127, 49, 51]), 0.18);
        let half = self.jaw * 0.79;
        m.oval(
            shade,
            vec3(0., -12.4, 17.),
            vec3(half, 5.2, self.chin - 15.9),
            Quat::IDENTITY,
        );
        m.bead(
            p.skin,
            vec3(0., -17.9, self.chin - 5.3),
            vec3(half, 5.5, 7.61),
        );
        let lip = |t: f32| {
            let f = t * 2. - 1.;
            vec3(
                half * f,
                -14.2 - f.powi(2) * 1.62,
                self.chin + 0.96 - f * f * 4.4 - f.powi(6) * 2.45,
            )
        };
        m.panel(18, p.ink, |t| {
            [lip(t) - Vec3::Y * 0.63, lip(t) + Vec3::Y * 0.45]
        });
        for side in SIDES {
            let at = |x: f32, y, z| vec3(side * half * x, y, self.chin + z);
            let tooth = self.tusk;
            // The tallest pair sweeps outside the eye line.
            let flare = ((tooth - 11.) / 8.).clamp(0., 1.);
            let ivory = p.ivory.mix(Paint::from([250, 239, 211]), 0.44);
            let root = at(0.71, -15.7, -2.);
            m.sweep(
                ivory,
                0.88,
                &[
                    (root, 2.04),
                    (at(0.77, -14., 0.9), 2.44),
                    (at(0.82 + 0.16 * flare, -14. + tooth * 0.44, 2.2), 1.7),
                    (at(0.85 + 0.37 * flare, -14. + tooth * 0.8, 1.9), 0.91),
                    (at(0.79 + 0.42 * flare, -14. + tooth, 0.62), 0.09),
                ],
            );
            if tooth > 9. {
                m.cord(p.gold, 2.36, at(0.78, -13.1, 1.2), at(0.8, -11.9, 1.51));
            }
        }
    }

    fn bridge(&self, m: &mut Sculpt, p: &Palette) {
        let warmth = p.skin.mix(Paint::from([158, 72, 49]), 0.21);
        let nose = self.nose;
        let width = self.width;
        let drop = if nose > 30. { -12. } else { -9. };
        m.profile(
            warmth,
            &[
                [drop - 1., 1.46, 1.84, nose - 2.6],
                [drop, width * 0.86, 5.1, nose - 4.],
                [drop + 2.6, width, 6., nose - 5.5],
                [-4., width * 0.72, 4.8, nose.midpoint(14.)],
                [0., 3.5, 3., 20.6],
                [5., 3., 2., 18.],
            ],
        );
        for side in SIDES {
            let center = vec3(side * width * 0.73, drop + 0.67, nose - 4.7);
            m.bead(warmth, center, vec3(2.6, 1.93, 2.9));
            m.bead(p.ink, center + vec3(0., -0.94, 2.4), vec3(1.38, 0.75, 0.6));
        }
    }
}

fn crest(m: &mut Sculpt, p: &Palette, avatar: Avatar) {
    if avatar.costume.species == Species::Ogre {
        let knot = vec3(0., 25., -10.);
        let (bend, tip) = match avatar.appearance.style {
            1 => (vec3(-7., 8., -10.), vec3(-22., -8., -14.)),
            2 => (vec3(2., 16., -10.), vec3(0., 7., -18.)),
            3 => (vec3(9., 7., -9.), vec3(22., -14., -11.)),
            _ => (vec3(1., 10., -15.), vec3(7., -4., -24.)),
        };
        m.bead(p.hair, knot, vec3(6., 6., 7.));
        m.cord(p.gold, 5.2, knot + Vec3::Y * 2., knot + Vec3::Y * 4.);
        m.lock(
            p.hair,
            0.93,
            &[
                (knot + Vec3::Y * 3., 3.9),
                (knot + vec3(0., 9., -5.), 5.6),
                (knot + bend, 4.1),
                (knot + tip, 0.13),
            ],
        );
        return;
    }
    let fan = if avatar.costume.species == Species::Goblin {
        4.6
    } else {
        1.2
    };
    let height = 4.6 * f32::from(avatar.appearance.style);
    for i in 0..6_u8 {
        let t = f32::from(i);
        let root = vec3(0., 19. - (t - 1.).powi(2), 9. - 6.2 * t);
        let peak = 39. - 1.97 * t * t + height;
        let dye = p.hair.tone(0.92 + 0.18 * (t * 2.4).sin());
        m.lock(
            dye,
            1.,
            &[
                (root, 4.),
                (root + vec3(0., 7., 0.), 6.4),
                (vec3(1., peak * 0.77, -t * 7.), 4.7),
                (vec3((t - 1.7) * fan, peak, -11. - t * 6.), 0.19),
            ],
        );
    }
}
