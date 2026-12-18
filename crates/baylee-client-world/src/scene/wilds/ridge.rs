//! Glutkamm. A floor of radiant cracks beneath a broken basalt crust.
//! Irregular raised plates are baked into the local mesh once per visit.

mod mine;
pub(super) use mine::winding_house;

use super::{Painter, Patch, Scatter, motes, outcrop, radial, radiance, rgb};
use bevy::prelude::*;

fn basalt(art: &mut Patch, at: Vec3, span: Vec3, rng: &mut Scatter) {
    let rim = rng.pick(&[0x5d_42_47, 0x54_42_4b, 0x3e_36_3f, 0x40_3c_4e, 0x65_57_59]);
    let hot = rgb(0xb7_3a_17);
    let dark = rgb(0x24_1d_26);
    let top = at + Vec3::Y * span.y + radial(rng.0 % 29, 29) * rng.range(0.01, 0.26) * span.x;
    let offset = rng.0 % 17;
    let rim_points: [_; 6] =
        std::array::from_fn(|i| radial(i as u32 * 3 + offset, 18) * span.x * rng.range(0.83, 1.16));
    let point = |i: usize| rim_points[i % 6];
    for i in 0..6 {
        let left = point(i);
        let right = point(i + 1);
        let foot = at + left;
        let next = at + right;
        let bevel = Vec3::Y * (span.x * 0.16);
        let shoulder = top + left * 0.91 - bevel;
        let edge = top + right * 0.91 - bevel;
        let cap = top + left * 0.82 + Vec3::Y * left.z * 0.13;
        let lid = top + right * 0.82 + Vec3::Y * right.z * 0.13;
        let body = rgb(rng.pick(&[0x41_34_39, 0x46_34_38, 0x59_37_32u32]));
        art.tri_coloured(foot, next, shoulder, [hot, dark, body]);
        art.tri_coloured(shoulder, next, edge, [body, dark, body]);
        art.quad(edge, lid, cap, shoulder, 0x7d_5d_57);
        art.tri(top, cap, lid, rim);
    }
}

pub(super) fn crag(draw: &mut Painter, at: Vec3, radius: f32, rng: &mut Scatter) {
    let mut art = Patch::default();
    let height = rng.range(1.35, 2.44);
    let phase = rng.0 % 37;
    let uphill = radial(phase, 37);
    basalt(&mut art, uphill * 0.22, Vec3::new(0.54, height, 0.54), rng);
    let ore = rng.pick(&[0xe0_6f_2a, 0x68_b6_ab, 0xd3_52_20]);
    for j in 0..13 {
        let v = radial(j * 14 + phase, 37);
        let p = v * rng.range(0.41, 0.79);
        let slope = (0.51 + 0.38 * v.dot(uphill)) * rng.range(0.52, 1.06);
        let h = height * slope;
        let width = rng.range(0.25, 0.43);
        basalt(&mut art, p, Vec3::new(width, h, width), rng);
        if j % 3 == 0 {
            for _ in 0..4 {
                let delta = v.cross(Vec3::Y) * rng.range(-0.14, 0.14);
                let start = p + v * width * 0.68 + delta + Vec3::Y * (0.77 * h);
                let end = start + delta + v * 0.17 + Vec3::Y * rng.range(0.17, 0.53);
                art.stem(start, end, rng.range(0.071, 0.133), 0.008, 5, ore);
            }
        }
        let debris = Vec3::new(0.17, 0.097, 0.13) * rng.range(0.61, 1.32);
        art.bud(v * rng.range(0.93, 1.29), debris, 0x67_50_4a);
    }
    let scale = Vec3::new(radius, radius.min(2.), radius);
    let pose = Transform::from_translation(at).with_scale(scale);
    outcrop(draw, art, pose, radius, height * scale.y);
}

/// Cut a convex plate at the perpendicular bisector of two neighbouring
/// cooling centres. Keep the side nearer this plate's centre.
fn bisect(points: &mut Vec<Vec2>, work: &mut Vec<Vec2>, centre: Vec2, other: Vec2) {
    let mid = (centre + other) * 0.5;
    let signed = |p: Vec2| (p - mid).dot(other - centre);
    work.clear();
    let Some(mut prev) = points.last().copied() else {
        return;
    };
    let mut a = signed(prev);
    for &p in points.iter() {
        let b = signed(p);
        if (b < 0. && a > 0.) || (b > 0. && a < 0.) {
            work.push(prev.lerp(p, a / (a - b)));
        }
        if b <= 0. {
            work.push(p);
        }
        prev = p;
        a = b;
    }
    std::mem::swap(points, work);
}

/// Voronoi plates shrink towards their cooling centres, exposing melt.
/// The jittered sampling grid guarantees a site within one cell diagonal
/// at any point in the bed. More distant neighbours cannot cut a plate.
fn crust(art: &mut Patch, size: Vec2, rng: &mut Scatter) {
    let count = (size / 0.51)
        .ceil()
        .as_uvec2()
        .clamp(UVec2::ONE, UVec2::splat(21));
    let extent = size / count.as_vec2();
    let mut sites = Vec::with_capacity((count.x * count.y) as usize);
    let half = size * 0.5;
    for j in 0..count.y {
        for i in 0..count.x {
            let jitter = Vec2::new(rng.range(0.08, 0.92), rng.range(0.08, 0.92));
            sites.push((Vec2::new(i as f32, j as f32) + jitter) * extent - half);
        }
    }
    let mut points = Vec::with_capacity(16);
    let mut work = Vec::with_capacity(16);
    let margin = 4. * extent.length_squared();
    for &site in &sites {
        let vein = site.y - 0.88 * (site.x * 1.58).sin() - 0.56 * (site.x * 2.73).cos();
        let pocket = vein.abs() < 0.69;
        if pocket && rng.unit() < 0.37 {
            continue;
        }
        points.clear();
        points.extend([
            -half,
            Vec2::new(-half.x, half.y),
            half,
            Vec2::new(half.x, -half.y),
        ]);
        for &other in &sites {
            let distance = site.distance_squared(other);
            if distance > 0. && distance <= margin {
                bisect(&mut points, &mut work, site, other);
            }
        }
        let rise = Vec3::Y * rng.range(0.04, 0.119);
        let edge = if pocket {
            rng.range(0.39, 0.91)
        } else {
            rng.range(0.88, 0.994)
        };
        let border = rgb(0xed_4b_0f);
        let body = rgb(rng.pick(&[0x3a_1e_1f, 0x5a_23_19, 0x3a_30_36]));
        let centre = Vec3::new(site.x, 0., site.y);
        let rim = |p: Vec2| centre.lerp(Vec3::new(p.x, 0., p.y), edge);
        for k in 0..points.len() {
            let foot = rim(points[k]);
            let next = rim(points[(k + 1) % points.len()]);
            let cap = foot.lerp(centre, 0.16) + rise;
            let lid = next.lerp(centre, 0.16) + rise;
            art.tri_coloured(foot, next, cap, [border, border, body]);
            art.tri_coloured(cap, next, lid, [body, border, body]);
            art.tri_coloured(centre + rise, cap, lid, [rgb(0x33_23_29), body, body]);
        }
    }
}

pub(super) fn fissure(draw: &mut Painter, bed: Rect, rich: bool, rng: &mut Scatter) {
    let mut rocks = Patch::default();
    let mut heat = Patch::default();
    let centre = bed.center();
    let origin = Vec3::new(centre.x, 0.022, centre.y);
    let size = bed.size();
    let half = Vec3::new(size.x * 0.5, 0., size.y * 0.5);
    heat.floor(Vec3::ZERO, size, 0xff_ad_43);
    for edge in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
        let along = edge.cross(Vec3::Y);
        let reach = along.abs().dot(half);
        let count = ((reach * 3.).ceil() as u32).clamp(2, if rich { 29 } else { 6 });
        for i in 0..count {
            let offset = reach * (2. * i as f32 / count as f32 - 1.);
            let corner = (offset.abs() / reach).powi(6);
            let foot = edge * half + along * offset - edge * rng.range(0.04, 0.41);
            let radius = rng.range(0.36, 0.63);
            let height = rng.range(0.22, 0.76) + corner * 0.69;
            basalt(
                &mut rocks,
                foot - Vec3::Y * 0.061,
                Vec3::new(radius, height, radius),
                rng,
            );
            if rich && (corner > 0.21 || rng.unit() < 0.32) {
                let p = foot - edge * (radius + 0.16 * corner) + along * 0.18;
                let h = height * rng.range(0.27, 0.68);
                basalt(
                    &mut rocks,
                    p,
                    Vec3::new(radius * 0.86, h, radius * 0.86),
                    rng,
                );
            }
        }
    }
    if rich {
        crust(&mut rocks, size, rng);
        motes(draw, bed, Vec3::new(7.5, 2., 0.27), rng);
        draw.commands.spawn((
            ChildOf(draw.parent),
            PointLight {
                color: Color::srgb(1., 0.27, 0.056),
                intensity: 152_000.,
                range: 8.6,
                radius: 1.6,
                ..default()
            },
            Transform::from_translation(origin + Vec3::Y * 1.68),
        ));
    }
    radiance(draw, heat, origin, Vec3::new(5.3, 1.31, 0.38));
    draw.detail(rocks, origin);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cooling_plates_cover_the_original_bed_before_the_melt_opens() {
        let sites = [
            Vec2::new(0.1, 0.9),
            Vec2::new(0.9, 0.1),
            Vec2::new(0.74, 0.84),
            Vec2::new(0.54, 0.35),
        ];
        let mut work = Vec::new();
        let mut area = 0.;
        for (i, &site) in sites.iter().enumerate() {
            let mut plate = vec![Vec2::ZERO, Vec2::Y, Vec2::ONE, Vec2::X];
            for (j, &other) in sites.iter().enumerate() {
                if i != j {
                    bisect(&mut plate, &mut work, site, other);
                }
            }
            assert!(plate.len() >= 3);
            for (j, &p) in plate.iter().enumerate() {
                for other in sites {
                    assert!(p.distance_squared(site) <= p.distance_squared(other) + 1e-5);
                }
                let q = plate[(j + 1) % plate.len()];
                let triangle = (q - site).perp_dot(p - site) * 0.5;
                assert!(triangle > 0.);
                area += triangle;
            }
        }
        assert!((area - 1.).abs() < 1e-5);
    }
}
