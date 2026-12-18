//! Tailor in joint-local metres after assembly. A strap, its rivets and
//! the garment below it get the same displacement. The rig still controls
//! stature, fullness and race, including the distance between pivots.

use super::{Joint, Palette, Sculpt};
use baylee_world_protocol::Gender;
use bevy::prelude::*;

pub(super) fn headpiece(p: &Palette, mut point: Vec3) -> Vec3 {
    // Roll the outer edges up toward the temples or square the brow.
    // Keep the eye slit and the fit at the temples intact.
    let rim = ((point.x.abs() - 0.13) * 7.).clamp(0., 1.);
    let brim = (point.y * 8.).clamp(0., 1.) * rim;
    if p.gender == Gender::Feminine {
        point.y += 0.032 * brim;
    } else {
        point.x *= 1. + 0.054 * brim;
    }
    point
}

/// Smoothly transition across the seams at the top and bottom of a dart.
fn dart(value: f32, centre: f32, radius: f32) -> f32 {
    let t = (1. - (value - centre).abs() / radius).max(0.);
    t * t * (3. - 2. * t)
}

pub(super) fn garment(mesh: &mut Sculpt, joint: Joint, gender: Gender) {
    let fitted = gender == Gender::Feminine;
    match joint {
        Joint::Body => mesh.reshape(|mut v| {
            let waist = dart(v.y, 0.156, 0.14);
            #[expect(clippy::approx_constant, reason = "rib height in metres")]
            let ribs = dart(v.y, 0.318, 0.135);
            if fitted {
                v.x *= 1. - 0.133 * waist - 0.027 * ribs;
                v.z *= 1. - 0.093 * waist;
                v.z += 0.023 * ribs * (v.z * 8.).clamp(0., 1.);
            } else {
                v.x *= 1. + 0.061 * ribs - 0.034 * waist;
                v.z *= 1. + 0.064 * ribs;
            }
            v
        }),
        Joint::Sleeve(i) => mesh.reshape(|mut v| {
            // Turn up the outer wing of the pauldron or flatten it into
            // a broad shelf. Leave the elbow joint untouched.
            let outer = (v.x * super::SIDES[i] * 6.).clamp(0., 1.);
            let cap = ((v.y + 0.21) * 7.).clamp(0., 1.);
            v.y += if fitted { 0.051 } else { -0.019 } * outer * outer * cap;
            v.x *= 1. + cap * if fitted { -0.094 } else { 0.038 };
            v
        }),
        Joint::Wrist(_) => mesh.reshape(|v| {
            // Stop above the palm so fingers and rings keep their fit.
            let cuff = dart(v.y, -0.122, 0.091);
            let width = 1. + cuff * if fitted { -0.12 } else { 0.08 };
            v * vec3(width, 1., width)
        }),
        Joint::Thigh(_) => mesh.reshape(|v| {
            let leg = dart(v.y, -0.233, 0.166);
            let width = 1. + leg * if fitted { -0.08 } else { 0.057 };
            v * vec3(width, 1., width)
        }),
        Joint::Shin(_) => mesh.reshape(|mut v| {
            let ankle = dart(v.y, -0.27, 0.13);
            let cuff = dart(v.y, -0.07, 0.12);
            v.x *= 1. + ankle * if fitted { -0.105 } else { 0.074 };
            v.y += v.z * cuff * if fitted { 0.22 } else { -0.074 };
            v
        }),
        Joint::Shoe(_) => mesh.reshape(|mut v| {
            // The heel, toe contact and sole height determine foot planting.
            let toe = (v.z * 4.5).clamp(0., 1.);
            v.x *= 1. + toe * toe * if fitted { -0.295 } else { 0.096 };
            v
        }),
        // Skirts and capes have their own cutting patterns. No changes
        // to anatomy, including tails and wings worn outside a cape.
        _ => {}
    }
}
