//! A fitted cap, directional locks and ten paired hairstyles. The ends of the long
//! styles turn out past the collar so they remain readable from the map camera.

#![allow(
    clippy::many_single_char_names,
    reason = "the avatar's geometry and colour math names its terms as its formulas do"
)]

mod cuts;
mod flow;
mod lengths;
mod spring;
#[cfg(test)]
mod tests;

pub(super) use spring::{Dynamics, Locks};

use baylee_world_protocol::{Gender, Headdress, Item, NpcRole, NpcSpecies};
use bevy::prelude::*;

use super::palette::Palette;
use super::sculpt::Sculpt;
use super::{Avatar, Joint, SIDES};

/// The scalp and the two moving sections must disappear together under a hood.
#[derive(Clone, Copy)]
enum Fit {
    Open,
    Hat,
}

fn fit(avatar: Avatar) -> Option<Fit> {
    use NpcSpecies::{Angel, Base, Demon, Dryad, Satyr};
    match (avatar.costume.species, avatar.costume.head) {
        (Base | Angel | Demon | Dryad | Satyr, Headdress::Bare | Headdress::Circlet) => {
            Some(Fit::Open)
        }
        (Satyr, Headdress::Auto) if avatar.worn.head.and_then(Item::model) != Some(Item::Hood) => {
            Some(Fit::Open)
        }
        (Angel | Demon | Dryad, Headdress::Auto) if avatar.worn.head.is_none() => Some(Fit::Open),
        (Base, Headdress::Auto) => match avatar.worn.head {
            Some(item) if item.model() == Some(Item::Hood) => None,
            Some(_) => Some(Fit::Open),
            None => match avatar.role {
                Some(NpcRole::Enemy) => None,
                Some(NpcRole::Merchant | NpcRole::Warden | NpcRole::Villager) => Some(Fit::Hat),
                _ => Some(Fit::Open),
            },
        },
        _ => None,
    }
}

pub(super) fn dress(m: &mut Sculpt, p: &Palette, avatar: Avatar) {
    let Some(cut) = fit(avatar) else { return };
    let hat = matches!(cut, Fit::Hat);
    let style = avatar.appearance.style;
    let hair = p.hair;
    let cropped = style == 5 || (style == 4 && p.gender != Gender::Feminine);
    let fit = if hat {
        0.925
    } else if cropped {
        0.97
    } else {
        1.0
    };
    let crown = vec3(0., 27.1 * fit, -3.);
    m.painted_rings(40, 6, Vec3::ZERO, crown, hair.tone(0.82), |i, a| {
        let line = 12. * a.cos() - 3. + 2.4 * (a * 3.).cos();
        let (y, width) = [
            (line, 0.96),
            (line + 3.7, 1.),
            (15.8, 0.91),
            (21.5, 0.72),
            (24.5, 0.53),
            (26.5, 0.28),
        ][i];
        let comb = (15. * a + y * 0.18).cos() + 0.45 * (9. * a).sin();
        let width = width * (1. + 0.029 * comb);
        let colour = if cropped {
            hair.mix(p.skin, 0.24).tone(0.73 + 0.11 * comb)
        } else {
            hair.tone(0.7 + 0.21 * comb + 0.18 * (6. * a).cos())
        };
        (
            vec3(a.sin() * width * 24.7, y, a.cos() * width * 24.7 - 2.) * fit,
            colour,
        )
    });

    if !hat && !cropped && style != 8 {
        flow::crown(m, p, style);
    }

    if hat && style != 3 {
        return;
    }
    match style {
        1 => fringe(m, p),
        2 => knot(m, p),
        3 => braid(m, p),
        4 => cuts::crop(m, p),
        5 => cuts::crest(m, p),
        6 => cuts::curls(m, p),
        7 => lengths::tie(m, p),
        8 => lengths::part(m, p),
        9 => cuts::woven(m, p),
        _ => sweep(m, p),
    }
}

pub(super) fn append(parts: &mut Vec<(Joint, Sculpt)>, p: &Palette, avatar: Avatar) {
    let Some(cut) = fit(avatar) else { return };
    let scale = if matches!(cut, Fit::Hat) { 0.925 } else { 1. };
    for (index, s) in SIDES.into_iter().enumerate() {
        let mut locks = Sculpt::default();
        match avatar.appearance.style {
            1 => bob(&mut locks, p, s),
            3 => plait(&mut locks, p, s),
            4 | 5 => cuts::side(&mut locks, p, s, avatar.appearance.style),
            6 => cuts::ringlet(&mut locks, p, s),
            7 if matches!(cut, Fit::Open) => lengths::tail(&mut locks, p, s),
            8 => lengths::waves(&mut locks, p, s),
            9 => lengths::tendril(&mut locks, p, s),
            _ => {
                let long = p.gender == Gender::Feminine
                    && !matches!(cut, Fit::Hat)
                    && avatar.appearance.style == 0;
                let end = if long {
                    -25. + s * 3.
                } else if p.gender == Gender::Feminine {
                    -12.
                } else {
                    -5.
                };
                locks.lock(
                    p.hair.tone(0.94),
                    0.88,
                    &[
                        (vec3(s * 14., 18., 5.) * scale, 5.),
                        (vec3(s * 20., 12., 6.) * scale, 6.5 * scale),
                        (vec3(s * 21.6, 4., 7.4), 4.),
                        (vec3(s * 22., end * 0.55, 10.5), 3.),
                        (vec3(s * 19., end, 13.), 0.28),
                    ],
                );
                flow::temple(&mut locks, p, s, end);
                if long {
                    // Offset the tips so the locks fan behind the ear and
                    // fall outside the collar instead of ending in a shelf.
                    for i in 0..4_u8 {
                        let k = f32::from(i);
                        locks.lock(
                            p.hair.tone(0.79 + k * 0.085),
                            0.92,
                            &[
                                (vec3(s * 14., 16., -11. + 3. * k), 4.),
                                (vec3(s * 20., 6., -16. + 5. * k), 6.),
                                (vec3(s * 21., -9., -18. + 5.7 * k), 5.5),
                                (vec3(s * (23. + k), -20., -22. + 6.2 * k), 4.4),
                                (vec3(s * 24., -31. + k * 1.6, -25. + 6.5 * k), 2.7),
                                (vec3(s * (19. + k), -37. + k * 2. + s, -26. + 6. * k), 0.22),
                            ],
                        );
                    }
                }
            }
        }
        parts.push((Joint::Locks(index), locks));
    }
}

fn sweep(m: &mut Sculpt, p: &Palette) {
    let hair = p.hair;
    for (dx, dy, shade) in [(0., 0., 0.84), (-4., -1.7, 1.), (-4.2, 4., 1.16)] {
        let at = |x: f32, y: f32, z| vec3(x + dx, y + dy, z);
        m.lock(
            hair.tone(shade),
            0.78,
            &[
                (at(9., 17., 5.), 3.),
                (at(4., 20., 11.), 7.5),
                (at(-3., 18., 16.), 6.6),
                (at(-11., 13., 17.), 4.2),
                (at(-15.3, 5., 14.5), 0.33),
            ],
        );
    }
    m.lock(
        hair,
        0.79,
        &[
            (vec3(3., 20., 9.), 4.),
            (vec3(13., 17., 12.), 6.3),
            (vec3(19., 13., 12.), 4.4),
            (vec3(24., 11., 9.), 0.38),
        ],
    );
    for (z, shade) in [(-15., 0.76), (-6., 0.92), (2., 1.2)] {
        m.lock(
            hair.tone(shade),
            1.,
            &[
                (vec3(-12., 19., z), 4.7),
                (vec3(-4., 25., z), 5.7),
                (vec3(6., 27., z - 2.), 3.8),
                (vec3(13., 30., z - 7.), 0.18),
            ],
        );
    }
}

fn bob(m: &mut Sculpt, p: &Palette, dir: f32) {
    let hair = p.hair;
    for i in 0..5_u8 {
        let angle = dir * (f32::from(i) + 0.5) * 0.4;
        let (s, c) = angle.sin_cos();
        let side = f32::from(i);
        let end = if p.gender == Gender::Feminine {
            -30.
        } else {
            -23.
        };
        let shade = if i % 2 == 0 { 0.91 } else { 1.05 };
        m.lock(
            hair.tone(shade),
            1.,
            &[
                (vec3(14. * s, 18., -14. * c), 5.),
                (vec3(18.5 * s, 10., -18.5 * c), 8.),
                (vec3(21.3 * s, -3., -21.3 * c), 7.5),
                (vec3(21. * s, end * 0.68 + side, -22. * c), 6.),
                (vec3(26. * s, end + side, -26. * c), 0.31),
            ],
        );
        flow::curl(m, p, angle, end + side);
    }
}

fn fringe(m: &mut Sculpt, p: &Palette) {
    let feminine = p.gender == Gender::Feminine;
    for i in -2_i8..=2 {
        let f = f32::from(i);
        let x = f * 7.8;
        let front = 20.6 - 1.8 * f * f;
        m.lock(
            p.hair.tone(1. - 0.06 * f),
            0.66,
            &[
                (vec3(x * 0.35, 24., 6.), 3.7),
                (vec3(x * 0.85, 18.7, front - 4.6), 6.7),
                (vec3(x, 14., front), 4.7),
                (
                    if feminine {
                        vec3(x + 3., 9. - f.abs(), front)
                    } else {
                        vec3(x - 1., 10.8 + 0.55 * f, front)
                    },
                    0.68,
                ),
            ],
        );
    }
    if !feminine {
        return;
    }
    for y in [0., 3.8] {
        m.oval(
            p.gold,
            vec3(18.3, y + 10., 15.6),
            vec3(4., 0.8, 0.8),
            Quat::from_rotation_z(-0.45),
        );
    }
}

fn knot(m: &mut Sculpt, p: &Palette) {
    let bun = p.gender == Gender::Feminine;
    let center = if bun {
        vec3(0., 24., -10.)
    } else {
        vec3(0., 20., -19.)
    };
    m.bead(p.cloth, center, vec3(11.9, 6., 11.9));
    m.bead(p.gold, center + Vec3::Y * 2.5, vec3(12.1, 2.3, 12.1));
    for (offset, turn, shade) in [(-5., -0.5, 0.72), (4., 0.62, 1.1), (0., -0.84, 0.96)] {
        m.oval(
            p.hair.tone(shade),
            center + vec3(offset, 10., 0.),
            if bun {
                vec3(11., 10., 11.)
            } else {
                vec3(6., 8., 10.)
            },
            Quat::from_rotation_z(turn),
        );
    }
    for s in SIDES {
        if bun {
            m.cord(
                p.gold,
                0.75,
                center + vec3(0., 8., 0.),
                center + vec3(s * 17., 14., 2.),
            );
            m.bead(p.jewel, center + vec3(s * 17., 14., 2.), Vec3::splat(1.48));
        }
        m.lock(
            p.hair.tone(1.14),
            0.76,
            &[
                (vec3(s * 2., 20., 12.), 4.7),
                (vec3(s * 10., 17., 14.), 5.1),
                (vec3(s * 15., 13., 13.), 4.),
                (vec3(s * 17., 6., 14.), 0.54),
            ],
        );
    }
}

fn braid(m: &mut Sculpt, p: &Palette) {
    let long = p.gender == Gender::Feminine;
    for s in SIDES {
        // Continue the part over the temple into each hanging braid. The
        // narrow gold clasps sit above the ear, clear of the blinking lids.
        m.sweep(
            p.hair.tone(0.86),
            0.9,
            &[
                (vec3(s * 14., 14., 13.), 3.8),
                (vec3(s * 20., 12., 8.), 4.7),
                (vec3(s * 23., 10., -4.), 4.5),
                (vec3(s * 21.5, 5., -13.), 4.),
            ],
        );
        if long {
            m.bead(p.gold, vec3(s * 20., 12., 13.), Vec3::splat(1.5));
        }
        m.lock(
            p.hair.tone(1.1),
            0.65,
            &[
                (vec3(0., 23., 6.), 3.9),
                (vec3(s * 4., if long { 17. } else { 21. }, 16.), 6.),
                (vec3(s * 13., if long { 14. } else { 17. }, 16.), 4.9),
                (vec3(s * 20., 10., 12.), 0.33),
            ],
        );
    }
}

fn plait(m: &mut Sculpt, p: &Palette, s: f32) {
    let long = p.gender == Gender::Feminine;
    let length = if long { 48. } else { 34. };
    let radius = if long { 2.8 } else { 3.6 };
    for i in 0..3_u8 {
        let phase = f32::from(i) * std::f32::consts::TAU / 3.;
        let path: [_; 17] = std::array::from_fn(|j| {
            let drop = j as f32 / 16.;
            let (x, z) = (phase + drop * if long { 19. } else { 14. }).sin_cos();
            let at = vec3(
                (21.5 + drop * 2. + x * radius) * s,
                5. - drop * length,
                -13. - drop * 2. + 2.4 * x * z,
            );
            (at, 3.47 - 1.94 * drop)
        });
        m.lock(p.hair.tone(1. + 0.2 * phase.sin()), 1., &path);
    }
    let end = vec3(23.45 * s, 5. - length, -15.1);
    m.bead(if long { p.gold } else { p.steel }, end, vec3(4., 2.2, 3.));
    m.lock(
        p.hair,
        0.87,
        &[
            (end, 1.93),
            (end + vec3(0.55 * s, -4., -1.), 3.4),
            (end + vec3(4.55 * s, -10., -3.), 0.3),
        ],
    );
}
