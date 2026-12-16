//! Swatch order is part of the appearance protocol. Both the wardrobe and
//! the mesh builder read this table, so the preview survives a round trip.

use baylee_world_protocol::{Appearance, Gender, People};
use bevy::prelude::*;

pub(super) type Swatch = [u8; 3];

/// Skin tones in sRGB.
pub const SKIN: [Swatch; 6] = [
    [230, 160, 111],
    [255, 207, 165],
    [206, 133, 87],
    [169, 97, 64],
    [126, 67, 47],
    [86, 47, 42],
];
/// Feline coats in sRGB.
pub const FUR: [Swatch; 6] = [
    [218, 125, 53],
    [240, 218, 183],
    [131, 146, 161],
    [144, 92, 63],
    [86, 66, 75],
    [49, 52, 65],
];
/// Locks and brows in sRGB.
pub const HAIR: [Swatch; 6] = [
    [95, 44, 36],
    [38, 31, 45],
    [184, 67, 33],
    [232, 173, 78],
    [218, 225, 238],
    [94, 70, 139],
];
/// Irises in sRGB.
pub const EYES: [Swatch; 6] = [
    [37, 173, 154],
    [77, 157, 212],
    [133, 99, 200],
    [229, 153, 55],
    [125, 76, 52],
    [135, 174, 77],
];
/// Dye lots used on both mantle and surcoat in sRGB.
pub const CLOTH: [Swatch; 6] = [
    [35, 115, 119],
    [161, 41, 52],
    [89, 61, 127],
    [49, 88, 140],
    [76, 110, 67],
    [184, 90, 37],
];

#[derive(Clone, Copy)]
pub(super) struct Paint(Vec3);

impl Paint {
    pub fn from([r, g, b]: Swatch) -> Self {
        let c = LinearRgba::from(Srgba::rgb_u8(r, g, b));
        Self(vec3(c.red, c.green, c.blue))
    }

    pub fn tone(self, amount: f32) -> Self {
        Self((self.0 * amount).min(Vec3::ONE))
    }

    /// Warm a skin tone while preserving its underlying pigmentation.
    pub fn flush(self, amount: f32) -> Self {
        Self(
            (self.0 * vec3(1. + 0.13 * amount, 1. - 0.51 * amount, 1. - 0.28 * amount))
                .min(Vec3::ONE),
        )
    }

    pub fn mix(self, b: Self, amount: f32) -> Self {
        Self(self.0.lerp(b.0, amount))
    }

    pub fn linear(self) -> [f32; 4] {
        self.0.extend(1.).to_array()
    }
}

pub(super) struct Palette {
    pub feline: bool,
    pub people: People,
    pub gender: Gender,
    pub face: u8,
    pub sculpt: super::face::Morph,
    pub beard: u8,
    pub skin: Paint,
    pub hair: Paint,
    pub eye: Paint,
    pub cloth: Paint,
    pub hem: Paint,
    pub leather: Paint,
    pub ink: Paint,
    pub ivory: Paint,
    pub gold: Paint,
    pub jewel: Paint,
    pub steel: Paint,
}

impl Palette {
    pub fn new(appearance: Appearance) -> Self {
        let feline = appearance.people == People::Catfolk;
        // Never index a local table with an unchecked server value.
        let pick = |table: [Swatch; 6], key: u8| {
            Paint::from(table.get(usize::from(key)).copied().unwrap_or(table[0]))
        };
        let cloth = pick(CLOTH, appearance.cloak);
        let ink = Paint::from([25, 22, 32]);
        Self {
            feline,
            people: appearance.people,
            gender: appearance.gender,
            face: appearance.face,
            sculpt: appearance.sculpt.into(),
            beard: appearance.beard,
            skin: pick(if feline { FUR } else { SKIN }, appearance.skin),
            hair: pick(HAIR, appearance.hair),
            eye: pick(EYES, appearance.eyes),
            cloth,
            hem: ink.mix(cloth, 0.18),
            leather: Paint::from([90, 49, 34]),
            ink,
            ivory: Paint::from([224, 202, 163]),
            gold: Paint::from([210, 157, 85]),
            jewel: Paint::from([66, 207, 183]),
            steel: Paint::from([89, 100, 115]),
        }
    }
}
