use super::*;
use baylee_world_protocol::Appearance;
use bevy::mesh::VertexAttributeValues::Float32x3;

#[test]
fn all_cuts_are_distinct_geometry_and_have_sound_normals() {
    let mut shapes = Vec::new();
    for gender in [Gender::Masculine, Gender::Feminine] {
        for style in 0..Appearance::STYLES {
            let appearance = Appearance {
                gender,
                style,
                ..default()
            };
            let avatar = Avatar::player(appearance);
            let palette = Palette::new(appearance);
            let mut scalp = Sculpt::default();
            dress(&mut scalp, &palette, avatar);
            let mut parts = vec![(Joint::Head, scalp)];
            append(&mut parts, &palette, avatar);
            let mut points = Vec::new();
            let mut triangles = 0;
            for (_, part) in parts {
                let mesh = part.mesh();
                triangles += mesh.indices().unwrap().len() / 3;
                let Some(Float32x3(normals)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL) else {
                    panic!("missing hair normals");
                };
                assert!(
                    normals.iter().all(|&n| Vec3::from(n).is_normalized()),
                    "{gender:?} style {style}"
                );
                points.extend_from_slice(
                    mesh.attribute(Mesh::ATTRIBUTE_POSITION)
                        .unwrap()
                        .get_bytes(),
                );
            }
            assert!(
                triangles < 3200,
                "{gender:?} style {style} has {triangles} hair triangles"
            );
            assert!(
                !shapes.contains(&points),
                "{gender:?} style {style} duplicates another cut"
            );
            shapes.push(points);
        }
    }
}
