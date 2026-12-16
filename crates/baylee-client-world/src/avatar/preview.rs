//! An editor snapshot of the actual rig. No display, GPU, assets or
//! simulation required. Keep mesh generation in the same path as play.

use baylee_world_protocol::{Appearance, Item, NpcCostume, NpcRole};
use bevy::mesh::VertexAttributeValues::{Float32x3, Float32x4};
use bevy::prelude::*;

use super::{ActorMotion, Avatar, Pose};

const HEADER: usize = 12;
const STRIDE: usize = 24;

// Keep the full vertex positions for framing and ground contact. WebGL
// normalizes both integer attributes on upload. Reserve headroom for
// highlights above 1.0 in the linear palette.
fn vertex(out: &mut Vec<u8>, point: Vec3, normal: Vec3, rgb: [f32; 3]) -> Option<()> {
    if !point.is_finite() || !normal.is_finite() || !rgb.iter().all(|v| v.is_finite()) {
        return None;
    }
    for v in point.to_array() {
        out.extend_from_slice(&v.to_le_bytes());
    }
    for v in normal.to_array() {
        let packed = (v * f32::from(i16::MAX)).round() as i16;
        out.extend_from_slice(&packed.to_le_bytes());
    }
    for v in rgb {
        let packed = (v * (f32::from(u16::MAX) / 4.)).round() as u16;
        out.extend_from_slice(&packed.to_le_bytes());
    }
    Some(())
}

fn triangles(out: &mut Vec<u8>, count: u32, indices: &[u32]) {
    // WebGL reserves the largest index for primitive restart.
    if u16::try_from(count).is_ok() {
        out.reserve(indices.len() * 2);
        for &index in indices {
            out.extend_from_slice(&(index as u16).to_le_bytes());
        }
    } else {
        out.reserve(indices.len() * 4);
        for &index in indices {
            out.extend_from_slice(&index.to_le_bytes());
        }
    }
}

/// Bake the NPC in its resting pose for the local editor. BFM1 is little
/// endian: magic, two u32 counts, interleaved vertices (3 × f32 position,
/// 3 × snorm16 normal, 3 × unorm16 linear RGB / 4) and triangle indices
/// (u16 up to 65535 vertices, u32 thereafter). See web/world-editor/src/preview.ts.
pub fn npc_mesh(
    role: NpcRole,
    appearance: Appearance,
    equipped: &[Item],
    costume: NpcCostume,
) -> Option<Vec<u8>> {
    if !appearance.valid() || !baylee_world_protocol::valid_equipment(equipped) {
        return None;
    }
    let avatar = Avatar::npc(appearance, role)
        .costumed(costume)
        .equipped(equipped);
    let pose = Pose::sample(avatar, &ActorMotion::default(), 0., true);
    let mut buffer = vec![0; HEADER];
    let mut base = 0u32;
    let mut indices = Vec::new();
    for (joint, surface) in avatar.parts() {
        let mesh = surface.mesh();
        let Float32x3(points) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)? else {
            return None;
        };
        let Float32x3(normals) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL)? else {
            return None;
        };
        let Float32x4(colors) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)? else {
            return None;
        };
        let transform = pose.at(joint);
        let count = u32::try_from(points.len()).ok()?;
        if normals.len() != points.len() || colors.len() != points.len() {
            return None;
        }
        buffer.reserve(points.len() * STRIDE);
        for ((&pos, &normal), &[r, g, b, _]) in points.iter().zip(normals).zip(colors) {
            let at = transform.transform_point(Vec3::from_array(pos));
            // Inverse transpose for independent skull and limb scaling.
            let n = (transform.rotation * (Vec3::from_array(normal) / transform.scale))
                .normalize_or_zero();
            vertex(&mut buffer, at, n, [r, g, b])?;
        }
        for index in mesh.indices()?.iter() {
            let local = u32::try_from(index).ok()?;
            if local >= count {
                return None;
            }
            indices.push(base.checked_add(local)?);
        }
        base = base.checked_add(count)?;
    }
    buffer[..4].copy_from_slice(b"BFM1");
    buffer[4..8].copy_from_slice(&base.to_le_bytes());
    buffer[8..HEADER].copy_from_slice(&u32::try_from(indices.len()).ok()?.to_le_bytes());
    triangles(&mut buffer, base, &indices);
    Some(buffer)
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_world_protocol::{Coat, NpcSpecies};
    use std::collections::BTreeSet;

    #[test]
    fn packed_attributes_retain_sign_and_bright_materials() {
        let mut bytes = vec![];
        vertex(&mut bytes, Vec3::X, Vec3::NEG_Y, [0., 1., 2.]).unwrap();
        assert_eq!(bytes.len(), STRIDE);
        assert_eq!(&bytes[..4], &1_f32.to_le_bytes());
        assert_eq!(&bytes[14..16], &(-i16::MAX).to_le_bytes());
        assert_eq!(&bytes[18..], &[0, 0, 0, 64, 0, 128]);
        assert!(vertex(&mut bytes, Vec3::NAN, Vec3::X, [1.; 3]).is_none());
    }

    #[test]
    fn compact_indices_never_emit_a_primitive_restart() {
        let mut bytes = vec![];
        triangles(&mut bytes, 65_535, &[65_534]);
        assert_eq!(bytes, [254, 255]);
        bytes.clear();
        triangles(&mut bytes, 65_536, &[65_535]);
        assert_eq!(bytes, [255, 255, 0, 0]);
    }

    #[test]
    fn editor_geometry_is_finite_and_bounded_for_every_anatomy_and_coat() {
        for (species, coat) in NpcSpecies::ALL
            .into_iter()
            .map(|s| (s, Coat::Auto))
            .chain(Coat::ALL.into_iter().map(|c| (NpcSpecies::Base, c)))
        {
            let costume = NpcCostume {
                species,
                coat,
                ..default()
            };
            let mesh = npc_mesh(NpcRole::Warden, Appearance::default(), &[], costume).unwrap();
            let word =
                |offset: usize| u32::from_le_bytes(mesh[offset..offset + 4].try_into().unwrap());
            assert_eq!(&mesh[..4], b"BFM1");
            let vertices = word(4);
            let indices = word(8);
            assert!(vertices > 100 && vertices < 100_000 && indices > 100 && indices < 300_000);
            assert_eq!(indices % 3, 0);
            let end = HEADER + STRIDE * vertices as usize;
            let width = if u16::try_from(vertices).is_ok() {
                2
            } else {
                4
            };
            assert_eq!(mesh.len(), end + width * indices as usize);
            for offset in (HEADER..end).step_by(STRIDE) {
                for axis in [0, 4, 8] {
                    let v = f32::from_bits(word(offset + axis));
                    assert!(
                        v.is_finite() && v.abs() < 4.,
                        "{costume:?} invalid vertex component {v}"
                    );
                }
            }
            for bytes in mesh[end..].chunks_exact(width) {
                let index = if width == 2 {
                    u32::from(u16::from_le_bytes(bytes.try_into().unwrap()))
                } else {
                    u32::from_le_bytes(bytes.try_into().unwrap())
                };
                assert!(index < vertices);
            }
        }
    }

    #[test]
    fn changing_the_species_changes_the_silhouette_even_with_a_shared_outfit() {
        let mut silhouettes = BTreeSet::new();
        for species in NpcSpecies::ALL {
            let avatar = Avatar::npc(Appearance::default(), NpcRole::Guide).costumed(NpcCostume {
                species,
                coat: Coat::Ranger,
                ..default()
            });
            let pose = Pose::sample(avatar, &ActorMotion::default(), 0., true);
            let mut contour = [[0_i32; 4]; 120];
            for (joint, surface) in avatar.parts() {
                let mesh = surface.mesh();
                let Some(Float32x3(points)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
                    panic!()
                };
                for &p in points {
                    let pos = pose.at(joint).transform_point(Vec3::from_array(p));
                    let row = &mut contour[((pos.y * 40.) as usize).min(119)];
                    for (dst, extent) in row.iter_mut().zip([pos.x, -pos.x, pos.z, -pos.z]) {
                        *dst = (*dst).max((extent * 1000.) as i32);
                    }
                }
            }
            assert!(
                silhouettes.insert(contour),
                "{species:?} matches an existing figure"
            );
        }
    }
}
