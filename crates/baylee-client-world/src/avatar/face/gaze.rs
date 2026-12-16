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
    scale: f32,
    height: f32,
    tilt: f32,
    lash: f32,
}

impl Eye {
    const HALF_WIDTH: f32 = 3.92;

    fn new(p: &Palette, side: f32) -> Self {
        let (aperture, rise) = match p.face {
            1 => (0.94, 0.08),
            2 => (1.08, -0.09),
            3 if side < 0. => (0.8, 0.),
            4 => (1.03, -0.1),
            5 => (1.06, 0.12),
            6 => (0.94, 0.05),
            7 => (1.08, -0.06),
            _ => (1., 0.),
        };
        let (height, lash) = if p.gender == Gender::Feminine {
            (1.25, 0.37)
        } else {
            (1.09, 0.25)
        };
        let tilt = if p.feline || p.people == People::Elf {
            0.47
        } else {
            0.18
        };
        let scale = p.sculpt.eye_scale();
        Self {
            centre: (8.22 + p.sculpt.eye_offset()) * side,
            scale,
            height: aperture * if p.feline { 1.62 } else { height } * scale,
            tilt: (tilt + rise + 0.53 * p.sculpt.eye_tilt) * side * scale,
            lash,
        }
    }

    /// x runs left to right on both eyes, keeping the winding of the strips
    /// and the reflections consistent. The lid corners sink into the temple.
    fn opening(&self, p: &Palette, x: f32) -> [Vec3; 2] {
        let t = (x - self.centre) / (Self::HALF_WIDTH * self.scale);
        let crown = (1. - t * t).max(0.025);
        // The high point of the upper eyelid is slightly nasal, while
        // the lower lid dips towards the temple.
        let y = self.tilt * t - 0.24 * self.centre.signum() * t * crown;
        let h = self.height * crown;
        // Bring the cornea forwards only where a low brow, a raised cheek
        // or a tilted corner would otherwise bury the edge of the lid.
        let clearance = 0.42 * p.sculpt.eye_size.max(0.)
            + 0.27 * (-p.sculpt.brow_height).max(0.)
            + 0.14 * p.sculpt.cheekbones.max(0.)
            + 0.36 * (p.sculpt.eye_tilt * t).abs();
        let z = surface(p, x, 0.).z + 0.08 + 0.81 * crown + clearance;
        [vec3(x, y - 0.72 * h, z), vec3(x, y + h, z)]
    }

    fn paint(&self, mesh: &mut Sculpt, p: &Palette) {
        let white = if p.feline {
            p.eye.mix(p.ivory, 0.38)
        } else {
            p.ivory.mix(Paint::from([246, 235, 223]), 0.65)
        };
        let sample = |f| {
            self.opening(
                p,
                self.centre + (2. * f - 1.) * Self::HALF_WIDTH * self.scale,
            )
        };
        mesh.painted_panel(16, |f| {
            let [bottom, top] = sample(f);
            let t = (2. * f - 1.) * self.centre.signum();
            let sclera = white.mix(p.skin.flush(0.86), 0.58 * (-t).max(0.).powi(5));
            let light = 0.79 - 0.38 * t.powi(2);
            [
                (bottom, sclera.tone(light)),
                (top, sclera.tone(0.53 * light)),
            ]
        });
        for side in SIDES {
            let upper = side > 0.;
            let contour = |f| {
                let taper = 0.2 + 3.2 * f * (1. - f);
                // Cover the outer edge of the iris, including at a grazing
                // viewing angle. Bury both tips of the lash in the skin.
                let edge =
                    sample(f)[usize::from(upper)] + vec3(0., -side * 0.046, 0.48 * taper - 0.18);
                let outer = (2. * f - 1.) * self.centre.signum();
                let width = if upper {
                    self.lash * (1. + 0.66 * outer)
                } else {
                    -0.16
                };
                let rim = edge + vec3(0., width * taper, 0.02);
                (edge, rim, taper)
            };
            mesh.painted_panel(16, |f| {
                let (edge, rim, _) = contour(f);
                if upper {
                    [(edge, p.ink), (rim, p.hair.mix(p.ink, 0.65))]
                } else {
                    [(rim, p.skin.tone(0.71)), (edge, p.skin.flush(0.47))]
                }
            });
            // Return the lid to the eye socket. This also closes the gap
            // between the cornea and the cheek when seen in profile.
            mesh.painted_panel(16, |f| {
                let (_, rim, taper) = contour(f);
                let fold = surface(p, rim.x, rim.y + side * taper * 1.61) - Vec3::Z * 0.16;
                if upper {
                    [(rim, p.skin.tone(0.91)), (fold, p.skin.tone(0.64))]
                } else {
                    [(fold, p.skin.tone(0.91)), (rim, p.skin)]
                }
            });
        }
        self.iris(mesh, p);
    }

    fn iris(&self, mesh: &mut Sculpt, p: &Palette) {
        let radius = self.scale * if p.feline { 2.11 } else { 1.74 };
        let pupil = self.scale * if p.feline { 0.39 } else { 0.93 };
        let centre = self.centre * 0.976;
        // A dark limbal ring, a lit lower iris and the pupil. Clip each
        // chord to the opening so a narrow eye keeps the same iris size.
        for (width, height, depth, pigment) in [
            (radius, radius, 0.09, p.ink),
            (radius * 0.86, radius * 0.87, 0.17, p.eye),
            (
                pupil,
                if p.feline {
                    self.height * 0.79
                } else {
                    0.82 * self.scale
                },
                0.25,
                p.ink.tone(0.12),
            ),
        ] {
            mesh.painted_panel(12, |f| {
                let t = (2. * f - 1.) * 0.998;
                let [mut bottom, mut top] = self.opening(p, centre + t * width);
                let h = height * (1. - t * t).sqrt();
                let y = (0.19 * self.scale).clamp(bottom.y + 0.02, top.y - 0.02);
                bottom.y = bottom.y.max(y - h);
                top.y = top.y.min(y + h);
                let forward = Vec3::Z * depth;
                [
                    (
                        bottom + forward,
                        pigment.tone(1.41 - t * t * 0.68 + 0.17 * (21. * t).cos()),
                    ),
                    (top + forward, pigment.tone(0.39)),
                ]
            });
        }
        let [bottom, top] = self.opening(p, centre - 0.56 * self.scale);
        mesh.bead(
            Paint::from([255; 3]),
            bottom.lerp(top, 0.7) + Vec3::Z * 0.34,
            vec3(0.32, 0.27, 0.14) * self.scale,
        );
    }
}
