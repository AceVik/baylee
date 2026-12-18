//! Convert the protocol's ordered slider values once at costume creation.
//! Attachment points and the head use the same normalized measurements.

use super::soft;
use baylee_world_protocol::Appearance;

pub(in crate::avatar) struct Morph {
    pub face_width: f32,
    pub jaw_width: f32,
    pub chin_length: f32,
    pub cheekbones: f32,
    pub eye_size: f32,
    pub eye_spacing: f32,
    pub eye_tilt: f32,
    pub brow_height: f32,
    pub nose_width: f32,
    pub nose_length: f32,
    pub mouth_width: f32,
    pub lip_fullness: f32,
}

impl From<[i8; 12]> for Morph {
    fn from(values: [i8; 12]) -> Self {
        const LIMIT: i8 = Appearance::MAX_SCULPT;
        let [
            face_width,
            jaw_width,
            chin_length,
            cheekbones,
            eye_size,
            eye_spacing,
            eye_tilt,
            brow_height,
            nose_width,
            nose_length,
            mouth_width,
            lip_fullness,
        ] = values.map(|step| f32::from(step.clamp(-LIMIT, LIMIT)) / f32::from(LIMIT));
        Self {
            face_width,
            jaw_width,
            chin_length,
            cheekbones,
            eye_size,
            eye_spacing,
            eye_tilt,
            brow_height,
            nose_width,
            nose_length,
            mouth_width,
            lip_fullness,
        }
    }
}

impl Morph {
    /// Blend out above the temples so the scalp and hats keep their fit.
    pub fn width_scale(&self, y: f32) -> f32 {
        1. + 0.075 * self.face_width * soft(0., (y + 6.) / 19.)
            + 0.11 * self.jaw_width * ((-y - 3.) / 15.).clamp(0., 1.)
    }

    /// The lower lip stays fixed while the jaw stretches below it.
    pub fn chin_y(&self, y: f32) -> f32 {
        y - self.chin_length * ((-y - 15.) / 5.78).clamp(0., 1.) * 1.21
    }

    pub fn eye_offset(&self) -> f32 {
        1.08 * self.eye_spacing
    }

    pub fn eye_scale(&self) -> f32 {
        1. + 0.16 * self.eye_size
    }

    /// Leave room above large eyes, especially beneath a dwarf's thicker brow.
    pub fn brow_offset(&self) -> f32 {
        self.brow_height * 1.18 + self.eye_size.max(0.) * 0.4
    }
}

#[cfg(test)]
mod tests {
    use super::Appearance;
    use crate::avatar::{Palette, face};
    use baylee_world_protocol::{Gender, People};
    use bevy::mesh::VertexAttributeValues::Float32x3;
    use bevy::prelude::*;

    fn points(look: Appearance) -> Vec<[f32; 3]> {
        let palette = Palette::new(look);
        let mut points = Vec::new();
        for part in [face::head(&palette), face::eyes(&palette)] {
            let mesh = part.mesh();
            let Some(Float32x3(vertices)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
                panic!("missing face positions");
            };
            let Some(Float32x3(normals)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL) else {
                panic!("missing face normals");
            };
            assert!(
                normals.iter().all(|n| Vec3::from(*n).is_normalized()),
                "{look:?}"
            );
            assert!(vertices.iter().all(|v| Vec3::from(*v).is_finite()));
            points.extend_from_slice(vertices);
        }
        points
    }

    #[test]
    fn each_slider_moves_distinct_geometry_in_both_directions() {
        for people in [People::Human, People::Dwarf, People::Elf, People::Catfolk] {
            for gender in [Gender::Masculine, Gender::Feminine] {
                let base = Appearance {
                    people,
                    gender,
                    ..default()
                };
                let mut shapes = vec![points(base)];
                for index in 0..base.sculpt.len() {
                    for value in [-Appearance::MAX_SCULPT, Appearance::MAX_SCULPT] {
                        let mut look = base;
                        look.sculpt[index] = value;
                        let shape = points(look);
                        assert!(!shapes.contains(&shape), "duplicate geometry for {look:?}");
                        shapes.push(shape);
                    }
                }
            }
        }
    }
}
