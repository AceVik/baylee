//! Folded shoulder cowl, metalwork and the cut of the surcoat. Seam
//! highlights and cast shadows are painted onto the same rows as the folds.

use baylee_world_protocol::{Gender, People};
use bevy::prelude::*;

use super::SIDES;
use super::palette::{Paint, Palette};
use super::sculpt::Sculpt;

pub(super) fn belt(m: &mut Sculpt, p: &Palette) {
    let rows = [
        (4.7, 19.8, 14.6, 0.36),
        (5.5, 20., 14.9, 1.96),
        (6.2, 19.9, 14.8, 0.62),
        (11.4, 18.8, 14.1, 1.22),
        (12.2, 18.8, 14.1, 2.2),
        (13., 17.9, 13.3, 0.36),
    ];
    m.painted_rings(
        20,
        rows.len(),
        Vec3::Y * 5.,
        Vec3::Y * 13.,
        p.leather,
        |i, angle| {
            let (height, width, depth, shade) = rows[i];
            let point = vec3(width * angle.sin(), height, depth * angle.cos());
            (point, p.leather.tone(shade))
        },
    );
    let buckle = vec3(0., 8.6, 15.4);
    let ornate = p.gender == Gender::Feminine;
    for side in SIDES {
        let edge = buckle + Vec3::X * side * 4.3;
        let rail = buckle + Vec3::Y * side * 3.25;
        if ornate {
            m.cord(p.gold, 0.76, edge, buckle + Vec3::Y * 3.82);
            m.cord(p.gold, 0.76, edge, buckle - Vec3::Y * 3.82);
        } else {
            m.cord(p.gold, 0.84, edge - Vec3::Y * 3.44, edge + Vec3::Y * 3.44);
            m.cord(p.gold, 0.84, rail - Vec3::X * 4.5, rail + Vec3::X * 4.5);
        }
        m.cord(
            p.leather.tone(1.75),
            1.15,
            vec3(side * 7., 4.5, 13.9),
            vec3(side * 7., 13., 13.),
        );
        for (x, z) in [(10., 12.25), (13., 10.74)] {
            m.bead(p.gold, vec3(x * side, 8.5, z), Vec3::splat(0.93));
        }
    }
    if ornate {
        m.bead(p.jewel, buckle, vec3(1.75, 2.19, 1.15));
    } else {
        m.cord(
            p.gold.tone(1.3),
            0.61,
            buckle - Vec3::X * 1.6,
            buckle + Vec3::X * 4.65,
        );
    }
}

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
        36,
        rows.len(),
        Vec3::NEG_Y * 3.,
        Vec3::Y * 49.,
        dye,
        |i, a| {
            let (y, width, depth) = rows[i];
            let (u, v) = a.sin_cos();
            let pleat = (a * 9. + (y * 0.21_f32).sin()).cos();
            let pull = (y * 0.52 + u.abs() * 3.).sin();
            let edge = 0.61 * pleat + 0.46 * pull;
            let shade = 0.86 + 0.27 * pleat + 0.26 * pull;
            (
                vec3(u * (width + edge), y + 0.3 * pull, v * (depth + edge)),
                dye.tone(shade),
            )
        },
    );
}

pub(super) fn skirt(m: &mut Sculpt, p: &Palette, dye: Paint) {
    if p.gender == Gender::Feminine {
        riding_skirt(m, p, dye);
        return;
    }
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
        44,
        rows.len(),
        Vec3::NEG_Y * 17.,
        Vec3::Y * 3.,
        dye,
        |i, a| {
            let (y, width, depth, colour) = rows[i];
            let (lateral, front) = a.sin_cos();
            let pleat = (10. * a + 0.2 * (y * 0.5_f32).cos()).cos();
            // Two slits leave a square tabard between the thighs.
            let split = (1. - (lateral.abs() - 0.41).abs() * 5.).max(0.) * 6.;
            let fall = (3. - y) / 20.;
            let hem = fall * (split - front.abs() * 3.6 + (a * 5.).sin() * 0.74);
            let edge = 1.43 * fall * pleat;
            (
                vec3(
                    lateral * (width + edge),
                    y + hem,
                    front * (depth + edge) + fall,
                ),
                colour.tone(0.87 + 0.48 * pleat),
            )
        },
    );
}

/// One continuous surface turns out over the underskirt at the piping.
/// The shorter front clears the knee, the back falls in a fan of pleats.
fn riding_skirt(m: &mut Sculpt, p: &Palette, dye: Paint) {
    let rows = [
        (1., 29., 22., p.ink),
        (0.969, 29., 22., p.gold),
        (0.934, 28.7, 21.7, p.hem),
        (0.79, 27., 20., p.hem),
        (0.78, 28.2, 21.5, p.gold),
        (0.74, 27.8, 21., dye),
        (0.51, 24.7, 18.3, dye),
        (0.24, 21.1, 15.6, dye),
        (0., 17., 12., p.hem),
    ];
    m.painted_rings(
        44,
        rows.len(),
        Vec3::NEG_Y * 21.,
        Vec3::Y * 2.,
        p.ink,
        |i, a| {
            let (t, width, depth, dye) = rows[i];
            let (side, front) = a.sin_cos();
            let ridge = (a * 11. + 0.51 * t).cos();
            let fold = t * (1.57 * ridge - 0.2 * (22. * a).cos());
            let length = 30. - front * 6. - 6. * front.max(0.).powi(8) + 1.7 * (a * 5.).cos();
            let point = vec3(
                (width + fold) * side,
                2. - length * t,
                (depth + fold) * front,
            );
            (point, dye.tone(0.84 + ridge * 0.39))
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
        (44., 23.6, 16.3, dye),
        (46., 21.6, 14.5, dye.tone(0.32)),
        (48., 20., 15.8, dye.tone(1.39)),
        (50., 16., 14., dye.tone(0.54)),
        (52., 14., 13.4, dye.tone(1.7)),
        (54., 11., 10.6, dye.tone(0.37)),
        (55., 10., 9., dye.tone(1.38)),
    ];
    m.painted_rings(40, rows.len(), Vec3::Y * 32., Vec3::Y * 55., dye, |i, a| {
        let (y, width, depth, colour) = rows[i];
        let (lateral, facing) = a.sin_cos();
        let front = facing.max(0.).powi(2);
        let drape = (i as f32 * 0.37).cos() * lateral * 1.7;
        let folds = (a * 6. + y * 0.29).cos();
        let sweep = if p.gender == Gender::Feminine {
            5.3 * front + 2.6 * lateral
        } else {
            3.8 * front
        };
        let line = y + drape - sweep + 1.4 * (3. * a).sin() + 0.38 * folds;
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
            People::Elf | People::Vampire | People::Riverfolk => {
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
            People::Dwarf | People::Stoneborn => {
                let corner = pin + Vec3::X * s * 5.9;
                m.cord(p.gold, 0.85, corner, pin + Vec3::Y * 5.9);
                m.cord(p.gold, 0.85, corner, pin - Vec3::Y * 5.9);
            }
            People::Human | People::Catfolk | People::Foxfolk => {
                m.cord(p.gold, 0.64, pin, tip);
                m.cord(p.gold, 0.64, pin, pin + vec3(5. * s, -4., 0.4));
            }
        }
    }
}
