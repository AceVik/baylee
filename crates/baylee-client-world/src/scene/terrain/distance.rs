//! A second skyline beyond the inhabited square. Group by small sectors so
//! the normal camera frustum can discard the other sides of the valley.

use baylee_world_protocol::Zone;
use bevy::{light::NotShadowCaster, prelude::*};

use super::{Painter, Patch, ground};
use crate::scene::{Scatter, geometry::rgb, radial};

pub(super) fn paint(draw: &mut Painter, zone: Zone) {
    let mut rng = Scatter(0x641a_f18d);
    for outward in [Vec3::NEG_Z, Vec3::NEG_X, Vec3::X, Vec3::Z] {
        let along = outward.cross(Vec3::Y);
        for section in -3..3 {
            let centre = along * (section as f32 * 20. + 10.);
            let mut art = Patch::default();
            if zone == Zone::Dungeon {
                if centre.xz().abs().max_element() > 30. {
                    continue;
                }
                colonnade(&mut art, centre, outward, along, &mut rng);
            } else {
                let mut planted = false;
                for row in 0..6 {
                    for i in 0..6 {
                        let depth = 35. + row as f32 * 4.7 + rng.range(-1.3, 1.3);
                        let side = i as f32 * 3.32 - 8.3 + rng.range(-1.3, 1.3);
                        let p = centre + outward * depth + along * side;
                        if p.dot(along).abs() > depth
                            || (zone == Zone::Town && (p.z + 11.).abs() < 3.)
                        {
                            continue;
                        }
                        let base = p + Vec3::Y * ground::relief(p.xz(), zone);
                        let size = rng.range(3.9, 7.7) + row as f32 * 0.78;
                        if zone == Zone::Town && row == 2 && i == 2 && section % 2 == 0 {
                            watchtower(&mut art, base, size);
                        } else {
                            fir(&mut art, base, size, &mut rng);
                        }
                        planted = true;
                    }
                }
                if !planted {
                    continue;
                }
            }
            let sector = draw.detail(art, Vec3::ZERO);
            draw.commands.entity(sector).insert(NotShadowCaster);
        }
    }
}

// Each distant fir uses three overlapping irregular whorls. Tint the tips
// and the shaded undersides independently without adding more materials.
fn fir(art: &mut Patch, base: Vec3, height: f32, rng: &mut Scatter) {
    let dark = rgb(0x13_28_2e);
    let light = rgb(rng.pick(&[0x43_72_61, 0x64_7a_52, 0x3e_65_60, 0x32_59_52]));
    let up = Vec3::Y * height;
    art.block(
        base + up * 0.22,
        Vec3::new(0.34, height * 0.8 + 3., 0.34),
        0x32_28_26,
    );
    for (rise, width, tip) in [(0.23, 0.29, 0.72), (0.44, 0.23, 0.86), (0.66, 0.16, 1.)] {
        let boughs: [Vec3; 7] = std::array::from_fn(|i| {
            base + up * (rise + rng.range(-0.06, 0.06))
                + radial(i as u32, 7) * (width * height * rng.range(0.82, 1.11))
        });
        for i in 0..7 {
            art.tri_coloured(
                boughs[i],
                boughs[(i + 1) % 7],
                base + up * tip,
                [dark, dark, light],
            );
        }
    }
}

fn watchtower(art: &mut Patch, base: Vec3, height: f32) {
    let crown = base + Vec3::Y * height;
    art.column(base - 3. * Vec3::Y, height + 3., 1.72, 8, 0x78_65_57);
    art.column(crown, 0.51, 2.09, 8, 0x45_33_31);
    art.column(crown + 0.5 * Vec3::Y, 1.35, 1.86, 8, 0xa2_8c_69);
    for side in 0..8 {
        let point = crown + radial(side, 8) * 1.87 + Vec3::Y * 1.18;
        art.column(point, 0.42, 0.22, 4, 0xf1_b8_63);
    }
    art.stem(
        crown + Vec3::Y * 1.84,
        crown + Vec3::Y * 6.,
        2.51,
        0.12,
        8,
        0x28_53_5d,
    );
    art.column(crown + Vec3::Y * 6., 0.91, 0.11, 6, 0xbf_8d_47);
}

fn colonnade(art: &mut Patch, centre: Vec3, outward: Vec3, along: Vec3, rng: &mut Scatter) {
    for depth in [32., 41., 50.] {
        let base = centre + outward * depth;
        for offset in [-7.5, -2.5, 2.5, 7.5] {
            let shaft = base + along * offset;
            if shaft.dot(along).abs() >= depth {
                continue;
            }
            let height = rng.range(6., 13.);
            let foot = shaft - Vec3::Y * 10.1;
            art.column(foot, height, 0.89, 8, 0x2d_3d_50);
            let capital = foot + Vec3::Y * height;
            art.column(capital, 0.42, 1.18, 8, 0x51_5b_6d);
            art.column(capital + Vec3::Y * 0.43, 0.13, 1.08, 8, 0x97_70_3c);
            art.stem(
                capital + Vec3::Y * 0.56,
                capital + Vec3::Y * 2.25,
                0.94,
                0.1,
                8,
                0x27_43_4d,
            );
        }
    }
}
