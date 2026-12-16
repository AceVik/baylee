//! Wearable head and shoulder pieces. Trim and lining use the enclosing
//! mesh's vertex colours, so the complete outfit keeps one draw per joint.

use baylee_world_protocol::{Gender, Item};
use bevy::prelude::*;

use super::SIDES;
use super::finish::{Mantle, Setting};
use super::palette::{Paint, Palette};
use super::sculpt::Sculpt;

/// Dawn Crown. An alternating row of deep flutes and seven taller leaves.
pub(super) fn crown(m: &mut Sculpt, p: &Palette, item: Item) {
    let diadem = p.gender == Gender::Feminine;
    let Setting { metal, gem, glint } = Setting::new(p, item);
    let band = [
        (8.5, 27.1, p.leather),
        (9.6, 28.1, metal.tone(1.34)),
        (10.4, 27.6, metal.tone(0.58)),
        (15.8, 27.1, metal),
        (17., 27.8, metal.tone(1.42)),
    ];
    m.painted_rings(
        28,
        band.len(),
        Vec3::Y * 10.,
        Vec3::Y * 16.,
        metal,
        |i, a| {
            let (height, radius, colour) = band[i];
            let (lateral, front) = a.sin_cos();
            let flute = (a * 7.).cos();
            let crest = flute * (i as f32 * 0.63) + 2. * lateral.abs()
                - if diadem {
                    4.1 * front.max(0.).powi(8)
                } else {
                    0.
                };
            (
                vec3(radius * lateral, height + crest, radius * front - 0.8),
                colour.tone(1. + 0.38 * flute),
            )
        },
    );
    for index in -3_i8..=3 {
        let angle = f32::from(index) * 0.46;
        let (lateral, front) = angle.sin_cos();
        let base = vec3(lateral * 26., 14., front * 26. - 0.8);
        let rise = if index == 0 {
            22.
        } else if index.abs() == 2 {
            16.
        } else {
            10.
        };
        m.painted_rings(6, 3, base, base + Vec3::Y * rise, metal, |row, a| {
            let (level, width, flare) = [(0., 4.8, 0.), (0.33, 5.2, 1.2), (0.94, 0.7, 0.4)][row];
            let across = a.sin() * width * if diadem { 0.69 } else { 1.08 };
            let out = a.cos() * 2.4 + flare;
            let point = base
                + vec3(
                    front * across + lateral * out,
                    level * rise
                        - if diadem {
                            3.2 * (1. - level) * front
                        } else {
                            0.
                        },
                    front * out - lateral * across,
                );
            (point, metal.tone(0.83 + 0.56 * (a + 0.51).cos()))
        });
        m.bead(
            gem,
            base + vec3(lateral * 2.3, 3., front * 2.4),
            vec3(1.92, 3., 1.78),
        );
    }
    m.bead(p.ink, vec3(0., 14., 28.3), vec3(4.5, 6.7, 1.9));
    m.bead(gem, vec3(0., 14., 29.8), vec3(3.4, 5.7, 2.1));
    m.bead(glint, vec3(-0.88, 16., 31.7), vec3(0.7, 1.2, 0.41));
}

/// Starfall Hood. Sweep the shell from the trailing point towards the face,
/// then turn it back under itself. Recessing the last cap behind the eyes
/// leaves the opening clear even while the wearer nods or turns.
pub(super) fn hood(m: &mut Sculpt, p: &Palette, item: Item) {
    let close = p.gender == Gender::Feminine;
    let (shell, metal, stone) = if item == Item::BoarCap {
        (
            Paint::from([129, 70, 40]),
            Paint::from([178, 113, 64]),
            Paint::from([247, 215, 164]),
        )
    } else {
        (Paint::from([37, 54, 105]), p.gold, p.jewel)
    };
    let rows = [
        (-41., 20., 4., 7., shell.tone(0.34)),
        (-33., 16., 17., 18., shell),
        (-24., 7., 25., 27., shell.tone(0.59)),
        (-10., 4., 31., 32., shell.tone(1.22)),
        (4., 3., 32., 31., shell),
        (12., 1., 31., 29., shell.tone(0.48)),
        (16., 1., 30., 28., metal),
        (17., 0., 29., 27., shell.tone(1.46)),
        (18., 0., 25., 24., metal.tone(1.39)),
        (18., 0., 24., 23., p.ink),
        (7., 0., 21., 20., p.ink),
    ];
    m.painted_rings(
        30,
        rows.len(),
        vec3(-3., 15., -45.),
        Vec3::ZERO,
        shell,
        |i, angle| {
            let (depth, up, width, height, paint) = rows[i];
            let (lateral, down) = angle.sin_cos();
            let fold = (angle * 8. + depth * 0.075).cos();
            let peak = (-down).max(0.).powi(if close { 9 } else { 4 });
            let forward = depth + 12. * peak + 2. * fold - down.max(0.) * 10.;
            let drape = down.max(0.).powi(2) * if close { 14. } else { 8. };
            let point = vec3(
                lateral * (width + fold),
                up - height * down - drape + fold,
                forward,
            );
            (point, paint.tone(0.87 + fold * 0.33))
        },
    );
    for side in SIDES {
        for (x, y, z) in [(12., 23., 20.), (24., 13., 17.), (27., -3., 17.)] {
            let at = vec3(side * x, y, z);
            m.cord(metal, 0.73, at - 2.5 * Vec3::Y, at + 2.5 * Vec3::Y);
            m.cord(p.ivory, 0.62, at - 1.9 * Vec3::X, at + 1.9 * Vec3::X);
        }
    }
    m.bead(metal, vec3(0., 21., 28.2), vec3(3.75, 4.66, 1.97));
    m.bead(stone, vec3(0., 21., 29.5), vec3(2.42, 3.64, 1.7));
}

/// Amberleaf Mantle. The outer ruff sits across the back and breaks into
/// individual tufts around the collar, with the pendant slot below it.
pub(super) fn mantle(m: &mut Sculpt, p: &Palette, finish: Mantle) {
    let narrow = p.gender == Gender::Feminine;
    let Mantle {
        dye,
        fur,
        metal,
        gem,
        ..
    } = finish;
    let rows = [
        (37., 29., 17., dye.tone(0.54)),
        (38., 29.3, 17.3, metal),
        (39., 29., 17., dye),
        (43., 28., 17.8, dye.tone(1.44)),
        (44., 29., 18.6, p.leather),
        (45., 29.5, 19.5, fur.tone(0.62)),
        (47., 26., 19., fur),
        (51., 17., 15., fur.tone(1.19)),
        (52., 13., 12., p.leather.tone(0.78)),
    ];
    m.painted_rings(
        32,
        rows.len(),
        Vec3::Y * 37.,
        Vec3::Y * 51.,
        dye,
        |i, angle| {
            let (height, width, depth, colour) = rows[i];
            let (lateral, front) = angle.sin_cos();
            let tuft = (16. * angle).cos() + 0.56 * (9. * angle).sin();
            let point = vec3(
                (width + tuft) * lateral,
                height - 4.8 * front
                    + 1.13 * tuft
                    + if narrow { 4.2 * lateral * lateral } else { 0. },
                depth * front + 1.65,
            );
            (point, colour.tone(0.93 + 0.27 * tuft))
        },
    );
    for side in SIDES {
        for i in 0..5_u8 {
            let drift = f32::from(i);
            let root = vec3(
                (6. + 4.8 * drift) * side,
                44. + if narrow { 1.13 } else { 0.42 } * drift,
                18.7 - 0.63 * drift * drift,
            );
            m.sweep(
                fur,
                0.67,
                &[
                    (root + Vec3::Y * 1.8, 1.47),
                    (root, 3.27),
                    (root + vec3(2.1 * side, -6.6 - drift.sin(), 1.67), 0.18),
                ],
            );
        }
        m.cord(metal, 0.6, vec3(side * 12., 37., 19.), vec3(0., 32.5, 20.));
    }
    m.bead(metal, vec3(0., 33., 20.), vec3(3.2, 4.2, 1.64));
    m.bead(gem, vec3(0., 33., 21.), vec3(1.8, 2.64, 1.32));
}

/// Duskwing Pauldrons. Blue steel fans sit on the moving upper arms. The
/// exposed edges of their feathers and a dark eye catch the map camera.
pub(super) fn pauldron(m: &mut Sculpt, p: &Palette, side: f32, item: Item) {
    let (steel, rim, gem) = match item {
        Item::StormGuard => (
            Paint::from([46, 61, 138]),
            Paint::from([236, 195, 86]),
            Paint::from([164, 221, 255]),
        ),
        Item::GriffinGuard => (
            Paint::from([192, 122, 34]),
            Paint::from([255, 216, 112]),
            Paint::from([255, 130, 23]),
        ),
        _ => (Paint::from([60, 99, 145]), p.gold, p.jewel),
    };
    for i in 0..5_u8 {
        let layer = f32::from(i);
        let base = vec3(4.5 * side, -5. + 2.1 * layer, 9.2 - layer * 3.8);
        let tip = base + vec3((11. + 1.4 * layer) * side, 4. + layer * 2.3, -4.5);
        let plate = match item {
            Item::StormGuard => steel.mix(gem, [0.02, 0.16, 0.52, 0.13, 0.04][usize::from(i)]),
            Item::GriffinGuard => steel.mix(rim, [0.14, 0.55, 0.22, 0.72, 0.11][usize::from(i)]),
            _ => steel.tone(0.87 + layer * 0.12),
        };
        m.sweep(
            plate,
            1.04,
            &[
                (base, 3.2),
                (base.lerp(tip, 0.39), 4.4),
                (base.lerp(tip, 0.74), 2.51),
                (tip, 0.23),
            ],
        );
        m.sweep(
            rim,
            0.77,
            &[
                (base + Vec3::Z * 3.75, 0.92),
                (base.lerp(tip, 0.39) + Vec3::Z * 4.46, 0.86),
                (base.lerp(tip, 0.74) + Vec3::Z * 2.68, 0.61),
                (tip, 0.16),
            ],
        );
    }
    let eye = vec3(5.1 * side, -4.5, 12.31);
    m.bead(rim, eye, vec3(4.32, 3.63, 1.89));
    m.bead(p.ink, eye + Vec3::Z * 1.48, vec3(2.11, 2.8, 1.08));
    m.bead(gem, eye + Vec3::Z * 2.25, vec3(1.07, 2.03, 0.78));
}
