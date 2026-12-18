//! Skirts attach to the hip pivot and shorten as the leg advances. A
//! separate cloth pivot carries capes, their linings and the pelt fringe.

use super::{Back, Build, Coat, Paint, Palette, SIDES, Sculpt};
use baylee_world_protocol::{Gender, Legwear, NpcCostume};
use bevy::prelude::*;

// This pivot sits 7 cm above the hip. Start the skirt under the lower
// edge of the belt (5 cm) so its flare never consumes the buckle.
const WAIST: f32 = -2.;

/// Joint-space distance from hips to ankles. The same cut clears the
/// ground even on a short goblin or a broad dwarf.
fn drop(build: Build) -> f32 {
    200. * build.bone / build.torso.y
}

fn cut(p: &Palette, coat: Coat, build: Build) -> (f32, f32, Paint) {
    let ankle = drop(build);
    match coat {
        Coat::Pilgrim => (ankle * 0.83, 30., p.cloth.tone(0.82)),
        Coat::Oracle => (ankle * 0.92, 33., p.cloth),
        Coat::Astral => (ankle * 0.95, 34., p.hem.mix(p.cloth, 0.5)),
        Coat::Linen => (23., 25., p.ivory),
        Coat::Brigand => (16., 24., p.leather),
        Coat::Ranger => (32., 26., p.cloth.tone(0.62)),
        Coat::Falconer => (27., 27., p.leather.mix(p.cloth, 0.4)),
        Coat::Hide => (25., 27., p.leather.tone(1.7)),
        Coat::Mail => (34., 26., p.steel),
        Coat::Scale => (24., 26., p.steel.mix(p.cloth, 0.41)),
        Coat::Sentinel => (18., 26., p.steel),
        Coat::Cathedral => (ankle * 0.69, 30., p.cloth),
        Coat::Auto => unreachable!("automatic coats use the profession's hem"),
    }
}

pub(super) fn hem(p: &Palette, costume: NpcCostume, build: Build) -> Sculpt {
    let mut m = Sculpt::default();
    let coat = costume.coat;
    let (length, width, fabric) = cut(p, coat, build);
    // Let articulated plates show below a short overskirt. Keep the
    // embroidered centre panels long and narrow between the plates.
    let split = costume.legs == Legwear::Tassets
        && matches!(coat, Coat::Cathedral | Coat::Ranger | Coat::Mail);
    let (skirt, width) = if split { (17., 25.) } else { (length, width) };
    let flared = p.gender == Gender::Feminine && !split;
    let fullness = match costume.legs {
        Legwear::Breeches | Legwear::Tassets if !split => 3.6,
        _ if skirt > 42. => 1.8,
        _ => 0.,
    };
    let floor = |t: f32, a: f32, extra: f32| {
        let (side, front) = a.sin_cos();
        let crease = (a * 10. + t * 0.64).cos();
        let ripple = (0.32 + t * 1.56) * crease;
        let spread = t.powf(0.62);
        let ease = fullness * (t * 3.1).min(1.);
        let bell = if flared { 3.6 * t * t } else { 0. };
        let lateral = 17.1 + (width - 17.1) * spread + ripple + 0.6 * ease + bell;
        let depth = 11.6 + (width - 15.2) * spread + ripple + ease;
        let vent = if flared {
            front.max(0.).powi(4) * skirt * 0.33 + 1.4 * (a * 6.).cos()
        } else {
            front.max(0.).powi(24) * (skirt * 0.29)
        };
        let edge = (a * 5.).sin() * 1.38 + a.sin() * 1.36;
        let height = WAIST - (skirt + WAIST - vent + edge) * t;
        vec3(
            (lateral + extra) * side,
            height,
            (depth + extra) * front + t,
        )
    };
    let brocade = matches!(coat, Coat::Astral | Coat::Oracle | Coat::Cathedral);
    let trim = if brocade {
        p.gold
    } else {
        p.leather.tone(1.71)
    };
    let rows = [
        (1., p.ink),
        (0.985, trim),
        (0.966, trim),
        (0.95, p.hem),
        (0.87, p.hem),
        (0.86, trim),
        (0.844, fabric),
        (0.67, fabric),
        (0.44, fabric),
        (0.21, fabric),
        (0., p.hem),
    ];
    m.painted_rings(
        40,
        rows.len(),
        Vec3::NEG_Y * (skirt * 0.87),
        Vec3::Y * WAIST,
        p.ink,
        |i, a| {
            let (t, dye) = rows[i];
            let light = 0.87 + 0.48 * (a * 10. + t * 0.64).cos();
            (floor(t, a, 0.), dye.tone(light))
        },
    );
    if brocade || matches!(coat, Coat::Mail | Coat::Ranger) {
        braids(&mut m, p, coat, split, length, &floor);
    }
    m
}

/// The braided strips down a brocade, mail or ranger hem, laid on its
/// `floor` a little proud of the cloth.
fn braids(
    m: &mut Sculpt,
    p: &Palette,
    coat: Coat,
    split: bool,
    length: f32,
    floor: &impl Fn(f32, f32, f32) -> Vec3,
) {
    let braid = if coat == Coat::Oracle {
        p.ivory
    } else {
        p.cloth
    };
    for side in SIDES {
        for strip in 0..5_u8 {
            let color = match strip {
                0 | 4 => p.gold,
                _ => braid,
            };
            m.panel(12, color, |t| {
                let progress = 0.96 - 0.94 * t;
                let mut pair = [strip, strip + 1].map(|index| {
                    let relative = [0., 0.083, 0.34, 0.66, 0.917, 1.][usize::from(index)];
                    let angle = if split {
                        0.016 + relative * 0.212
                    } else {
                        0.028 + progress * 0.205 + relative * 0.37
                    };
                    let mut pt = floor(progress, side * angle, 1.65);
                    if split {
                        pt.y = WAIST - (length + WAIST) * progress;
                        pt.z += 3.2 * progress;
                    }
                    pt.y -= 4.7 * progress * (1. - (relative * 2. - 1.).abs());
                    pt
                });
                if side > 0. {
                    pair.reverse();
                }
                pair
            });
        }
    }
}

pub(super) fn back(p: &Palette, style: Back, build: Build) -> Sculpt {
    let mut m = Sculpt::default();
    let (length, bottom, field) = match style {
        Back::Pelt => (58., 26., p.leather.mix(p.ivory, 0.29)),
        Back::Cape => (drop(build) + 26., 33., p.cloth),
        Back::Pennant => (drop(build) + 34., 15., p.cloth),
        Back::Auto | Back::Bare => unreachable!("no custom drape"),
    };
    let point = |t: f32, lateral: f32, layer: f32| {
        let fall = if p.gender == Gender::Feminine {
            t * t
        } else {
            t.sqrt()
        };
        let width = 17.5 + (bottom - 17.5) * fall;
        let fold = (lateral * 12. + t * 0.79).cos();
        let edge = match style {
            Back::Pennant => 25. * (1. - lateral.abs()),
            Back::Pelt => (lateral * 13.).cos() * 4. + 6. * lateral.abs(),
            _ => 8. * lateral.powi(2) - 5. * fold,
        };
        let z = -4.7 - 17. * t + lateral.powi(2) * 7. + fold * (1.39 + t);
        vec3(width * lateral, -t * (length - edge), z + layer)
    };
    let bands = [
        (0., 0.08, p.hem),
        (0.08, 0.13, p.gold),
        (0.13, 0.30, field),
        (0.30, 0.53, field),
        (0.53, 0.76, field),
        (0.76, 0.85, field),
        (0.85, 0.87, p.gold),
        (0.87, 0.965, p.hem),
        (0.965, 1., p.gold),
    ];
    for (from, to, dye) in bands {
        for side in SIDES {
            m.painted_panel(32, |f| {
                let across = side * (1. - 2. * f);
                [from, to].map(|t| {
                    let color = if side > 0. {
                        p.hem
                    } else if style == Back::Pelt {
                        field
                    } else {
                        dye
                    };
                    let shadow = 0.82 - 0.38 * (12. * across + t * 0.79).cos();
                    (point(t, across, side * 0.58), color.tone(shadow))
                })
            });
            m.panel(1, dye, |f| {
                let t = from + (to - from) * f;
                [point(t, side, side * 0.58), point(t, side, -side * 0.58)]
            });
        }
    }
    for (t, side) in [(0., 0.58), (1., -0.58)] {
        m.panel(32, field, |f| {
            let x = f * 2. - 1.;
            [point(t, x, side), point(t, x, -side)]
        });
    }
    if style == Back::Pelt {
        for row in 0..4_u8 {
            for col in 0..11_u8 {
                let x = -0.927 + 0.181 * f32::from(col);
                let top = 0.217 * f32::from(row);
                let curl = (x * 19. + top * 7.).sin();
                m.sweep(
                    field.tone(0.84 + curl * 0.37),
                    0.6,
                    &[
                        (
                            point(top + 0.39 + 0.071 * curl, x + 0.08 * curl, -3.1),
                            0.23,
                        ),
                        (point(top + 0.17, x, -2.96), 3.64),
                        (point(top + 0.03, x, -0.63), 2.85),
                    ],
                );
            }
        }
    } else {
        for sign in SIDES {
            for width in [0.75, 0.86] {
                m.panel(12, p.gold, |t| {
                    let x = sign * width * (0.27 + t * 0.76);
                    [x + 0.026, x - 0.026].map(|a| point(0.12 + 0.74 * t, a, -1.02))
                });
            }
        }
        let seal = point(0.39, 0., -1.44);
        m.bead(p.gold, seal, vec3(5., 8., 1.27));
        m.bead(p.jewel, seal - Vec3::Z, vec3(3., 5., 1.12));
    }
    m
}
