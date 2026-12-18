//! A second skyline beyond the inhabited square. Group by small sectors so
//! the normal camera frustum can discard the other sides of the valley.

use baylee_world_protocol::Zone;
use bevy::{light::NotShadowCaster, prelude::*};

use super::{Painter, Patch, ground};
use crate::scene::{Scatter, garden, geometry::rgb, radial};

pub(super) fn paint(draw: &mut Painter, zone: Zone, expanded: bool) {
    let mut rng = Scatter(0x641a_f18d);
    let reach = if expanded { 5 } else { 3 };
    for outward in [Vec3::NEG_Z, Vec3::NEG_X, Vec3::X, Vec3::Z] {
        let along = outward.cross(Vec3::Y);
        // Keep the near rim well below the camera ray at the last
        // walkable metre, and pull the back rim up to the verge.
        let foreground = outward == Vec3::Z || outward == Vec3::X;
        let start = if !expanded {
            35.
        } else if foreground {
            59.
        } else {
            53.5
        };
        for section in -reach..reach {
            let centre = along * (section as f32 * 20. + 10.);
            let mut art = Patch::default();
            if zone == Zone::Dungeon {
                if centre.xz().abs().max_element() > 30. {
                    continue;
                }
                colonnade(&mut art, centre, outward, along, &mut rng);
            } else {
                let mut planted = false;
                let mut fringe = None;
                for row in 0..6 {
                    for i in 0..6 {
                        let depth = start + row as f32 * 4.7 + rng.range(-1.3, 1.3);
                        let side = i as f32 * 3.32 - 8.3 + rng.range(-1.3, 1.3);
                        let p = centre + outward * depth + along * side;
                        if p.dot(along).abs() > depth
                            || (zone == Zone::Town && (p.z + 11.).abs() < 3.)
                            || (zone == Zone::Harbor && p.z > ground::QUAY - 2.)
                        {
                            continue;
                        }
                        let base = p + Vec3::Y * ground::relief(p.xz(), zone, expanded);
                        let mut size = rng.range(3.9, 7.7) + row as f32 * 0.78;
                        if expanded && foreground && row < 3 {
                            size *= 0.65;
                        }
                        if row < 2 && matches!(zone, Zone::Forest | Zone::Frost) && expanded {
                            branches(
                                fringe.get_or_insert_with(garden::Planting::default),
                                base,
                                size,
                                zone == Zone::Frost,
                                &mut rng,
                            );
                            continue;
                        }
                        if matches!(zone, Zone::Capital | Zone::Harbor) {
                            if row % 2 != 0 || i % 2 != 0 {
                                continue;
                            }
                            if (section + i + row) % 5 == 0 {
                                watchtower(&mut art, base, size * 1.52);
                            } else {
                                tenement(&mut art, base, size, &mut rng);
                            }
                        } else if matches!(
                            zone,
                            Zone::Frost | Zone::Gorge | Zone::Bloom | Zone::Summit
                        ) {
                            if row % 2 != 0 && i % 2 != 0 {
                                continue;
                            }
                            highlands(&mut art, zone, base, size, row, &mut rng);
                        } else if zone == Zone::Ridge {
                            ridge(&mut art, base, size, &mut rng);
                        } else if (zone == Zone::Town
                            || (zone == Zone::Meadow && outward == Vec3::X))
                            && row == 2
                            && i == 2
                            && section % 2 == 0
                        {
                            watchtower(&mut art, base, size);
                        } else {
                            fir(&mut art, base, size, false, &mut rng);
                        }
                        planted = true;
                    }
                }
                if let Some(trees) = fringe {
                    garden::bed(draw, trees, Vec3::ZERO);
                }
                if !planted {
                    continue;
                }
            }
            if zone == Zone::Gorge {
                draw.inlay(art, Vec3::ZERO);
            } else {
                let sector = draw.detail(art, Vec3::ZERO);
                draw.commands.entity(sector).insert(NotShadowCaster);
            }
        }
    }
}

fn ridge(art: &mut Patch, base: Vec3, size: f32, rng: &mut Scatter) {
    let tip = base + Vec3::new(rng.range(-2., 2.), size * 1.2, rng.range(-1., 1.));
    art.stem(
        base - Vec3::Y * 3.,
        tip,
        3.8,
        0.42,
        6,
        rng.pick(&[0x5e_42_42, 0x33_2b_39, 0x86_4d_43]),
    );
}

// Keep the masked needle texture at the visible rim. Shorter trees still
// have a tapered crown, with the bole ending well below the topmost spray.
fn branches(plants: &mut garden::Planting, base: Vec3, h: f32, snow: bool, rng: &mut Scatter) {
    let dye = |hex| Vec4::from_array(rgb(hex)).truncate();
    let bark = dye(0x49_36_2b);
    plants.stem(
        base - Vec3::Y,
        base + Vec3::Y * h * 0.78,
        h * 0.037,
        bark,
        [0., 0.04],
    );
    let shade = dye(0x11_2a_2d);
    let body = dye(if snow { 0x3c_63_69 } else { 0x25_4c_3c });
    let tip = dye(if snow {
        0xda_ee_ff
    } else {
        rng.pick(&[0x57_82_64u32, 0x68_8a_51, 0x47_7c_6c])
    });
    for level in 0..8 {
        let t = level as f32 / 7.;
        let joint = base + Vec3::Y * h * (0.32 + t * 0.61);
        for i in 0..7 {
            let v = radial(i * 8 + level * 3, 56);
            let length = (0.275 - 0.22 * t) * rng.range(0.74, 1.19);
            let span = (v * length + Vec3::Y * (t * 0.18 - rng.range(0.09, 0.15))) * h;
            let tint = tip * rng.range(0.65, 1.24);
            plants.leaf(
                garden::Print::Pine,
                joint,
                span,
                h * (0.133 - 0.09 * t),
                [shade, body.lerp(tint, if snow { 0.64 } else { 0.21 }), tint],
                [t * 0.05, 0.1],
            );
        }
    }
}

// Each bed follows the same fluted profile. Erosion recesses the soft
// strata and leaves a fractured lip under the brighter sandstone cap.
fn sandstone(art: &mut Patch, base: Vec3, h: f32, rng: &mut Scatter) {
    // At most 4.2 m between the nearest foothill and the walkable edge.
    let width = rng.range(1.75, 2.42);
    let lean = Vec3::new(rng.range(-0.74, 0.74), 0., rng.range(-0.69, 0.69));
    let ribs: [_; 11] = std::array::from_fn(|i| {
        radial(i as u32, 11) * rng.range(0.76, 1.16) * width + Vec3::Y * rng.range(-0.3, 0.32)
    });
    let mut lower = ribs.map(|v| base + v * 1.35 - Vec3::Y * 2.7);
    let mut shadow = rgb(0x58_2e_24);
    for (rise, scale, dye) in [
        (0.17, 1.13, 0x9c_51_34),
        (0.37, 0.91, 0x95_47_32u32),
        (0.43, 1.01, 0xbe_6f_42),
        (0.48, 0.99, 0xe2_91_57),
        (0.72, 0.73, 0x8a_42_2c),
        (0.79, 0.85, 0xb8_60_3c),
        (0.9, 0.8, 0xcc_75_43),
        (1., 0.57, 0xea_a5_6b),
    ] {
        let centre = base + (Vec3::Y * h + lean) * rise;
        let upper = ribs.map(|v| centre + v * scale * rng.range(0.94, 1.06));
        let light = rgb(dye);
        for i in 0..11 {
            let j = (i + 1) % 11;
            art.tri_coloured(lower[i], lower[j], upper[j], [shadow, shadow, light]);
            art.tri_coloured(lower[i], upper[j], upper[i], [shadow, light, light]);
        }
        lower = upper;
        shadow = light;
    }
    let crown = base + lean + Vec3::Y * (h + 0.12);
    for i in 0..11 {
        art.tri(lower[i], lower[(i + 1) % 11], crown, 0xe4_a3_6c);
        let scale = rng.range(0.21, 0.65);
        if i % 2 == 0 {
            continue;
        }
        let at = base + ribs[i] * Vec3::new(1.23, 0., 1.23);
        art.bud(
            at,
            Vec3::new(1.1, 0.89, 0.83) * scale,
            rng.pick(&[0x99_4a_33, 0xbe_69_45, 0xcc_85_57]),
        );
    }
}

/// Low-poly silhouettes have a buried foot where the coarsest grid crosses
/// the sampled hillside. No alpha layers or additional materials at range.
fn highlands(art: &mut Patch, zone: Zone, base: Vec3, h: f32, row: i32, rng: &mut Scatter) {
    let foot = base - Vec3::Y * 3.;
    let top = base + Vec3::Y * h;
    match zone {
        Zone::Frost if row < 3 => fir(art, base, h, true, rng),
        Zone::Frost => {
            let peak = top + Vec3::new(rng.range(-3., 3.), h * 0.46, -1.3);
            let shelf = base.lerp(peak, rng.range(0.54, 0.79));
            art.stem(
                foot,
                shelf,
                4.1,
                1.8,
                6,
                rng.pick(&[0x41_55_6f, 0x6a_82_97, 0x4c_6c_87]),
            );
            art.stem(shelf, peak, 1.88, 0.14, 6, 0xd1_e7_f1);
        }
        Zone::Gorge if row < 2 => sandstone(art, base, h, rng),
        Zone::Gorge => {
            let width = rng.range(1.71, 3.61);
            let ledge = top - Vec3::Y * rng.range(0.53, 1.74);
            art.stem(
                foot,
                ledge,
                width * 1.41,
                width,
                6,
                rng.pick(&[0x7d_3e_2c, 0x92_48_37, 0xaf_55_3d]),
            );
            art.stem(
                ledge,
                top,
                width * 1.09,
                width * 0.94,
                6,
                rng.pick(&[0xdf_92_5c, 0xcc_75_43]),
            );
        }
        Zone::Bloom => {
            let leaf = rng.pick(&[0x93_56_99, 0x56_4b_7d, 0x82_57_98, 0xb7_76_ab]);
            art.stem(foot, top, 0.61, 0.27, 4, 0x2d_22_43);
            art.bud(
                top - Vec3::Y * 0.14 * h,
                Vec3::new(0.44, 0.28, 0.4) * h,
                leaf,
            );
            art.bud(
                top + Vec3::X * 0.12 * h,
                Vec3::new(0.28, 0.21, 0.28) * h,
                0xcf_87_b6,
            );
        }
        Zone::Summit if row > 1 && rng.unit() < 0.19 => {
            let ledge = top + Vec3::Y * 2.4;
            art.stem(foot, ledge, 2.35, 1.6, 6, 0x32_37_4d);
            art.column(ledge, 0.48, 1.94, 6, 0x4e_78_7f);
            for i in [0, 2, 3, 5] {
                let spire = ledge + radial(i, 6) * 1.47;
                let tip = spire + Vec3::Y * rng.range(0.93, 3.86);
                art.stem(spire, tip, 0.5, 0.11, 4, 0x65_8d_99);
            }
        }
        Zone::Summit => {
            let spire = top + Vec3::new(rng.range(-3., 0.), 0., 1.);
            art.stem(
                foot,
                spire,
                3.41,
                0.61,
                5,
                rng.pick(&[0x32_37_4d, 0x2c_38_4b, 0x4c_5c_68]),
            );
        }
        _ => unreachable!(),
    }
}

fn tenement(art: &mut Patch, base: Vec3, height: f32, rng: &mut Scatter) {
    let eaves = base + Vec3::Y * height;
    let wall = rng.pick(&[0xab_7a_55, 0xd4_b6_85, 0xb7_94_76, 0xb3_84_6b]);
    let tile = rng.pick(&[0x20_59_62, 0x3e_61_62, 0x2a_40_52, 0xa5_57_42]);
    art.block(
        base + Vec3::Y * (height * 0.5 - 2.),
        Vec3::new(5.3, height + 4., 6.1),
        wall,
    );
    art.block(eaves, Vec3::new(5.66, 0.34, 6.45), 0x6a_45_38);
    for i in 0..4 {
        let edge = |j: u32| radial(j * 2 + 1, 8) * Vec3::new(4.12, 0., 4.69);
        let a = edge(i);
        let b = edge(i + 1);
        let hip = eaves + Vec3::Y * 2.7;
        art.quad(eaves + a, eaves + b, hip + b * 0.24, hip + a * 0.24, tile);
        let axis = (a + b).normalize();
        for step in [-1, 0, 1] {
            let centre = eaves + (a + b) * 0.46 + axis.cross(Vec3::Y) * (step as f32) * 1.24
                - Vec3::Y * 1.31;
            art.block(centre, Vec3::new(0.7, 1.35, 0.7), 0x42_38_37);
        }
    }
    art.block(
        eaves + Vec3::Y * 2.7,
        Vec3::new(1.46, 0.16, 1.67),
        0xd5_9a_52,
    );
}

// Each distant fir uses three overlapping irregular whorls. Tint the tips
// and the shaded undersides independently without adding more materials.
fn fir(art: &mut Patch, base: Vec3, height: f32, frosted: bool, rng: &mut Scatter) {
    let dark = rgb(if frosted { 0x1a_35_4a } else { 0x13_28_2e });
    let light = rgb(if frosted {
        rng.pick(&[0xab_d2_e6, 0xca_e3_e7, 0xa2_bd_c7])
    } else {
        rng.pick(&[0x43_72_61, 0x64_7a_52, 0x3e_65_60, 0x32_59_52])
    });
    let up = Vec3::Y * height;
    art.block(
        base + up * 0.2 - Vec3::Y * 0.85,
        Vec3::new(0.28, height * 0.7 + 1.7, 0.28),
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
