//! The shoulder carries the arm and short coverts. The hand, hinged at the
//! carpal joint, carries the long flight feathers or the fingers of the web.
//! All lengths below are in the same centimetres as the sculptor.

use super::{Gait, Joint, Paint, Palette, SIDES, Sculpt, Species};
use bevy::prelude::*;

#[derive(Clone, Copy)]
pub(super) struct Wing {
    species: Species,
    wrist: Vec3,
    span: f32,
}

impl Wing {
    pub(super) fn new(species: Species) -> Option<Self> {
        let (wrist, span) = match species {
            Species::Angel => (vec3(43., 32., -17.), 1.),
            Species::Raven => (vec3(34., 19., -16.), 0.79),
            Species::Owl => (vec3(35., 16., -16.), 0.72),
            Species::Hawk => (vec3(39., 27., -17.), 0.9),
            Species::Demon => (vec3(46., 38., -17.), 1.),
            Species::Drake => (vec3(43., 30., -16.), 0.88),
            _ => return None,
        };
        Some(Self {
            species,
            wrist,
            span,
        })
    }

    pub(super) fn pose(self, body: Transform, gait: &Gait, seconds: f32) -> [Transform; 4] {
        let mut joints = [Transform::IDENTITY; 4];
        let tempo = if self.species == Species::Angel {
            1.17
        } else {
            1.83
        };
        let phase = seconds * tempo;
        // A short flex interrupts the slow breathing cycle. The hand lags
        // slightly behind the shoulder and draws in during a running stride.
        let flex = (0.413 * phase - 2.8).cos().max(0.).powi(8) * (1. - gait.stride);
        let sweep = 0.087 * phase.sin() + flex * 0.21 + gait.run * 0.25;
        let raise = 0.047 * (phase + 0.9).sin() + 0.135 * flex - 0.05 * gait.rebound;
        let wrist = 0.066 * (phase - 0.6).sin() - 0.11 * flex + 0.094 * gait.run;
        for (index, side) in SIDES.into_iter().enumerate() {
            let arm = Transform::from_translation(body.transform_point(vec3(
                0.103 * side,
                0.394,
                -0.084,
            )))
            .with_rotation(
                body.rotation
                    * Quat::from_rotation_y(side * sweep)
                    * Quat::from_rotation_z(side * raise),
            )
            .with_scale(Vec3::splat(self.span));
            let hand = Transform::from_translation(flank(self.wrist, side) * 0.01)
                .with_rotation(Quat::from_rotation_z(side * wrist));
            joints[index] = arm;
            joints[index + 2] = arm.mul_transform(hand);
        }
        joints
    }

    pub(super) fn append(self, parts: &mut Vec<(Joint, Sculpt)>, p: &Palette) {
        for (index, side) in SIDES.into_iter().enumerate() {
            let (arm, hand) = if matches!(self.species, Species::Demon | Species::Drake) {
                self.webbing(p, side)
            } else {
                self.plumage(p, side)
            };
            parts.push((Joint::Wing(index), arm));
            parts.push((Joint::Wing(index + 2), hand));
        }
    }

    fn plumage(self, p: &Palette, side: f32) -> (Sculpt, Sculpt) {
        let angel = self.species == Species::Angel;
        let pearl = Paint::from([251, 242, 222]);
        let (down, mantle, tip) = match self.species {
            Species::Angel => (pearl, Paint::from([189, 199, 222]), p.gold),
            Species::Raven => (
                p.skin.mix(Paint::from([43, 107, 129]), 0.26),
                p.skin,
                p.skin.mix(Paint::from([116, 87, 152]), 0.24),
            ),
            Species::Owl => (p.ivory.mix(p.skin, 0.23), p.skin, p.skin.tone(0.24)),
            _ => (p.skin.tone(1.16), p.skin.mix(p.ink, 0.53), p.ink),
        };
        let mut arm = Sculpt::default();
        let mut hand = Sculpt::default();
        let joint = flank(self.wrist, side);
        let shoulder = joint * 0.43 + vec3(0., 5., 1.);
        arm.sweep(
            mantle,
            1.,
            &[
                (Vec3::ZERO, 4.),
                (shoulder, 5.),
                (joint * 0.77 + vec3(0., 3., 0.), 4.),
                (joint, 5.),
            ],
        );
        // Stagger the vanes in depth. From the front or the back there is
        // always a shadow between successive layers of the fan.
        for i in 0..=7_u8 {
            let t = f32::from(i) / 7.;
            let root = joint * t + Vec3::Y * (t * (1. - t) * 17.);
            let end = flank(vec3(8. + t * 38., -35. - 23. * t, -28. - 12. * t), side);
            feather(&mut arm, [mantle, tip], root, end, 6.7);
            for face in SIDES {
                let offset = Vec3::Z * face;
                let shade = if i % 2 == 0 { 0.86 } else { 1.06 };
                feather(
                    &mut arm,
                    [down.tone(shade), mantle],
                    root + offset * 3.,
                    root.lerp(end, 0.53) + offset * 3.4,
                    6.3,
                );
                feather(
                    &mut arm,
                    [down, down.tone(0.85)],
                    root + offset * 2.7 + Vec3::Y * 7.5,
                    root.lerp(end, 0.24) + offset * 6. + vec3(side * 7., 0., 0.),
                    4.9,
                );
            }
        }
        for i in 0..=12_u8 {
            let t = f32::from(i) / 12.;
            let arc = (t * std::f32::consts::FRAC_PI_2).sin();
            let lift = if angel { 130. } else { 90. };
            let outer = vec3(
                (if angel {
                    45. + 59. * arc
                } else {
                    34. + 46. * arc
                }) - 14. * t.powi(6),
                -59. + lift * t.powi(2),
                -39. + 10. * t,
            );
            let end = flank(outer - self.wrist, side) * (1. + 0.026 * (t * 29.).sin());
            let root = vec3(side * (t - 0.5) * 7., -4. + t * 6., 5. * t - 3.);
            let shade = 0.96 + 0.14 * (f32::from(i) * 3.8).cos();
            let vane = if angel {
                down.mix(mantle, 0.48)
            } else {
                mantle
            };
            feather(&mut hand, [vane.tone(shade), tip], root, end, 8.1);
            for face in SIDES {
                let at = root + Vec3::Z * face * 3.3;
                feather(
                    &mut hand,
                    [down.tone(shade), mantle],
                    at,
                    at.lerp(end, 0.47) + Vec3::Z * face * 1.8,
                    5.5,
                );
            }
        }
        // The small thumb feathers cover the bend between arm and hand
        // without bridging the hinge with a rigid surface.
        for i in 0..4_u8 {
            let t = f32::from(i);
            let root = vec3(side * (t - 11.), 1.6 - t * 2., 2.);
            let end = vec3(side * (11. + 1.47 * t), 9. - t * 6., 6.);
            feather(&mut hand, [down, mantle], root, end, 5.1);
        }
        (arm, hand)
    }

    fn webbing(self, p: &Palette, side: f32) -> (Sculpt, Sculpt) {
        let mut arm = Sculpt::default();
        let mut hand = Sculpt::default();
        let drake = self.species == Species::Drake;
        let ridges = p.skin.mix(p.ink, 0.63);
        let silk = p.skin.mix(
            if drake {
                p.jewel
            } else {
                Paint::from([219, 52, 23])
            },
            0.22,
        );
        let bone = p.ivory.mix(p.skin, 0.21);
        let joint = flank(self.wrist, side);
        let elbow = flank(vec3(17., 11., -7.), side);
        arm.sweep(
            ridges,
            0.91,
            &[
                (Vec3::ZERO, 4.9),
                (elbow, 5.),
                (joint * 0.76, 2.7),
                (joint, 4.6),
            ],
        );
        let base = flank(vec3(6., -42., -28.), side);
        let overlap = flank(vec3(31., -58., -35.), side);
        membrane(&mut arm, silk, joint, Vec3::ZERO, base);
        membrane(&mut arm, silk, joint, base, overlap);
        arm.cord(ridges, 1.5, joint, base);
        hand.sweep(
            bone,
            0.92,
            &[
                (Vec3::ZERO, 3.5),
                (vec3(side * 3., 7., -2.), 2.5),
                (vec3(side * 4., 15., -5.), 0.16),
            ],
        );
        let fingers = [
            vec3(22., -56., -34.),
            vec3(48., -74., -42.),
            vec3(74., -53., -43.),
            vec3(94., -27., -36.),
            vec3(107., 7., -32.),
        ]
        .map(|at| flank(at, side) - joint);
        for pair in fingers.windows(2) {
            membrane(&mut hand, silk, Vec3::ZERO, pair[0], pair[1]);
        }
        for tip in fingers {
            let middle = arc_point(Vec3::ZERO, tip, 0.48);
            hand.sweep(
                ridges,
                1.,
                &[
                    (Vec3::ZERO, 3.5),
                    (arc_point(Vec3::ZERO, tip, 0.24), 2.3),
                    (middle, 1.93),
                    (arc_point(Vec3::ZERO, tip, 0.73), 1.4),
                    (tip, 0.74),
                ],
            );
            hand.sweep(
                bone,
                1.,
                &[(tip * 0.99, 1.05), (tip + vec3(1.5 * side, -5., 0.), 0.08)],
            );
            if drake {
                hand.sweep(
                    p.gold,
                    0.9,
                    &[(middle, 2.3), (middle + vec3(side * 4., 4., 0.), 0.11)],
                );
            }
        }
        (arm, hand)
    }
}

fn flank(point: Vec3, side: f32) -> Vec3 {
    vec3(point.x * side, point.y, point.z)
}

fn arc_point(start: Vec3, end: Vec3, reach: f32) -> Vec3 {
    start.lerp(end, reach) + vec3(end.x * 0.37, 22., 3.) * (reach * (1. - reach))
}

fn membrane(mesh: &mut Sculpt, silk: Paint, start: Vec3, left: Vec3, right: Vec3) {
    // Narrow double-sided strips form the curved scallop between fingers.
    // Start just past the knuckle to avoid a degenerate first row.
    let panel = |t: f32, v: f32| {
        let curve = v * (1. - v);
        let reach = (0.025 + 0.975 * t) * (1. - 0.78 * t.powi(3) * curve);
        let point = arc_point(start, left.lerp(right, v), reach);
        let depth = 59. * reach * (1. - reach) * curve;
        let tint = 0.34 + 2.94 * curve + 0.15 * (v * 34. - t).cos() - reach * 0.19;
        (point - Vec3::Z * depth, silk.tone(tint))
    };
    for i in 0..8_u8 {
        let across = f32::from(i) / 8.;
        for face in SIDES {
            mesh.painted_panel(8, |t| {
                let mut strip = [panel(t, across), panel(t, across + 0.125)];
                if face < 0. {
                    strip.reverse();
                }
                strip
            });
        }
    }
}

/// A hollowed, split vane with a raised shaft and a contrasting terminal
/// band. The two faces share a continuous edge so the shadow is closed.
pub(super) fn feather(m: &mut Sculpt, [plume, tip]: [Paint; 2], root: Vec3, end: Vec3, width: f32) {
    let direction = (end - root).normalize();
    let across = direction.cross(Vec3::Z).normalize();
    let normal = across.cross(direction);
    let flight = root.distance_squared(end) > 31. * 31.;
    let rows = [
        (0.03, 0.24),
        (0.23, 0.83),
        (0.48, 1.),
        (0.65, 0.89),
        (0.76, 0.69),
        (0.81, 0.56),
        (0.93, 0.22),
        (0.995, 0.029),
    ];
    m.painted_rings(8, rows.len(), root, end, plume, |i, a| {
        let (t, size) = rows[i];
        let (lateral, face) = a.sin_cos();
        let groove = lateral.abs();
        let bow = 1.76 * t * (1. - t);
        let rake = if flight {
            (direction.x * 3.).clamp(-0.91, 0.91)
        } else {
            0.
        };
        let center = root.lerp(end, t) + (normal + across * rake) * bow * width;
        let offset = lateral * across + (0.21 - 0.17 * groove) * face * normal;
        let dye = if i == 5 || i == 7 { tip } else { plume };
        let light = 1.25 - groove * 0.77 + 0.14 * lateral - 0.56 * (1. - t).powi(3);
        let notch = if flight {
            0.48 * groove * size * width
        } else {
            0.
        };
        (
            center + offset * size * width - direction * notch,
            dye.tone(light),
        )
    });
}
