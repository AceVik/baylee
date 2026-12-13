//! Folded leaves. The same geometry serves as a single leaf up close or a
//! brushstroke across a spray of distant needles. Colour travels along the
//! midrib, and the turned edges shade away from the light independently.

use bevy::prelude::*;

use super::{Patch, Scatter, rgb};

pub(super) const GOLDEN_ANGLE: f32 = 2.399_963_1;

pub(super) fn heading(angle: f32) -> Vec3 {
    let (x, z) = angle.sin_cos();
    Vec3::new(x, 0.0, z)
}

pub(super) fn pigment(hex: u32) -> Vec3 {
    Vec4::from_array(rgb(hex)).truncate()
}

pub(super) fn face(patch: &mut Patch, points: [Vec3; 3], normals: [Vec3; 3], colors: [Vec3; 3]) {
    patch.tri_smooth(points, normals, colors.map(|c| c.extend(1.0).to_array()));
}

/// Two halves meet along a raised vein. Both face the sky for horizontal
/// leaves, even when placed on the opposite side of a branch.
pub(super) fn leaf(
    patch: &mut Patch,
    base: Vec3,
    span: Vec3,
    width: f32,
    base_hue: Vec3,
    tip_hue: Vec3,
) {
    let across = Vec3::Y.cross(span).normalize_or(Vec3::X);
    let above = span.cross(across).normalize_or(Vec3::Y);
    let middle = base + 0.49 * span - above * width * 0.32;
    let tip = base + span;
    let tip_normal = (above + 0.31 * span.normalize_or_zero()).normalize();
    let left = (above - 0.46 * across).normalize();
    let right = (above + 0.46 * across).normalize();
    face(
        patch,
        [base, middle - width * across, tip],
        [above, left, tip_normal],
        [base_hue, base_hue.lerp(tip_hue, 0.5), tip_hue],
    );
    face(
        patch,
        [base, tip, middle + width * across],
        [above, tip_normal, right],
        [base_hue, tip_hue, base_hue.lerp(tip_hue, 0.28)],
    );
}

/// The central leaf ties the staggered side pairs to their branch. Random
/// offsets break up the outline while the whole spray keeps one light mass.
pub(super) fn spray(
    patch: &mut Patch,
    base: Vec3,
    span: Vec3,
    breadth: f32,
    [shadow, body, light]: [Vec3; 3],
    rng: &mut Scatter,
) {
    let across = Vec3::Y.cross(span).normalize_or(Vec3::X);
    leaf(patch, base, span, breadth * 0.51, shadow, light);
    for i in 0..3 {
        for side in [-1.0, 1.0] {
            let t = i as f32 * 0.207 + rng.range(0.0, 0.13);
            let reach = breadth * rng.range(0.76, 1.23) * (1.0 - t * 0.66);
            let offset = across * (side * reach) - Vec3::Y * reach * rng.range(0.06, 0.56);
            let hue = body.lerp(light, rng.range(0.07, 0.87));
            leaf(
                patch,
                base + span * t,
                span * rng.range(0.36, 0.54) + offset,
                breadth * 0.41,
                shadow.lerp(body, t),
                hue,
            );
        }
    }
}
