//! Two shared table-space brush strokes. Vertex alpha feathers the edges
//! without a texture, a second draw for bloom, or per-frame mesh uploads.
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use std::f32::consts::TAU;

/// A band sampled along its centreline. Each section gives its centre,
/// half-width vector pointing to the left of travel, and opacity.
fn band(steps: u16, section: impl Fn(f32) -> (Vec2, Vec2, f32)) -> Mesh {
    let mut positions = Vec::new();
    let mut colours = Vec::new();
    let mut indices = Vec::new();
    for row in 0..=steps {
        let (centre, half, opacity) = section(f32::from(row) / f32::from(steps));
        for (x, alpha) in [(-1., 0.), (-0.23, 0.42), (0., 1.), (0.23, 0.42), (1., 0.)] {
            positions.push((centre + half * x).extend(0.).to_array());
            // Hot core and coloured falloff in a single transparent pass.
            // Linear RGB leaves highlights on the moving ridge even on
            // bright artwork. The transparent outer vertices never glow.
            let heat = alpha * alpha;
            colours.push([1. + heat, 1. + 2. * heat, 1. + 3. * heat, alpha * opacity]);
        }
        if row < steps {
            for col in 0..4 {
                let i = row * 5 + col;
                indices.extend([i, i + 5, i + 1, i + 1, i + 5, i + 6]);
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0., 0., 1.]; positions.len()])
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
    .with_inserted_indices(Indices::U16(indices))
}

/// The origin is the leading point, so the tip meets the centre of the
/// contact ring regardless of the stroke's length or orientation.
pub(super) fn blade() -> Mesh {
    band(20, |t| {
        let bow = 4. * t * (1. - t);
        let centre = Vec2::new(t - 1., 0.09 * bow);
        let taper = (bow * t).sqrt();
        (centre, Vec2::Y * (0.235 * taper), t.sqrt())
    })
}

pub(super) fn halo() -> Mesh {
    band(48, |t| {
        let axis = Vec2::from_angle(TAU * t);
        (axis * 0.36, axis * -0.090, 1.)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    #[test]
    fn both_ribbons_face_up_and_fade_out_to_the_edges() {
        for mesh in [blade(), halo()] {
            let Some(VertexAttributeValues::Float32x4(colors)) =
                mesh.attribute(Mesh::ATTRIBUTE_COLOR)
            else {
                panic!("missing edge feathering");
            };
            let (rows, remainder) = colors.as_chunks::<5>();
            assert!(remainder.is_empty());
            for row in rows {
                assert!(row[0][3].abs() < f32::EPSILON && row[4][3].abs() < f32::EPSILON);
                assert!(row[2][0] > row[1][0] && row[2][2] > row[1][2]);
                assert!(row[2][3] >= row[1][3] && row[2][3] <= 1.);
            }
            let Some(VertexAttributeValues::Float32x3(vertices)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("missing positions");
            };
            let Some(Indices::U16(indices)) = mesh.indices() else {
                panic!("missing strip");
            };
            let p = |i: u16| Vec3::from_array(vertices[usize::from(i)]);
            let (triangles, remainder) = indices.as_chunks::<3>();
            assert!(remainder.is_empty());
            for tri in triangles {
                let (a, b, c) = (p(tri[0]), p(tri[1]), p(tri[2]));
                assert!((b - a).cross(c - a).z >= 0.);
            }
        }
    }
}
