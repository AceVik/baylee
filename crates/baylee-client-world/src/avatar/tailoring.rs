//! Folded shoulder cowl, metalwork and the cut of the surcoat. Seam
//! highlights and cast shadows are painted onto the same rows as the folds.

use baylee_world_protocol::People;
use bevy::prelude::*;

use super::SIDES;
use super::palette::{Paint, Palette};
use super::sculpt::Sculpt;

pub(super) fn coat(m: &mut Sculpt, dye: Paint) {
    // A close waist below a barrel-shaped rib cage.
    let rows = [
        (-3., 16., 12.),
        (6., 18., 13.),
        (11., 16., 11.6),
        (15., 16.3, 12.4),
        (19., 16.8, 12.2),
        (26., 18.9, 12.9),
        (30., 20., 13.7),
        (34., 21.4, 14.),
        (42., 23., 13.),
        (46., 19., 11.),
        (49., 10., 9.),
    ];
    m.painted_rings(
        28,
        rows.len(),
        Vec3::NEG_Y * 3.,
        Vec3::Y * 49.,
        dye,
        |i, a| {
            let (y, width, depth) = rows[i];
            let (u, v) = a.sin_cos();
            let pleat = (a * 9. + (y * 0.21_f32).sin()).cos();
            let pull = (y * 0.52 + u.abs() * 3.).sin();
            let edge = 0.48 * pleat + 0.29 * pull;
            let shade = 0.84 + 0.14 * pleat + 0.16 * pull;
            (
                vec3(u * (width + edge), y + 0.3 * pull, v * (depth + edge)),
                dye.tone(shade),
            )
        },
    );
}

pub(super) fn skirt(m: &mut Sculpt, p: &Palette, dye: Paint) {
    let rows = [
        (-17.8, 25.2, 19.8, p.ink),
        (-17., 25.7, 19.4, p.gold),
        (-16., 25.5, 19.2, p.hem),
        (-14., 25., 19., p.hem),
        (-13.3, 24.7, 18.8, p.gold),
        (-12.7, 24.6, 18.5, dye),
        (-7.1, 21.7, 15.9, dye),
        (0., 18., 12.8, dye),
        (3., 16., 10., p.hem),
    ];
    m.painted_rings(
        32,
        rows.len(),
        Vec3::NEG_Y * 17.,
        Vec3::Y * 3.,
        dye,
        |i, a| {
            let (y, width, depth, colour) = rows[i];
            let (lateral, front) = a.sin_cos();
            let pleat = (10. * a + 0.2 * (y * 0.5_f32).cos()).cos();
            let split = front.max(0.).powi(32) * 6.;
            let fall = (3. - y) / 20.;
            let hem = fall * (split - lateral * 2.4 + (a * 5.).sin() * 1.6);
            let edge = fall * pleat;
            (
                vec3(
                    lateral * (width + edge),
                    y + hem,
                    front * (depth + edge) + fall,
                ),
                colour.tone(0.82 + 0.25 * pleat),
            )
        },
    );
}

pub(super) fn scarf(m: &mut Sculpt, p: &Palette, dye: Paint) {
    // Each wrap crosses the previous one, gathering into a pin to one side.
    let rows = [
        (31., 12., 12.9, dye.tone(0.34)),
        (34., 16.8, 15.2, dye.tone(0.96)),
        (36., 18.4, 15.6, dye.tone(1.46)),
        (38., 19., 15., dye.tone(0.5)),
        (39., 21.1, 16., dye.tone(0.75)),
        (40.7, 21.9, 16.8, p.gold),
        (41.3, 21.8, 16.9, dye.tone(1.3)),
        (44., 21.9, 16.3, dye),
        (46., 18., 15., dye.tone(0.52)),
        (48., 17., 15.2, dye.tone(0.99)),
        (50., 15., 14.4, dye.tone(1.69)),
        (52., 11., 11., dye),
    ];
    m.painted_rings(28, rows.len(), Vec3::Y * 32., Vec3::Y * 52., dye, |i, a| {
        let (y, width, depth, colour) = rows[i];
        let (lateral, facing) = a.sin_cos();
        let front = facing.max(0.).powi(2);
        let drape = (i as f32 * 0.37).cos() * lateral * 2.6;
        let folds = (a * 6. + y * 0.29).cos();
        let line = y + drape - 3.8 * front + 1.4 * (3. * a).sin() + 0.38 * folds;
        let point = vec3(
            width * lateral,
            line,
            0.63 + (depth + 0.37 * folds) * facing,
        );
        (point, colour.tone(0.87 + 0.19 * folds))
    });
    let pin = vec3(-10., 39., 16.);
    m.bead(p.ink, pin - Vec3::Z, vec3(4.7, 4.7, 1.8));
    m.bead(p.gold, pin, vec3(4., 4., 1.6));
    m.bead(p.jewel, pin + Vec3::Z, vec3(2., 2.67, 1.26));
    for s in SIDES {
        let tip = pin + vec3(5. * s, 4., 0.4);
        match p.people {
            People::Elf => {
                for n in 0..3_u8 {
                    let k = f32::from(n);
                    m.sweep(
                        p.gold,
                        0.46,
                        &[
                            (pin, 0.51),
                            (tip - vec3(0., 2.3 * k, 0.), 1.23),
                            (tip + vec3((1.5 + k) * s, 4. - k * 3.1, -1.6), 0.11),
                        ],
                    );
                }
            }
            People::Dwarf => {
                let corner = pin + Vec3::X * s * 5.9;
                m.cord(p.gold, 0.85, corner, pin + Vec3::Y * 5.9);
                m.cord(p.gold, 0.85, corner, pin - Vec3::Y * 5.9);
            }
            People::Human | People::Catfolk => {
                m.cord(p.gold, 0.64, pin, tip);
                m.cord(p.gold, 0.64, pin, pin + vec3(5. * s, -4., 0.4));
            }
        }
    }
}
