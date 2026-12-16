//! Both lids, the cornea and its reflections blink as one joint. The irises
//! sit behind the lids even when the scarred face narrows one eye.

use super::{Gender, Paint, Palette, People, SIDES, Sculpt, surface};
use bevy::prelude::*;

pub(in crate::avatar) fn eyes(p: &Palette) -> Sculpt {
    let mut mesh = Sculpt::default();
    for side in SIDES {
        Eye::new(p, side).paint(&mut mesh, p);
    }
    mesh
}

struct Eye {
    centre: f32,
    height: f32,
    tilt: f32,
    lash: f32,
}

impl Eye {
    const HALF_WIDTH: f32 = 4.54;

    fn new(p: &Palette, side: f32) -> Self {
        let aperture = match p.face {
            1 => 0.86,
            2 => 1.14,
            3 if side < 0. => 0.78,
            _ => 1.,
        };
        let (height, lash) = if p.gender == Gender::Feminine {
            (1.51, 0.53)
        } else {
            (1.29, 0.34)
        };
        let tilt = if p.feline || p.people == People::Elf {
            0.83
        } else {
            0.32
        };
        Self {
            centre: 8.22 * side,
            height: aperture * if p.feline { 1.89 } else { height },
            tilt: tilt * side,
            lash,
        }
    }

    /// x runs left to right on both eyes, keeping the winding of the strips
    /// and the reflections consistent. The lid corners sink into the temple.
    fn opening(&self, p: &Palette, x: f32) -> [Vec3; 2] {
        let t = (x - self.centre) / Self::HALF_WIDTH;
        let crown = (1. - t * t).max(0.025);
        let y = self.tilt * t;
        let h = self.height * crown;
        let z = surface(p, x, 0.).z + 0.24 + 1.64 * crown;
        [vec3(x, y - 0.79 * h, z), vec3(x, y + h, z)]
    }

    fn paint(&self, mesh: &mut Sculpt, p: &Palette) {
        let white = if p.feline {
            p.eye.mix(p.ivory, 0.38)
        } else {
            p.ivory.mix(Paint::from([246, 235, 223]), 0.65)
        };
        let sample = |f| self.opening(p, self.centre + (2. * f - 1.) * Self::HALF_WIDTH);
        mesh.painted_panel(16, |f| {
            let [bottom, top] = sample(f);
            let light = 1. - 0.49 * (2. * f - 1.).powi(2);
            [(bottom, white.tone(light)), (top, white.tone(0.54 * light))]
        });
        for side in SIDES {
            let upper = side > 0.;
            let contour = |f| {
                let edge = sample(f)[usize::from(upper)];
                let taper = 0.2 + 3.2 * f * (1. - f);
                let width = if upper { self.lash } else { -0.34 };
                let rim = edge + vec3(0., width * taper, 0.31);
                (edge, rim, taper)
            };
            mesh.painted_panel(16, |f| {
                let (edge, rim, _) = contour(f);
                if upper {
                    [(edge, p.ink), (rim, p.hair.mix(p.ink, 0.83))]
                } else {
                    [(rim, p.skin.tone(0.36)), (edge, p.skin.tone(0.82))]
                }
            });
            // Return the lid to the eye socket. This also closes the gap
            // between the cornea and the cheek when seen in profile.
            mesh.painted_panel(16, |f| {
                let (_, rim, taper) = contour(f);
                let fold = surface(p, rim.x, rim.y + side * taper * 1.24) - Vec3::Z * 0.28;
                if upper {
                    [(rim, p.skin.tone(0.85)), (fold, p.skin.tone(0.43))]
                } else {
                    [(fold, p.skin.tone(0.66)), (rim, p.skin)]
                }
            });
        }
        self.iris(mesh, p);
    }

    fn iris(&self, mesh: &mut Sculpt, p: &Palette) {
        let radius = if p.feline { 2.25 } else { 1.78 };
        let pupil = if p.feline { 0.39 } else { 0.88 };
        let centre = self.centre * 0.985;
        // A dark limbal ring, a lit lower iris and the pupil. Clip each
        // chord to the opening so a narrow eye keeps the same iris size.
        for (width, height, depth, pigment) in [
            (radius, radius, 0.09, p.ink),
            (radius * 0.86, radius * 0.87, 0.17, p.eye),
            (pupil, self.height * 0.76, 0.25, p.ink.tone(0.14)),
        ] {
            mesh.painted_panel(12, |f| {
                let t = (2. * f - 1.) * 0.998;
                let [mut bottom, mut top] = self.opening(p, centre + t * width);
                let h = height * (1. - t * t).sqrt();
                let y = ((bottom.y + top.y) * 0.5).clamp(-0.15, 0.15);
                bottom.y = bottom.y.max(y - h);
                top.y = top.y.min(y + h);
                let forward = Vec3::Z * depth;
                [
                    (bottom + forward, pigment.tone(1.54 - t * t * 0.6)),
                    (top + forward, pigment.tone(0.46)),
                ]
            });
        }
        let [bottom, top] = self.opening(p, centre - 0.51);
        mesh.bead(
            Paint::from([255; 3]),
            bottom.lerp(top, 0.66) + Vec3::Z * 0.34,
            Vec3::splat(0.26),
        );
    }
}
